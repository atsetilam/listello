#!/usr/bin/env bash
# Build a fresh tree for one distribution. Never update a live repository in place.
set -euo pipefail

: "${GPG_KEY_ID:?Set GPG_KEY_ID to the repository signing key fingerprint}"
if [[ $# != 2 || ! -d $1 || -z $2 ]]; then
    echo "Usage: $0 DEB_DIRECTORY NEW_REPOSITORY_DIRECTORY" >&2
    exit 1
fi

shopt -s nullglob
debs=("$1"/*.deb)
if (( ! ${#debs[@]} )); then
    echo "No .deb files in $1" >&2
    exit 1
fi

umask 022
mkdir -- "$2"
for deb in "${debs[@]}"; do
    arch=$(dpkg-deb -f "$deb" Architecture)
    case "$arch" in
        amd64|arm64) ;;
        *) echo "Unsupported architecture in $deb: $arch" >&2; exit 1 ;;
    esac
    install -Dm644 -- "$deb" "$2/pool/main/$arch/${deb##*/}"
done

cd -- "$2"
suite=dists/stable
architectures=()
for pool in pool/main/*; do
    arch=${pool##*/}
    architectures+=("$arch")
    index=$suite/main/binary-$arch
    mkdir -p "$index"
    apt-ftparchive packages "$pool" > "$index/Packages"
    gzip -n -c "$index/Packages" > "$index/Packages.gz"
done

apt-ftparchive \
    -o APT::FTPArchive::Release::Origin=listello \
    -o APT::FTPArchive::Release::Suite=stable \
    -o APT::FTPArchive::Release::Codename=stable \
    -o APT::FTPArchive::Release::Components=main \
    -o APT::FTPArchive::Release::Architectures="${architectures[*]}" \
    release "$suite" > Release
mv Release "$suite/"
cd "$suite"
gpg --batch --local-user "$GPG_KEY_ID" --clearsign --output InRelease Release
gpg --batch --local-user "$GPG_KEY_ID" --armor --detach-sign --output Release.gpg Release
