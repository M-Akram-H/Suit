#!/usr/bin/env bash
# Builds Suit's package for Arch Linux and Omarchy (see PKGBUILD) in a container, and
# leaves it in out/dist/. Needs Docker (or Podman with `DOCKER=podman`); nothing is
# installed on this computer.
#
#   packaging/arch/build-pkg.sh
set -euo pipefail

root="$(cd "$(dirname "$0")/../.." && pwd)"
. "$root/packaging/linux/container.sh"
image="suit-arch-builder"
python3 "$root/packaging/rust-notices.py" --check

"$docker" build -q -t "$image" "$root/packaging/arch" >/dev/null
mkdir -p "$root/out/dist" "$root/target/arch"

"$docker" run --rm "${as_me[@]}" -e HOME=/tmp/home \
    -e BUILDDIR=/src/target/arch/makepkg -e PKGDEST=/src/out/dist \
    -v "$root":/src -w /src/packaging/arch "$image" bash -euc '
        mkdir -p "$HOME"
        # --nodeps: what Suit needs when it runs is not needed to build it.
        makepkg --force --nodeps --noconfirm
    '
ls -l "$root"/out/dist/suit-*.pkg.tar.zst
