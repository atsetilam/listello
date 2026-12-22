#!/usr/bin/env bash
# Build a fresh signed tree with one suite per distribution release. Never update a live
# repository in place.
#
#   GPG_KEY_ID=FINGERPRINT make-repo.sh NEW_DIRECTORY SUITE=DEB_DIRECTORY...
set -euo pipefail

: "${GPG_KEY_ID:?Set GPG_KEY_ID to the repository signing key fingerprint}"
if (( $# < 2 )) || [[ -z $1 ]]; then
    echo "Usage: $0 NEW_REPOSITORY_DIRECTORY SUITE=DEB_DIRECTORY..." >&2
    exit 1
fi

shopt -s nullglob
repo=$1
shift
for pair in "$@"; do
    suite=${pair%%=*}
    if [[ $pair != *=* || ! $suite =~ ^[a-z][a-z0-9-]*$ || ! -d ${pair#*=} ]]; then
        echo "Expected SUITE=DEB_DIRECTORY, got: $pair" >&2
        exit 1
    fi
    debs=("${pair#*=}"/*.deb)
    if (( ! ${#debs[@]} )); then
        echo "No .deb files in ${pair#*=}" >&2
        exit 1
    fi
done

umask 022
mkdir -- "$repo"
# The packages for two releases can have the same file name, so each suite has its own pool.
for pair in "$@"; do
    suite=${pair%%=*}
    for deb in "${pair#*=}"/*.deb; do
        arch=$(dpkg-deb -f "$deb" Architecture)
        case "$arch" in
            amd64|arm64) ;;
            *) echo "Unsupported architecture in $deb: $arch" >&2; exit 1 ;;
        esac
        install -Dm644 -- "$deb" "$repo/pool/$suite/main/$arch/${deb##*/}"
    done
done

cd -- "$repo"
for pair in "$@"; do
    suite=${pair%%=*}
    dist=dists/$suite
    architectures=()
    for pool in "pool/$suite/main"/*; do
        arch=${pool##*/}
        architectures+=("$arch")
        index=$dist/main/binary-$arch
        mkdir -p "$index"
        apt-ftparchive packages "$pool" > "$index/Packages"
        gzip -n -k "$index/Packages"
    done
    apt-ftparchive \
        -o APT::FTPArchive::Release::Origin=listello \
        -o APT::FTPArchive::Release::Label=listello \
        -o APT::FTPArchive::Release::Suite="$suite" \
        -o APT::FTPArchive::Release::Codename="$suite" \
        -o APT::FTPArchive::Release::Components=main \
        -o APT::FTPArchive::Release::Architectures="${architectures[*]}" \
        release "$dist" > Release
    mv Release "$dist/"
    gpg --batch --local-user "$GPG_KEY_ID" --clearsign --output "$dist/InRelease" "$dist/Release"
    gpg --batch --local-user "$GPG_KEY_ID" --armor --detach-sign --output "$dist/Release.gpg" "$dist/Release"
done
