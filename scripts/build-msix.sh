#!/usr/bin/env bash
# Builds the Microsoft Store package dist/InboxClassic.msix, from the Mac, out of what scripts/build-installer.sh
# staged in dist/InboxClassic (run that first: the same signed exe and notices go into both):
#
#   1. fills in installer/msix/AppxManifest.xml and draws the package's logos from app/res (rsvg-convert)
#   2. packs it with makeappx on the Windows build machine and copies it back
#
# PREPARE_ONLY=yes stops after step 1, .github/workflows/after-release.yml packs it on a Windows runner.
#
# The package identity is the one Partner Center gives the app (Apps and games > Inbox Classic > Product identity,
# Store ID 9NHFWZ6LV51F): Package/Identity/Name, Package/Identity/Publisher and PublisherDisplayName, which the
# manifest must carry exactly. MSIX_NAME and MSIX_PUBLISHER replace the first two. The Store signs what is uploaded,
# so the package is left unsigned, unless TEST_SIGN=1: then it is built for the test publisher "CN=Postal Systems
# Test" and signed with its self-signed certificate on the build machine (made there once and trusted in
# LocalMachine\TrustedPeople), for installing it there with Add-AppxPackage, which has to run on the desktop (a
# scheduled task), not over SSH.
set -euo pipefail
cd "$(dirname "$0")/.."
. scripts/win-env.sh

NAME=${MSIX_NAME:-PostalSystems.InboxClassic}
PUBLISHER=${MSIX_PUBLISHER:-CN=C2A1BC25-684A-4250-A5DD-CAE0D1120ECD}
[ "${TEST_SIGN:-}" = 1 ] && PUBLISHER="CN=Postal Systems Test"
VERSION=$(sed -n 's/^version = "\([0-9.]*\)"/\1/p' core/Cargo.toml | head -1)
SDK='C:\Program Files (x86)\Windows Kits\10\bin\10.0.26100.0\x64'

if [ ! -f dist/InboxClassic/InboxClassic.exe ]; then
    echo "dist/InboxClassic/InboxClassic.exe is missing: run scripts/build-installer.sh first" >&2
    exit 1
fi

PKG=build/msix/pkg
rm -rf build/msix
mkdir -p "$PKG/Assets"
cp dist/InboxClassic/* "$PKG/"
# & and < can not be in a certificate subject here, | not in either value: sed's separator
sed -e "s|@NAME@|$NAME|" -e "s|@PUBLISHER@|$PUBLISHER|" -e "s|@VERSION@|$VERSION.0|" \
    installer/msix/AppxManifest.xml > "$PKG/AppxManifest.xml"

# the Start menu's and taskbar's sizes, the small ones from the icon drawn for them, as build-icons.sh does
logo() { rsvg-convert -w "$2" -h "$2" "$1" -o "$PKG/Assets/$3"; }
for size in 16 24 32 48 256; do
    icon=app/res/app-icon.svg
    [ "$size" -le 32 ] && icon=app/res/app-icon-small.svg
    logo "$icon" "$size" "Square44x44Logo.targetsize-${size}.png"
    logo "$icon" "$size" "Square44x44Logo.targetsize-${size}_altform-unplated.png"
done
logo app/res/app-icon.svg 44 Square44x44Logo.png
logo app/res/app-icon.svg 150 Square150x150Logo.png
logo app/res/app-icon.svg 50 StoreLogo.png

[ "${PREPARE_ONLY:-}" != yes ] || exit 0

echo "Packing ${NAME} ${VERSION}.0 on ${WIN_HOST}"
REMOTE="$WIN_DIR\\build\\msix"
ssh -n "$WIN_HOST" "if exist $REMOTE rmdir /s /q $REMOTE"
ssh -n "$WIN_HOST" "mkdir $REMOTE"
COPYFILE_DISABLE=1 tar -czf build/msix/pkg.tgz -C build/msix pkg
scp -q build/msix/pkg.tgz "$WIN_HOST:$WIN_DIR_FWD/build/msix/pkg.tgz"
ssh -n "$WIN_HOST" "tar -xzf $WIN_DIR_FWD/build/msix/pkg.tgz -C $WIN_DIR_FWD/build/msix"
ssh -n "$WIN_HOST" "\"$SDK\\makeappx.exe\" pack /o /d $REMOTE\\pkg /p $REMOTE\\InboxClassic.msix" | tail -1

if [ "${TEST_SIGN:-}" = 1 ]; then
    ssh -n "$WIN_HOST" "powershell -NoProfile -Command \"\$c = Get-ChildItem Cert:\\CurrentUser\\My | Where-Object { \$_.Subject -eq '$PUBLISHER' } | Select-Object -First 1; if (-not \$c) { \$c = New-SelfSignedCertificate -Type Custom -Subject '$PUBLISHER' -KeyUsage DigitalSignature -CertStoreLocation Cert:\\CurrentUser\\My -TextExtension @('2.5.29.37={text}1.3.6.1.5.5.7.3.3', '2.5.29.19={text}'); Export-Certificate -Cert \$c -FilePath $REMOTE\\test.cer | Out-Null; Import-Certificate -FilePath $REMOTE\\test.cer -CertStoreLocation Cert:\\LocalMachine\\TrustedPeople | Out-Null }; & '$SDK\\signtool.exe' sign /fd SHA256 /sha1 \$c.Thumbprint $REMOTE\\InboxClassic.msix\"" | tail -1
fi

mkdir -p dist
rm -f dist/InboxClassic.msix
scp -q "$WIN_HOST:$WIN_DIR_FWD/build/msix/InboxClassic.msix" dist/InboxClassic.msix
shasum -a 256 dist/InboxClassic.msix
