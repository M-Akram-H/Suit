#!/usr/bin/env bash
# Installs Suit's RPM into a clean Fedora container, as a person would, and checks that
# it works there: that dnf finds everything it requires, that Suit uses the Python it
# brings, that Manim draws a text and a formula, that a deck becomes a PDF and a website,
# and that the window opens and shows the sample deck (on a screen nobody sees, saved as
# out/fedora/window.png). Needs Docker (or Podman with `DOCKER=podman`).
#
#   packaging/linux/test-rpm.sh                     the newest RPM in out/dist
#   packaging/linux/test-rpm.sh out/dist/suit-….rpm
set -euo pipefail

root="$(cd "$(dirname "$0")/../.." && pwd)"
docker="${DOCKER:-docker}"
fedora="${FEDORA:-44}"
rpm="${1:-$(ls -t "$root"/out/dist/suit-*.fc"$fedora".x86_64.rpm | head -1)}"
mkdir -p "$root/out/fedora"
cp "$rpm" "$root/out/fedora/suit.rpm"

"$docker" run --rm -v "$root/out/fedora":/test -v "$root/examples":/examples:ro \
    "fedora:$fedora" bash -euc '
        dnf install -y -q /test/suit.rpm xorg-x11-server-Xvfb mesa-vulkan-drivers \
            >/test/dnf.log 2>&1 || { tail -20 /test/dnf.log; exit 1; }
        echo "installed: $(rpm -q suit), $(du -sh /usr/lib64/suit | cut -f1) in /usr/lib64/suit"
        useradd -m ada
        su ada -c "
            set -e
            cd ~
            suit-cli doctor
            cp /examples/sample.suit.json .
            suit-cli pdf sample.suit.json
            suit-cli website sample.suit.json --height 270 --no-pdf | tail -1
            ls -l sample.pdf sample-website/index.html
            Xvfb :5 -screen 0 1480x920x24 >/dev/null 2>&1 &
            sleep 2
            DISPLAY=:5 WGPU_BACKEND=vulkan timeout 300 suit sample.suit.json --screenshot /tmp/window.png
        "
        cp /tmp/window.png /test/window.png
    '
echo "The window as it opened: out/fedora/window.png"
