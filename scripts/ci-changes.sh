#!/usr/bin/env bash
# Which of CI's jobs a change needs (.github/workflows/ci.yml, its first job). The changed files, one a line, come on
# standard input; with --all (a push to master, a run started by hand) everything runs in full. Prints
# what the jobs read, as name=value lines for $GITHUB_OUTPUT:
#
#   core      the Rust tests, the list speed test, OpenPGP against the others and the fuzzing
#   windows   the Windows app            mac   the Mac app            linux   the Linux app on Ubuntu, Arch and Fedora
#   linux_ui  the jobs of the Linux UI test, as a JSON list: Ubuntu's three parts always, Arch's and Fedora's too on a
#             full run, their smoke pass otherwise
#   distros   Arch's and Fedora's packages
#   features  the Linux systems whose screenshots (of all the parts) are checked for every feature, as a JSON list
#
# A file of one platform (app/, installer/ and the Windows scripts; mac/ and the Mac scripts; linux/ and the Linux and
# packaging scripts) runs that platform; docs/, design/ and Markdown run none; anything else (core/, the C header and
# command tables, the other scripts, .github/, Cargo files, the catalogs and the help) runs everything. A change to
# linux/, the packaging or the web documents (core/crates/pe-html/) runs Arch and Fedora in full. FULL_CI=true (the
# pull request's full-ci label) runs everything in full, as --all does.
#
#   git diff --name-only HEAD^1 HEAD | FULL_CI=false scripts/ci-changes.sh
#   scripts/ci-changes.sh --all
set -euo pipefail
core=false windows=false mac=false linux=false distros=false
everything() { core=true windows=true mac=true linux=true; }
if [ "${1:-}" = --all ] || [ "${FULL_CI:-}" = true ]; then
    everything
    distros=true
else
    while IFS= read -r file; do
        case "$file" in
        '') ;;
        docs/* | design/* | *.md) ;;
        app/* | installer/* | scripts/win-* | scripts/ui-*.ps1 | scripts/deep-driver.ps1 | scripts/screenshot.ps1 | \
            scripts/add-type-here.ps1 | scripts/build-installer.sh | scripts/sign-win.sh | scripts/vcvars.cmd)
            windows=true
            ;;
        mac/* | scripts/mac-*) mac=true ;;
        linux/* | scripts/linux-* | scripts/arch-* | scripts/fedora-* | scripts/*makepkg* | scripts/apt-repo.sh | \
            scripts/dnf-repo.sh | scripts/rpm-sign.sh | scripts/omarchy-vm.sh)
            linux=true
            distros=true
            ;;
        core/crates/pe-html/*)
            everything
            distros=true
            ;;
        *) everything ;;
        esac
    done
fi
parts() {
    local distro=$1 container=$2
    shift 2
    for part in "$@"; do
        printf '{"distro":"%s","container":"%s","part":"%s"},' "$distro" "$container" "$part"
    done
}
ui="" features=""
if [ "$linux" = true ]; then
    ui=$(parts ubuntu ubuntu:26.04 1 2 3)
    features='"ubuntu"'
    if [ "$distros" = true ]; then
        ui+=$(parts arch archlinux:latest 1 2 3)$(parts fedora fedora:44 1 2 3)
        features+=',"arch","fedora"'
    else
        ui+=$(parts arch archlinux:latest smoke)$(parts fedora fedora:44 smoke)
    fi
else
    distros=false
fi
echo "core=$core"
echo "windows=$windows"
echo "mac=$mac"
echo "linux=$linux"
echo "linux_ui=[${ui%,}]"
echo "distros=$distros"
echo "features=[$features]"
