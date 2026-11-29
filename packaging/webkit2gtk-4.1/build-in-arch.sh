#!/bin/bash
# Runs inside archlinux:latest with the repository at /src: builds packaging/webkit2gtk-4.1.
set -euo pipefail
pacman -Syu --noconfirm --needed base-devel
useradd -m builder
cd /src/packaging/webkit2gtk-4.1
deps=$(bash -c 'source PKGBUILD; printf "%s\n" "${depends[@]}" "${makedepends[@]}"')
pacman -S --noconfirm --needed $deps
chown -R builder: .
# The source tarball's sha256 is pinned in the PKGBUILD; its PGP signature is not checked.
su builder -c 'CMAKE_BUILD_PARALLEL_LEVEL=4 makepkg --nodeps --skippgpcheck --noconfirm'
sha256sum ./*.pkg.tar.zst | tee SHA256SUMS
