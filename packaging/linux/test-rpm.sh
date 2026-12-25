#!/usr/bin/env bash
# Installs Suit's RPM into a clean container of the system it is for, as a person would, and checks that
# it works there: that dnf finds everything it requires, that Suit uses the Python it
# brings, that Manim draws a text and a formula, that a deck becomes a PDF and a website,
# and that the window opens and shows the sample deck (on a screen nobody sees, saved as
# out/fedora/window.png). Needs Docker (or Podman with `DOCKER=podman`).
#
#   packaging/linux/test-rpm.sh                     the newest RPM in out/dist
#   packaging/linux/test-rpm.sh out/dist/suit-….rpm
#   EL=9 packaging/linux/test-rpm.sh                for Red Hat Enterprise Linux 9
set -euo pipefail

root="$(cd "$(dirname "$0")/../.." && pwd)"
. "$root/packaging/linux/container.sh"
if [ -n "${EL:-}" ]; then
    system="el$EL" tag="el$EL" from="almalinux:$EL"
    # Two of the LaTeX packages are in EPEL there.
    before="dnf install -y -q epel-release >/dev/null"
else
    system=fedora tag="fc${FEDORA:-44}" from="fedora:${FEDORA:-44}"
    before=true
fi
rpm="${1:-$(ls -t "$root"/out/dist/suit-*."$tag".x86_64.rpm | head -1)}"
mkdir -p "$root/out/$system"
cp "$rpm" "$root/out/$system/suit.rpm"

"$docker" run --rm -e BEFORE="$before" -v "$root/out/$system":/test \
    -v "$root/examples":/examples:ro -v "$root/packaging/linux/try.sh":/try.sh:ro \
    --security-opt label=disable "$from" bash -euc '
        eval "$BEFORE"
        dnf install -y -q /test/suit.rpm xorg-x11-server-Xvfb mesa-vulkan-drivers \
            >/test/dnf.log 2>&1 || { tail -20 /test/dnf.log; exit 1; }
        echo "installed: $(rpm -q suit), $(du -sh /usr/lib64/suit | cut -f1) in /usr/lib64/suit"
        /try.sh
    '
echo "The window as it opened: out/$system/window.png"
