#!/usr/bin/env bash
# Builds Suit's package for Ubuntu (22.04 and newer), Debian (12 and newer) and what is
# made from them, in a container, and leaves it in out/dist/. Needs Docker (or Podman
# with `DOCKER=podman`) and Python 3.10 or newer; nothing is installed on this computer.
#
#   packaging/debian/build-deb.sh
set -euo pipefail

root="$(cd "$(dirname "$0")/../.." && pwd)"
. "$root/packaging/linux/container.sh"
image="suit-deb-builder:u22"
version="$(sed -n 's/^version = "\(.*\)"$/\1/p' "$root/Cargo.toml" | head -1)"
python3 "$root/packaging/rust-notices.py" --check
python_archive="$(python3 "$root/packaging/bundle.py" linux-python)"
python_archive="${python_archive#"$root"/}"

"$docker" build -q -t "$image" "$root/packaging/debian" >/dev/null
mkdir -p "$root/out/dist" "$root/target/debian"

"$docker" run --rm "${as_me[@]}" \
    -e HOME=/tmp/home -e CARGO_HOME=/src/target/debian/cargo-home \
    -e PYTHON_ARCHIVE="$python_archive" -e VERSION="$version" \
    -v "$root":/src -w /src "$image" bash -euc '
        mkdir -p "$HOME"
        packaging/linux/build-programs.sh target/debian
        package=target/debian/package
        rm -rf "$package"
        packaging/linux/install.sh "$package" target/debian /usr/lib /usr/share/doc/suit
        install -Dm644 README.md "$package/usr/share/doc/suit/README.md"
        install -d "$package/DEBIAN"
        size="$(du -sk --exclude=DEBIAN "$package" | cut -f1)"
        sed -e "s/@VERSION@/$VERSION/" -e "s/@SIZE@/$size/" packaging/debian/control \
            >"$package/DEBIAN/control"
        dpkg-deb --build --root-owner-group "$package" "out/dist/suit_${VERSION}-1_amd64.deb"
    '
ls -l "$root/out/dist/suit_${version}-1_amd64.deb"
