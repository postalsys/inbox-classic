#!/bin/bash
# publish-linux-repos.sh: puts the packages in dist/ into the apt and dnf repositories on srv-04, with an SSH key for each
# that can only write files into that repository's folder (rrsync in the server's authorized_keys). Runs under
# with-gpg-key.sh, which signs their indexes.
set -euo pipefail

for name in APT_SSH_KEY RPM_SSH_KEY; do
    [ -n "${!name:-}" ] || { echo "::error::The secret $name of the release-signing environment is empty"; exit 1; }
done

umask 077
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
echo 'srv-04.emailengine.dev ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIMQlC6jmQ1qptZc9bcoFa9BYHXvtnpoUL2SnVIjUJ5rF' >"$work/known_hosts"
printf '%s\n' "$APT_SSH_KEY" >"$work/apt"
printf '%s\n' "$RPM_SSH_KEY" >"$work/rpm"
unset APT_SSH_KEY RPM_SSH_KEY
umask 022

ssh_with() {
    echo "ssh -i $work/$1 -o IdentitiesOnly=yes -o BatchMode=yes -o StrictHostKeyChecking=yes -o UserKnownHostsFile=$work/known_hosts"
}
# the root of the server's side is the folder of the repository
RSYNC_RSH=$(ssh_with apt) APT_DEST="andris@srv-04.emailengine.dev:" scripts/apt-repo.sh publish
RSYNC_RSH=$(ssh_with rpm) RPM_DEST="andris@srv-04.emailengine.dev:" scripts/dnf-repo.sh publish
