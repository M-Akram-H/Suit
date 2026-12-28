#!/usr/bin/env bash
# Runs Suit's AppImage on several Linux distributions, each in a clean container with
# nothing added but a font (a container has none; every desktop has some), and checks
# that it works there: that it uses the Python and LaTeX it brings, that Manim draws a
# text and a formula, and that a deck becomes a PDF. On the oldest it also makes a
# website of the deck, and on Ubuntu 24.04 it opens the window on a screen nobody sees
# and saves what it shows as out/appimage-test/window.png, then checks that Suit added
# itself to the applications menu. Needs Docker (or Podman with `DOCKER=podman`).
#
#   packaging/appimage/test-appimage.sh                       the newest AppImage
#   packaging/appimage/test-appimage.sh out/dist/Suit-….AppImage
#
# A container cannot mount the AppImage as a desktop does (that needs FUSE), so it is
# unpacked and run from there instead (APPIMAGE_EXTRACT_AND_RUN), which is otherwise the
# same.
#
# Packages come from each distribution's own servers, which now and then do not answer:
# installing them is tried three times, and what a failed try said is shown in full. What
# Suit does is tried once.
set -euo pipefail

root="$(cd "$(dirname "$0")/../.." && pwd)"
docker="${DOCKER:-docker}"
appimage="${1:-$(ls -t "$root"/out/dist/Suit-*-x86_64.AppImage | head -1)}"
test="$root/out/appimage-test"
mkdir -p "$test"
cp "$appimage" "$test/Suit.AppImage"
chmod 755 "$test/Suit.AppImage"

# Each distribution, and how a font is added to it.
distributions=(
    "ubuntu:20.04|apt-get update -qq && apt-get install -y -qq fonts-dejavu-core"
    "debian:12|apt-get update -qq && apt-get install -y -qq fonts-dejavu-core"
    "ubuntu:24.04|apt-get update -qq && apt-get install -y -qq fonts-dejavu-core"
    "fedora:44|dnf install -y -q dejavu-sans-fonts"
    "archlinux:latest|pacman -Sy --noconfirm --quiet ttf-dejavu"
    "opensuse/leap:15.6|zypper -q -n install dejavu-fonts"
)
oldest="ubuntu:20.04"
windowed="ubuntu:24.04"

failed=()
for entry in "${distributions[@]}"; do
    image="${entry%%|*}"
    fonts="${entry#*|}"
    echo "== $image"
    website=""
    [ "$image" = "$oldest" ] && website=1
    window=""
    if [ "$image" = "$windowed" ]; then
        window="apt-get install -y -qq xvfb mesa-vulkan-drivers libvulkan1 libxkbcommon-x11-0 \
            libx11-xcb1 libxcursor1 libxrandr2 libxi6"
    fi
    if ! "$docker" run --rm -e APPIMAGE_EXTRACT_AND_RUN=1 -e NO_CLEANUP=1 \
        -e WEBSITE="$website" -e WINDOW="${window:+1}" \
        -v "$test":/test -v "$root/examples":/examples:ro "$image" bash -euc "
            packages() {
                for try in 1 2 3; do
                    if ( eval \"\$1\" ) >/tmp/packages.log 2>&1; then
                        return 0
                    else
                        code=\$?
                    fi
                    echo \"Installing packages failed with \$code, try \$try of 3:\"
                    cat /tmp/packages.log
                    [ \$try = 3 ] || sleep 20
                done
                return 1
            }
            packages '$fonts'
            ${window:+packages '$window'}
            export HOME=/tmp/home
            mkdir -p \$HOME && cd \$HOME
            grep -m1 PRETTY_NAME /etc/os-release; ldd --version | head -1
            /test/Suit.AppImage cli doctor
            cp /examples/sample.suit.json .
            /test/Suit.AppImage cli pdf sample.suit.json
            ls -l sample.pdf
            if [ -n \"\$WEBSITE\" ]; then
                /test/Suit.AppImage cli website sample.suit.json --height 270 --no-pdf | tail -1
                ls -l sample-website/index.html
            fi
            if [ -n \"\$WINDOW\" ]; then
                Xvfb :5 -screen 0 1480x920x24 >/dev/null 2>&1 &
                sleep 2
                DISPLAY=:5 WGPU_BACKEND=vulkan timeout 300 /test/Suit.AppImage sample.suit.json \
                    --screenshot /test/window.png
                # Started as a person would, it adds itself to the menu.
                DISPLAY=:5 WGPU_BACKEND=vulkan timeout 25 /test/Suit.AppImage --new || true
                grep -H '^Exec=' \$HOME/.local/share/applications/suit-appimage.desktop
                ls \$HOME/.local/share/icons/hicolor/256x256/apps/suit.png \
                    \$HOME/.local/share/mime/packages/suit.xml
            fi
        "; then
        failed+=("$image")
    fi
done
[ -f "$test/window.png" ] && echo "The window as it opened: out/appimage-test/window.png"
if [ ${#failed[@]} -gt 0 ]; then
    echo "Failed on: ${failed[*]}"
    exit 1
fi
echo "Works on all of: ${distributions[*]%%|*}"
