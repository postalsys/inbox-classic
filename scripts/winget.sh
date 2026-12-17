#!/usr/bin/env bash
# Puts a published release of the Windows installer into winget's package list (microsoft/winget-pkgs), so
# `winget install PostalSystems.InboxClassic` installs it and `winget upgrade` updates it:
#
#   scripts/winget.sh                 the manifests of the version in core/Cargo.toml, written to build/winget and
#                                     opened as a pull request from the fork andris9/winget-pkgs
#   NO_PR=1 scripts/winget.sh         only writes the manifests (and checks them on the build machine with
#                                     `winget validate` when it can be reached)
#
# The installer's link is the release's own (releases/download/v<version>/), never latest/, and its SHA-256 is of
# the asset on GitHub, so it runs after the release is published (scripts/release.sh calls it then).
set -euo pipefail
cd "$(dirname "$0")/.."

REPO=postalsys/inbox-classic
ID=PostalSystems.InboxClassic
UPSTREAM=microsoft/winget-pkgs
FORK=andris9/winget-pkgs
SCHEMA=1.10.0
VERSION=$(sed -n 's/^version = "\(.*\)"/\1/p' core/Cargo.toml | head -1)
URL="https://github.com/$REPO/releases/download/v$VERSION/InboxClassic-Setup.exe"
OUT="build/winget/manifests/p/PostalSystems/InboxClassic/$VERSION"

fail() { echo "winget: $*" >&2; exit 1; }

# the asset as GitHub serves it
SHA=$(curl -fsSL --retry 3 "$URL" | shasum -a 256 | cut -d' ' -f1 | tr a-f A-F) || fail "no installer at $URL"
[ ${#SHA} = 64 ] || fail "no installer at $URL"

rm -rf "$OUT" && mkdir -p "$OUT"
header() { echo "# yaml-language-server: \$schema=https://aka.ms/winget-manifest.$1.$SCHEMA.schema.json"; echo; }

{
    header version
    cat <<EOF
PackageIdentifier: $ID
PackageVersion: $VERSION
DefaultLocale: en-US
ManifestType: version
ManifestVersion: $SCHEMA
EOF
} > "$OUT/$ID.yaml"

{
    header installer
    cat <<EOF
PackageIdentifier: $ID
PackageVersion: $VERSION
MinimumOSVersion: 10.0.17763.0
InstallerType: nullsoft
Scope: user
InstallModes:
  - interactive
  - silent
UpgradeBehavior: install
ProductCode: InboxClassic
Protocols:
  - mailto
FileExtensions:
  - eml
Installers:
  - Architecture: x64
    InstallerUrl: $URL
    InstallerSha256: $SHA
ManifestType: installer
ManifestVersion: $SCHEMA
EOF
} > "$OUT/$ID.installer.yaml"

{
    header defaultLocale
    cat <<EOF
PackageIdentifier: $ID
PackageVersion: $VERSION
PackageLocale: en-US
Publisher: Postal Systems OÜ
PublisherUrl: https://postalsys.com
PublisherSupportUrl: https://github.com/$REPO/issues
PackageName: Inbox Classic
PackageUrl: https://inboxclassic.com
License: MIT
LicenseUrl: https://github.com/$REPO/blob/master/LICENSE
Copyright: Copyright (c) 2026 Postal Systems OÜ
ShortDescription: An email client laid out as Outlook Express was, with a Rust core for IMAP, SMTP and MIME.
Description: |-
  Inbox Classic is an email client for Windows, the Mac and Linux, laid out as Outlook Express was: folders on the
  left, the message list and the reading pane on the right. IMAP, SMTP and MIME run in a Rust core; messages are
  sanitized before they are shown, with scripts and remote content off.
Moniker: inbox-classic
Tags:
  - email
  - email-client
  - imap
  - smtp
  - mail
ReleaseNotesUrl: https://github.com/$REPO/releases/tag/v$VERSION
ManifestType: defaultLocale
ManifestVersion: $SCHEMA
EOF
} > "$OUT/$ID.locale.en-US.yaml"

echo "winget: manifests of $VERSION in $OUT"

# checked by winget itself on the build machine, when it is there
if ssh -o ConnectTimeout=10 -n andri@10.8.0.8 "exit 0" 2>/dev/null; then
    . scripts/win-env.sh
    ssh -n "$WIN_HOST" "if exist $WIN_DIR\\build\\winget rmdir /s /q $WIN_DIR\\build\\winget" || true
    ssh -n "$WIN_HOST" "mkdir $WIN_DIR\\build\\winget" >/dev/null
    scp -q -r "$OUT" "$WIN_HOST:$WIN_DIR_FWD/build/winget/"
    ssh -n "$WIN_HOST" "winget validate --manifest $WIN_DIR\\build\\winget\\$VERSION" | tr -d '\r' | tail -2
fi

[ "${NO_PR:-}" = 1 ] && exit 0

# the pull request, from a branch of the fork that is the upstream's master and these files
work=build/winget/repo
if [ ! -d "$work/.git" ]; then
    gh repo fork "$UPSTREAM" --clone=false >/dev/null 2>&1 || true
    git clone -q --filter=blob:none --no-checkout "https://github.com/$FORK.git" "$work"
    git -C "$work" remote add upstream "https://github.com/$UPSTREAM.git"
    git -C "$work" sparse-checkout set --no-cone /manifests/p/PostalSystems/
fi
branch="$ID-$VERSION"
git -C "$work" fetch -q upstream master
git -C "$work" checkout -q -B "$branch" upstream/master
target="$work/$(dirname "${OUT#build/winget/}")"
mkdir -p "$target"
cp -R "$OUT" "$target/"
git -C "$work" add "${OUT#build/winget/}"
git -C "$work" commit -q -m "New version: $ID version $VERSION"
git -C "$work" push -q -f origin "$branch"
if git -C "$work" ls-tree -d upstream/master "manifests/p/PostalSystems/InboxClassic" | grep -q .; then
    title="New version: $ID version $VERSION"
else
    title="New package: $ID version $VERSION"
fi
gh pr create --repo "$UPSTREAM" --head "${FORK%%/*}:$branch" --base master --title "$title" \
    --body "Inbox Classic $VERSION, the release's own signed installer: https://github.com/$REPO/releases/tag/v$VERSION"
