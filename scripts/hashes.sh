#!/usr/bin/env bash
# Writes dist/hashes.txt, the SHA-256 of the release assets in dist, signed with the release GPG key. scripts/release.sh
# and .github/workflows/binaries.yml run it once dist has all of them:
#
#   scripts/hashes.sh <asset>...
set -euo pipefail
cd "$(dirname "$0")/.."
GPG_KEY="B6F07B59064F9CCA"
REPO="postalsys/inbox-classic"
VERSION=$(sed -n 's/^version = "\([0-9.]*\)"/\1/p' core/Cargo.toml | head -1)
commit=$(git rev-parse --short HEAD)
fail() {
    echo "$*" >&2
    exit 1
}

cd dist
for file in "$@"; do
    [ -f "$file" ] || fail "dist/${file} is missing: build its platform (PLATFORMS=...) first"
done
{
    echo "Inbox Classic ${VERSION} (https://github.com/${REPO})"
    echo ""
    echo "Signed with ${GPG_KEY}"
    echo "https://api.github.com/users/andris9/gpg_keys"
    echo ""
    echo "Built from ${commit}"
    echo ""
    openssl sha256 "$@"
} >hashes.txt
gpg --clearsign --default-key "$GPG_KEY" hashes.txt
mv hashes.txt.asc hashes.txt
# hashes.txt is what users verify, check that it carries a good signature of the release key in particular
gpg --verify --status-fd 1 hashes.txt 2>/dev/null | grep -q "^\[GNUPG:\] VALIDSIG [0-9A-F]*${GPG_KEY} " || fail "hashes.txt is not signed with ${GPG_KEY}"
