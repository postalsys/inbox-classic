#!/usr/bin/env bash
# What a release waits for, checked by scripts/release.sh and by .github/workflows/release.yaml: every translation
# reviewed, a passing deep test of every platform, and a passing CI.
#
#   scripts/release-checks.sh              of the commit checked out, which needs its parent too
#   NO_CI=yes scripts/release-checks.sh    leaves CI out
#
# ALLOW_UNREVIEWED=1 and ALLOW_NO_DEEP=1 release anyway. Needs gh, node and cargo.
set -euo pipefail
cd "$(dirname "$0")/.."
REPO="postalsys/inbox-classic"
VERSION=$(sed -n 's/^version = "\([0-9.]*\)"/\1/p' core/Cargo.toml | head -1)
TAG="v${VERSION}"
fail() {
    echo "$*" >&2
    exit 1
}

# translations never block a pull request, a release they do: every one reviewed (no marks left), every new or changed
# one marked, every language with every message and help topic. ALLOW_UNREVIEWED=1 releases anyway.
translations_ok=yes
if ! waiting=$(node scripts/i18n-review.mjs --summary); then
    translations_ok=no
    echo "Translations wait for a native review (node scripts/i18n-review.mjs [--language <code>] [--html out.html] lists them):" >&2
    echo "$waiting" | sed 's/^/  /' >&2
fi
if ! unmarked=$(node scripts/i18n-review.mjs --check 2>&1); then
    translations_ok=no
    echo "New or changed translations without a review mark (node scripts/i18n-review.mjs --check):" >&2
    echo "$unmarked" | sed 's/^/  /' >&2
fi
if ! complete=$(cd core && cargo test -q --locked -p pe-i18n -p pe-html -- --ignored 2>&1); then
    translations_ok=no
    echo "A language lacks messages or help topics (cd core && cargo test -p pe-i18n -p pe-html -- --ignored):" >&2
    echo "$complete" | grep -E "panicked|lacks|missing" | sed 's/^/  /' >&2 || true
fi
if [ "$translations_ok" = "no" ]; then
    if [ "${ALLOW_UNREVIEWED:-}" = "1" ]; then
        echo "" >&2
        echo "!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!" >&2
        echo "!!  ALLOW_UNREVIEWED=1: releasing with the translations above NOT reviewed     !!" >&2
        echo "!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!" >&2
        echo "" >&2
        sleep 5
    else
        fail "No release while translations wait: review them on master first, or ALLOW_UNREVIEWED=1 to release anyway"
    fi
fi
# The commits whose CI and deep test count for this one: itself, and its parent when this commit changes only what
# release-please writes (the changelog, its manifest, the version in core/Cargo.toml and its extra-files of
# release-please-config.json, and in the lockfiles the version of the workspace's own packages, nothing else). So the
# green CI and deep test of master before the release PR was merged count for the tag: one round of each, not two.
release_only() {
    local parent=$1 commit=$2 file old new
    old=$(git show "$parent:core/Cargo.toml" | sed -n 's/^version = "\([0-9.]*\)"/\1/p' | head -1)
    new=$(git show "$commit:core/Cargo.toml" | sed -n 's/^version = "\([0-9.]*\)"/\1/p' | head -1)
    [ -n "$old" ] && [ -n "$new" ] && [ "$old" != "$new" ] || return 1
    while IFS= read -r file; do
        case "$file" in
            CHANGELOG.md | .release-please-manifest.json) ;;
            core/Cargo.toml | linux/Cargo.toml | linux/arch/PKGBUILD | linux/fedora/inbox-classic.spec)
                # the lines changed, the old version in them and the new one taken for the same word, pair up
                [ -z "$(git diff -U0 "$parent" "$commit" -- "$file" | OLD=$old NEW=$new awk '
                    function word(line, version, at) {
                        at = index(line, version)
                        return at ? substr(line, 1, at - 1) "<version>" substr(line, at + length(version)) : line "<none>"
                    }
                    /^(---|\+\+\+) / { next }
                    /^-/ { lines[word(substr($0, 2), ENVIRON["OLD"])]++ }
                    /^\+/ { lines[word(substr($0, 2), ENVIRON["NEW"])]-- }
                    END { for (line in lines) if (lines[line] || line ~ /<none>$/) print line }')" ] || return 1
                ;;
            core/Cargo.lock | linux/Cargo.lock)
                # the parent's lockfile with the version of the workspace's own packages (those without a source)
                # moved to the new one is the commit's, byte for byte
                lock_moved "$parent" "$file" "$old" "$new" | cmp -s - <(git show "$commit:$file") || return 1
                ;;
            *) return 1 ;;
        esac
    done < <(git diff --name-only "$parent" "$commit")
}
lock_moved() {
    git show "$1:$2" | OWN=$(git show "$1:$2" | awk '
        /^\[\[package\]\]/ { if (name && !source) print name; name = ""; source = 0 }
        /^name = / { name = $3 }
        /^source = / { source = 1 }
        END { if (name && !source) print name }') OLD=$3 NEW=$4 awk '
        BEGIN { n = split(ENVIRON["OWN"], names, "\n"); for (i = 1; i <= n; i++) own[names[i]] = 1 }
        /^\[\[package\]\]/ { name = "" }
        /^name = / { name = $3 }
        (name in own) && $0 == "version = \"" ENVIRON["OLD"] "\"" { print "version = \"" ENVIRON["NEW"] "\""; next }
        { print }'
}
COMMITS=$(git rev-parse HEAD)
if parent=$(git rev-parse -q --verify HEAD^1) && release_only "$parent" HEAD; then
    COMMITS="$COMMITS $parent"
fi
# the deep test (docs/deep-test-plan.md): a passing run of the deep workflow on one of COMMITS for every platform that
# has a driver, started by hand: on master before the release PR is merged (gh workflow run deep.yml --ref master), or
# on the tag (gh workflow run deep.yml --ref <tag>). ALLOW_NO_DEEP=1 releases anyway.
DEEP_PLATFORMS="linux mac windows"
deep_job() {
    case "$1" in
        linux) echo "The Linux app" ;;
        mac) echo "The Mac app" ;;
        windows) echo "The Windows app" ;;
    esac
}
# the jobs that passed in the deep test of a commit, one name a line
deep_passed() {
    gh run list --repo "$REPO" --workflow deep.yml --commit "$1" --event workflow_dispatch \
        --json databaseId --jq '.[].databaseId' 2>/dev/null | while read -r run; do
        gh run view "$run" --repo "$REPO" --json jobs --jq '.jobs[] | select(.conclusion == "success") | .name'
    done || true
}
deep_missing=""
for platform in $DEEP_PLATFORMS; do
    found=""
    for commit in $COMMITS; do
        if grep -qxF "$(deep_job "$platform")" <<<"$(deep_passed "$commit")"; then
            found=$commit
            break
        fi
    done
    if [ -n "$found" ]; then
        echo "Deep test of ${platform}: passed on $(git log -1 --format='%h %s' "$found")"
    else
        deep_missing="$deep_missing $platform"
    fi
done
if [ -n "$deep_missing" ]; then
    if [ "${ALLOW_NO_DEEP:-}" = "1" ]; then
        echo "!!  ALLOW_NO_DEEP=1: releasing without a passing deep test of:${deep_missing}" >&2
        sleep 5
    else
        fail "No passing deep test of $(echo $COMMITS | tr ' ' '/') for:${deep_missing} (gh workflow run deep.yml --ref ${TAG}), or ALLOW_NO_DEEP=1 to release anyway"
    fi
fi
if [ "${NO_CI:-}" != yes ]; then
    # a run of all of CI (a push or one started by hand, never a pull request's) that passed on one
    # of COMMITS
    ci_commit=""
    # the runs of a commit in one state: ci_runs <commit> <jq condition>
    ci_runs() {
        gh run list --repo "$REPO" --workflow CI --commit "$1" --json event,status,conclusion \
            --jq "[.[] | select(.event != \"pull_request\" and $2)] | length"
    }
    while true; do
        running=0
        for commit in $COMMITS; do
            if [ "$(ci_runs "$commit" '.conclusion == "success"')" -gt 0 ]; then
                ci_commit=$commit
                break 2
            fi
            running=$((running + $(ci_runs "$commit" '.status != "completed"')))
        done
        [ "$running" -gt 0 ] || break
        echo "CI is still running, waiting"
        sleep 60
    done
    [ -n "$ci_commit" ] || fail "No passing CI of $(echo $COMMITS | tr ' ' '/') (the tag, or its parent when the tag changes only release-please's files)"
    echo "CI: passed on $(git log -1 --format='%h %s' "$ci_commit")"
fi
