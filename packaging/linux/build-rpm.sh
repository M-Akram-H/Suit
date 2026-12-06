#!/usr/bin/env bash
# Builds Suit's RPM for Fedora, in a Fedora container, and leaves it in out/dist/.
# Needs Docker (or Podman with `DOCKER=podman`) and Python 3.10 or newer; nothing is
# installed on this computer.
#
#   packaging/linux/build-rpm.sh          for Fedora 44
#   FEDORA=43 packaging/linux/build-rpm.sh
#
# The package brings a Python of Suit's own with Manim in it: the Python is downloaded
# once (packaging/bundle.py) and Manim installed into it in the container, which compiles
# its two parts that are written in C against Fedora's Cairo and Pango.
set -euo pipefail

root="$(cd "$(dirname "$0")/../.." && pwd)"
docker="${DOCKER:-docker}"
fedora="${FEDORA:-44}"
image="suit-rpm-builder:f$fedora"
version="$(sed -n 's/^version = "\(.*\)"$/\1/p' "$root/Cargo.toml" | head -1)"
python3 "$root/packaging/rust-notices.py" --check
python_archive="$(python3 "$root/packaging/bundle.py" linux-python)"
python_archive="${python_archive#"$root"/}"

"$docker" build -q -t "$image" --build-arg "FEDORA=$fedora" "$root/packaging/linux" >/dev/null
mkdir -p "$root/out/dist" "$root/target/fedora"

# As the person who owns the source, so that what is built belongs to them as well.
"$docker" run --rm -u "$(id -u):$(id -g)" \
    -e HOME=/tmp/home -e CARGO_HOME=/src/target/fedora/cargo-home \
    -e PYTHON_ARCHIVE="$python_archive" \
    -v "$root":/src -w /src "$image" bash -euc '
        mkdir -p "$HOME"
        cargo build --release --locked -p suit -p suit-cli --target-dir target/fedora

        # The Python Suit brings, with exactly the packages all of Suit tests pass with.
        rm -rf target/fedora/python
        tar -xzf "$PYTHON_ARCHIVE" -C target/fedora
        python=target/fedora/python/bin/python3
        "$python" -m pip install --no-cache-dir --quiet --disable-pip-version-check \
            -r requirements.txt -c docker/constraints.txt
        "$python" -c "import manim, manim_slides, cairo, manimpango"
        "$python" packaging/bundle.py finish target/fedora/python

        rpmbuild -bb packaging/linux/suit.spec \
            --define "_topdir /tmp/home/rpmbuild" \
            --define "srcroot /src" \
            --define "suit_version '"$version"'"
        cp /tmp/home/rpmbuild/RPMS/*/suit-*.rpm out/dist/
        rpmlint out/dist/suit-'"$version"'-*.rpm || true
    '
ls -l "$root"/out/dist/suit-"$version"-*.rpm
