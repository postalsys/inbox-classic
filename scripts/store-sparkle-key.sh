#!/usr/bin/env bash
# Copies the key that signs the Mac updates from this Mac's keychain into the release-signing environment of the
# repository, where .github/workflows/after-release.yml signs the appcast with it. Run it on the Mac that has the key:
# macOS asks to allow reading it. The keychain keeps its copy, back it up: without the key no installed app takes an update.
set -euo pipefail
cd "$(dirname "$0")/.."
SPARKLE="build/sparkle"
SPARKLE_VERSION=$(sed -n 's/^SPARKLE_VERSION="\(.*\)"/\1/p' scripts/mac-build.sh)
if [ ! -x "$SPARKLE/bin/generate_keys" ]; then
    mkdir -p "$SPARKLE"
    curl -sSfL "https://github.com/sparkle-project/Sparkle/releases/download/${SPARKLE_VERSION}/Sparkle-${SPARKLE_VERSION}.tar.xz" | tar -xJ -C "$SPARKLE"
fi
umask 077
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
# the app only takes updates signed with the key whose public half it carries
expected=$(sed -n '/SUPublicEDKey/{n;s/.*<string>\(.*\)<\/string>.*/\1/p;}' mac/Resources/Info.plist)
[ "$("$SPARKLE/bin/generate_keys" --account inbox-classic -p)" = "$expected" ] || {
    echo "The key in the keychain is not the one the app trusts" >&2
    exit 1
}
"$SPARKLE/bin/generate_keys" --account inbox-classic -x "$work/key"
gh secret set SPARKLE_PRIVATE_KEY --repo postalsys/inbox-classic --env release-signing <"$work/key"
echo "Done"
