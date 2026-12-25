#!/usr/bin/env bash
# Installs Suit's Debian package into a clean container, as a person would, and checks
# that it works there (packaging/linux/try.sh). Needs Docker or Podman.
#
#   packaging/debian/test-deb.sh                   on Ubuntu 24.04
#   FROM=ubuntu:22.04 packaging/debian/test-deb.sh
#   FROM=debian:13 packaging/debian/test-deb.sh
set -euo pipefail

root="$(cd "$(dirname "$0")/../.." && pwd)"
. "$root/packaging/linux/container.sh"
from="${FROM:-ubuntu:24.04}"
deb="${1:-$(ls -t "$root"/out/dist/suit_*_amd64.deb | head -1)}"
mkdir -p "$root/out/debian"
cp "$deb" "$root/out/debian/suit.deb"

"$docker" run --rm -v "$root/out/debian":/test -v "$root/examples":/examples:ro \
    -v "$root/packaging/linux/try.sh":/try.sh:ro --security-opt label=disable \
    "$from" bash -euc '
        export DEBIAN_FRONTEND=noninteractive
        { apt-get update -qq
          apt-get install -y -qq /test/suit.deb xvfb xauth mesa-vulkan-drivers; } \
            >/test/apt.log 2>&1 || { tail -20 /test/apt.log; exit 1; }
        echo "installed: $(dpkg-query -W -f="\${Package} \${Version}" suit)"
        /try.sh
    '
echo "The window as it opened: out/debian/window.png"
