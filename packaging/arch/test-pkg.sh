#!/usr/bin/env bash
# Installs Suit's Arch package into a clean container, as a person would, and checks that
# it works there (packaging/linux/try.sh). Needs Docker or Podman.
set -euo pipefail

root="$(cd "$(dirname "$0")/../.." && pwd)"
. "$root/packaging/linux/container.sh"
package="${1:-$(ls -t "$root"/out/dist/suit-*.pkg.tar.zst | head -1)}"
mkdir -p "$root/out/arch"
cp "$package" "$root/out/arch/suit.pkg.tar.zst"

"$docker" run --rm -v "$root/out/arch":/test -v "$root/examples":/examples:ro \
    -v "$root/packaging/linux/try.sh":/try.sh:ro --security-opt label=disable \
    archlinux:base bash -euc '
        { pacman -Syu --noconfirm
          pacman -U --noconfirm /test/suit.pkg.tar.zst
          pacman -S --noconfirm --needed xorg-server-xvfb vulkan-swrast; } \
            >/test/pacman.log 2>&1 || { tail -20 /test/pacman.log; exit 1; }
        echo "installed: $(pacman -Q suit)"
        test -x /usr/bin/suit-omarchy
        /try.sh
    '
echo "The window as it opened: out/arch/window.png"
