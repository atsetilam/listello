#!/bin/sh
# Build the .deb in Debian 13 by default, or set IMAGE=ubuntu:26.04 for Ubuntu.
# Set PLATFORM=linux/arm64 to select ARM64. Otherwise Docker uses its default platform.
#
#   BUILDDIR=/some/disk/build PKGDEST=/some/disk/out packaging/debian/docker.sh
set -eu

root=$(cd "$(dirname "$0")/../.." && pwd)
builddir=${BUILDDIR:-$root/../listello-deb-build}
pkgdest=${PKGDEST:-$builddir}
mkdir -p "$builddir" "$pkgdest"

# The tree is handed over as a tarball (a git worktree's .git points outside the checkout, so
# git cannot run in the container); the build happens in BUILDDIR.
(cd "$root" && git ls-files -z --cached --others --exclude-standard | tar --null -T - -cf "$builddir/source.tar")
docker run --rm ${PLATFORM:+--platform "$PLATFORM"} \
  -v "$root:/src:ro" -v "$builddir:/build" -v "$pkgdest:/out" \
  -e SOURCE_TAR=/build/source.tar -e DEBIAN_FRONTEND=noninteractive \
  -e HOST_UID="$(id -u)" -e HOST_GID="$(id -g)" \
  "${IMAGE:-debian:trixie}" sh -c '
    set -eu
    apt-get update -qq
    apt-get install -y -qq --no-install-recommends \
      build-essential debhelper dpkg-dev ca-certificates fakeroot \
      curl clang libclang-dev pkgconf qt6-base-dev qt6-declarative-dev \
      libcairo2-dev libdbus-1-dev libfontconfig-dev libfreetype-dev libinput-dev \
      libpipewire-0.3-dev librsvg2-dev libudev-dev
    # Use stable Rust (1.92 or newer) independently of the distribution packages.
    curl --proto "=https" --tlsv1.2 -fsS https://sh.rustup.rs -o /tmp/rustup-init.sh
    sh /tmp/rustup-init.sh -y --profile minimal --no-modify-path
    export PATH="$HOME/.cargo/bin:$PATH"
    BUILDDIR=/build PKGDEST=/out /src/packaging/debian/build.sh
    chown -R "$HOST_UID:$HOST_GID" /build /out
  '
