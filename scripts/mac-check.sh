#!/usr/bin/env bash
# Checks a disk image the way a user's Mac does, and starts the app from it with --version: the boot test of
# scripts/mac-package.sh.
#
#   scripts/mac-check.sh dist/InboxClassic.dmg     signed ad hoc is fine (REQUIRE_SIGNED=yes: it is not), a Developer ID
#                                                  signature has to be notarized
set -euo pipefail
cd "$(dirname "$0")/.."
DMG=$1
VERSION=$(sed -n 's/^version = "\([0-9.]*\)"/\1/p' core/Cargo.toml | head -1)
fail() {
    echo "$*" >&2
    exit 1
}

mount=$(mktemp -d)
trap 'hdiutil detach -quiet "$mount" 2>/dev/null || true' EXIT
hdiutil attach -nobrowse -readonly -mountpoint "$mount" -quiet "$DMG"
app="$mount/Inbox Classic.app"
codesign --verify --deep --strict --verbose=2 "$app"
# not into grep -q, which ends before codesign has written everything and fails the pipe
signature=$(codesign -dvv "$app" 2>&1)
if grep -q "^Authority=Developer ID Application: Postal Systems OU (8JM6VJ352Q)" <<<"$signature"; then
    # as Gatekeeper sees it
    spctl --assess --type open --context context:primary-signature --verbose=2 "$DMG"
    xcrun stapler validate "$DMG"
    spctl --assess --type execute --verbose=2 "$app"
elif [ "${REQUIRE_SIGNED:-}" = yes ]; then
    fail "The app in ${DMG} is not signed with the Developer ID"
fi
said=$("$app/Contents/MacOS/Inbox Classic" --version)
[ "$said" = "Inbox Classic ${VERSION}" ] || fail "The app in ${DMG} says '${said}', not Inbox Classic ${VERSION}"
echo "The app in ${DMG}: ${said}"
