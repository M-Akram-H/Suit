#!/usr/bin/env bash
# Run as root in a clean container into which Suit's package has just been installed,
# with Xvfb: checks Suit as a person would use it. The examples are in /examples, and the
# picture of the window is left in /test/window.png.
set -euo pipefail
useradd -m ada
su ada -c '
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
'
cp /tmp/window.png /test/window.png
