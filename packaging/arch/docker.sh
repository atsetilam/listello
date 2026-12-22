#!/bin/sh
# Build the Arch package inside an up-to-date Arch container, so that it depends only on
# current Arch packages and not on what one machine happens to have installed.
#
#   BUILDDIR=/some/disk/build PKGDEST=/some/disk/out packaging/arch/docker.sh
set -eu

root=$(cd "$(dirname "$0")/../.." && pwd)
builddir=${BUILDDIR:-$root/../listello-arch-build}
pkgdest=${PKGDEST:-$builddir}
mkdir -p "$builddir" "$pkgdest"
# Docker needs absolute paths.
builddir=$(cd "$builddir" && pwd)
pkgdest=$(cd "$pkgdest" && pwd)

# The tree is handed over as a tarball: a git worktree's .git points outside the checkout.
(cd "$root" && git ls-files -z --cached --others --exclude-standard | tar --null -T - -cf "$builddir/source.tar")
docker run --rm \
  -v "$builddir:/build" -v "$pkgdest:/out" \
  -e HOST_UID="$(id -u)" -e HOST_GID="$(id -g)" \
  archlinux:latest sh -c '
    set -eu
    pacman -Syu --noconfirm --needed base-devel >/dev/null
    # makepkg refuses to run as root, and installs the dependencies with sudo.
    useradd -m builder
    echo "builder ALL=(ALL) NOPASSWD: ALL" > /etc/sudoers.d/builder
    rm -rf /build/listello
    mkdir /build/listello
    tar -C /build/listello -xf /build/source.tar
    chown -R builder: /build /out
    cd /build/listello/packaging/arch
    r=0
    runuser -u builder -- env BUILDDIR=/build/makepkg PKGDEST=/out \
      makepkg -sf --noconfirm --noprogressbar || r=$?
    chown -R "$HOST_UID:$HOST_GID" /build /out
    exit $r
  '
