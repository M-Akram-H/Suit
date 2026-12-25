#!/usr/bin/env bash
# Builds Suit's RPM for Fedora or for Red Hat Enterprise Linux (and what is made from it:
# AlmaLinux, Rocky Linux, CentOS Stream), in a container of that system, and leaves it in
# out/dist/. Needs Docker (or Podman with `DOCKER=podman`) and Python 3.10 or newer;
# nothing is installed on this computer.
#
#   packaging/linux/build-rpm.sh          for Fedora 44
#   FEDORA=43 packaging/linux/build-rpm.sh
#   EL=9 packaging/linux/build-rpm.sh     for Red Hat Enterprise Linux 9 (or EL=10)
#
# The package brings a Python of Suit's own with Manim in it: the Python is downloaded
# once (packaging/bundle.py) and Manim installed into it in the container, which compiles
# its two parts that are written in C against that system's Cairo and Pango.
set -euo pipefail

root="$(cd "$(dirname "$0")/../.." && pwd)"
. "$root/packaging/linux/container.sh"
if [ -n "${EL:-}" ]; then
    system="el$EL"
    image="suit-rpm-builder:el$EL"
    build=(-f "$root/packaging/linux/Dockerfile.el" --build-arg "EL=$EL")
else
    fedora="${FEDORA:-44}"
    system=fedora
    image="suit-rpm-builder:f$fedora"
    build=(--build-arg "FEDORA=$fedora")
fi
version="$(sed -n 's/^version = "\(.*\)"$/\1/p' "$root/Cargo.toml" | head -1)"
python3 "$root/packaging/rust-notices.py" --check
python_archive="$(python3 "$root/packaging/bundle.py" linux-python)"
python_archive="${python_archive#"$root"/}"

"$docker" build -q -t "$image" "${build[@]}" "$root/packaging/linux" >/dev/null
mkdir -p "$root/out/dist" "$root/target/$system"

"$docker" run --rm "${as_me[@]}" \
    -e HOME=/tmp/home -e CARGO_HOME="/src/target/$system/cargo-home" \
    -e PYTHON_ARCHIVE="$python_archive" -e TARGET="target/$system" -e VERSION="$version" \
    -v "$root":/src -w /src "$image" bash -euc '
        mkdir -p "$HOME"
        packaging/linux/build-programs.sh "$TARGET"
        rpmbuild -bb packaging/linux/suit.spec \
            --define "_topdir /tmp/home/rpmbuild" \
            --define "srcroot /src" \
            --define "suit_target /src/$TARGET" \
            --define "suit_version $VERSION"
        cp /tmp/home/rpmbuild/RPMS/*/suit-*.rpm out/dist/
        rpmlint /tmp/home/rpmbuild/RPMS/*/suit-*.rpm || true
    '
ls -l "$root"/out/dist/suit-"$version"-*.rpm
