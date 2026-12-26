#!/usr/bin/env bash
# Puts the Mac update of a release into the homepage's appcast.xml, which Sparkle in the app reads: the DMG in dist/,
# signed with the update key, with the notes of the release. Does not commit.
#
#   scripts/appcast.sh       the release of the version in core/Cargo.toml, into $HOMEPAGE (../inboxclassic.com)
#
# The key is the one in this Mac's keychain (generate_keys --account inbox-classic), or in GitHub Actions the one in
# SPARKLE_PRIVATE_KEY. NOTES=<file.md> replaces the notes of the release. Needs a Mac, for Sparkle's tools.
set -euo pipefail
cd "$(dirname "$0")/.."
REPO="postalsys/inbox-classic"
HOMEPAGE=${HOMEPAGE:-../inboxclassic.com}
VERSION=$(sed -n 's/^version = "\([0-9.]*\)"/\1/p' core/Cargo.toml | head -1)
TAG="v${VERSION}"
# the version scripts/mac-build.sh puts into the app
SPARKLE="build/sparkle"
SPARKLE_VERSION=$(sed -n 's/^SPARKLE_VERSION="\(.*\)"/\1/p' scripts/mac-build.sh)
if [ ! -x "$SPARKLE/bin/generate_appcast" ]; then
    mkdir -p "$SPARKLE"
    curl -sSfL "https://github.com/sparkle-project/Sparkle/releases/download/${SPARKLE_VERSION}/Sparkle-${SPARKLE_VERSION}.tar.xz" | tar -xJ -C "$SPARKLE"
fi

appcast=$(mktemp -d)
trap 'rm -rf "$appcast"' EXIT
cp dist/InboxClassic.dmg "$appcast/InboxClassic-${VERSION}.dmg"
if [ -n "${NOTES:-}" ]; then
    cp "$NOTES" "$appcast/InboxClassic-${VERSION}.md"
else
    gh release view "$TAG" --repo "$REPO" --json body --jq .body >"$appcast/InboxClassic-${VERSION}.md"
fi
cp "$HOMEPAGE/appcast.xml" "$appcast/" 2>/dev/null || true
generate() {
    "$SPARKLE/bin/generate_appcast" "$@" --embed-release-notes \
        --download-url-prefix "https://github.com/${REPO}/releases/download/${TAG}/" -o "$appcast/appcast.xml" "$appcast"
}
if [ -n "${GITHUB_ACTIONS:-}" ] && [ -z "${SPARKLE_PRIVATE_KEY:-}" ]; then
    echo "::error::The secret SPARKLE_PRIVATE_KEY of the release-signing environment is empty"
    exit 1
fi
if [ -n "${SPARKLE_PRIVATE_KEY:-}" ]; then
    generate --ed-key-file - <<<"$SPARKLE_PRIVATE_KEY"
else
    generate --account inbox-classic
fi
# the download as GitHub names it: the DMG of the release
sed -i '' "s|releases/download/${TAG}/InboxClassic-${VERSION}.dmg|releases/download/${TAG}/InboxClassic.dmg|" "$appcast/appcast.xml"
# an update without a signature would be refused by every installed app
grep -F "releases/download/${TAG}/InboxClassic.dmg" "$appcast/appcast.xml" | grep -q 'sparkle:edSignature="[^"]' || {
    echo "The appcast has no signed update for ${VERSION}" >&2
    exit 1
}
cp "$appcast/appcast.xml" "$HOMEPAGE/appcast.xml"
echo "The appcast of ${VERSION} is in ${HOMEPAGE}/appcast.xml"
