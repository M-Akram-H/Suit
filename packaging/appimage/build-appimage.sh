#!/usr/bin/env bash
# Builds Suit's AppImage, one file that runs on any Linux distribution of the last years
# without being installed:
#
#   out/dist/Suit-<version>-x86_64.AppImage
#
# It brings everything Suit needs: Suit, a Python of its own with Manim in it, the
# libraries the two parts of Manim written in C draw with (Cairo and Pango), and TinyTeX
# for formulas. Needs Docker (or Podman with `DOCKER=podman`) and Python 3.10 or newer;
# nothing is installed on this computer. The first time it downloads about 600 MB (the
# images it builds in, the Python, TinyTeX and Manim's packages), kept for the next time.
#
# Suit is built in AlmaLinux 8, whose C library is older than that of every distribution
# it is for (see Dockerfile); the AppImage is packed in a Fedora container, which has the
# tool for its file system.
set -euo pipefail

root="$(cd "$(dirname "$0")/../.." && pwd)"
docker="${DOCKER:-docker}"
image="suit-appimage-builder:el8"
packer="suit-appimage-packer:f44"
version="$(sed -n 's/^version = "\(.*\)"$/\1/p' "$root/Cargo.toml" | head -1)"
python_archive="$(python3 "$root/packaging/bundle.py" linux-python)"
python_archive="${python_archive#"$root"/}"
runtime="$(python3 "$root/packaging/bundle.py" appimage-runtime)"
runtime="${runtime#"$root"/}"
text_sources="$(python3 "$root/packaging/bundle.py" text-sources | sed "s|^$root/||")"
out="target/appimage"
appimage="out/dist/Suit-$version-x86_64.AppImage"

python3 "$root/packaging/rust-notices.py" --check
"$docker" build -q -t "$image" "$root/packaging/appimage" >/dev/null
printf 'FROM fedora:44\nRUN dnf install -y squashfs-tools && dnf clean all\n' |
    "$docker" build -q -t "$packer" - >/dev/null
mkdir -p "$root/out/dist" "$root/$out"

# As the person who owns the source, so that what is built belongs to them as well.
"$docker" run --rm -u "$(id -u):$(id -g)" \
    -e HOME=/tmp/home -e CARGO_HOME=/src/$out/cargo-home \
    -e PYTHON_ARCHIVE="$python_archive" -e TEXT_SOURCES="$text_sources" -e OUT="$out" \
    -v "$root":/src -w /src "$image" bash -euc '
        mkdir -p "$HOME"
        cargo build --release --locked -p suit -p suit-cli --target-dir "$OUT"

        app="$OUT/AppDir"
        rm -rf "$app"
        mkdir -p "$app/usr/bin" "$app/usr/lib/suit" "$app/usr/share/doc/suit/licenses"
        cp "$OUT/release/suit" "$OUT/release/suit-cli" "$app/usr/bin/"
        strip --strip-unneeded "$app/usr/bin/suit" "$app/usr/bin/suit-cli"

        # The Python Suit brings, with exactly the packages all of Suit tests pass with.
        tar -xzf "$PYTHON_ARCHIVE" -C "$app/usr/lib/suit"
        python="$app/usr/lib/suit/python/bin/python3"
        pip() { "$python" -m pip --disable-pip-version-check --no-cache-dir "$@"; }

        # pycairo and ManimPango have no ready-made Linux wheels: they are compiled here,
        # against AlmaLinux 8 Cairo and a Pango compiled before them (build-text.sh).
        # Those libraries, and the ones they use in turn, go into python/lib/native,
        # where Suit has its Python look first, so that the machines the AppImage runs on
        # need not have any of them.
        text="$PWD/$OUT/text"
        # shellcheck disable=SC2086 # one source on each line, none with a space in it
        packaging/appimage/build-text.sh "$text" "$python" $TEXT_SOURCES
        PKG_CONFIG_PATH="$text/lib/pkgconfig" pip install --quiet --no-deps \
            --no-binary pycairo,ManimPango -c docker/constraints.txt pycairo ManimPango
        pip install --quiet -r requirements.txt -c docker/constraints.txt
        LD_LIBRARY_PATH="$text/lib" "$python" packaging/bundle.py native-libraries \
            "$app/usr/lib/suit/python" "$app/usr/share/doc/suit/licenses"
        install -Dm644 "$text/etc/fonts/fonts.conf" "$app/usr/lib/suit/python/etc/fonts/fonts.conf"
        LD_LIBRARY_PATH="$app/usr/lib/suit/python/lib/native" "$python" -c "if True:
            import manim, manim_slides, cairo, manimpango
            pango = manimpango.pango_version()
            assert tuple(map(int, pango.split(chr(46)))) >= (1, 44), pango"
        "$python" packaging/bundle.py linux-latex "$app/usr/lib/suit"
        "$python" packaging/bundle.py finish "$app/usr/lib/suit/python"

        # What a desktop shows of it, and what Suit adds to the menu when it is started.
        cp packaging/appimage/AppRun "$app/AppRun"
        cp packaging/linux/suit.desktop "$app/suit.desktop"
        cp crates/ui/assets/icon.png "$app/suit.png"
        ln -s suit.png "$app/.DirIcon"
        install -Dm644 packaging/linux/suit.desktop "$app/usr/share/applications/suit.desktop"
        install -Dm644 packaging/linux/suit.xml "$app/usr/share/mime/packages/suit.xml"
        install -Dm644 crates/ui/assets/icon.png "$app/usr/share/icons/hicolor/256x256/apps/suit.png"
        install -Dm644 -t "$app/usr/share/suit/examples" examples/*.suit.json
        cp LICENSE packaging/THIRD-PARTY.md README.md "$app/usr/share/doc/suit/"
        cp crates/ui/assets/fonts/Inter-LICENSE.txt packaging/licenses/Phosphor-LICENSE.txt \
            packaging/licenses/RUST-CRATES.txt "$app/usr/share/doc/suit/licenses/"
        du -sh "$app"
    '

# The AppImage: the program that mounts it, and its files as a SquashFS after it.
"$docker" run --rm -u "$(id -u):$(id -g)" -e OUT="$out" -e RUNTIME="$runtime" \
    -e APPIMAGE_FILE="$appimage" -v "$root":/src -w /src "$packer" bash -euc '
        rm -f "$OUT/suit.squashfs"
        mksquashfs "$OUT/AppDir" "$OUT/suit.squashfs" -root-owned -noappend -quiet \
            -comp zstd -Xcompression-level 19 -b 1M
        cat "$RUNTIME" "$OUT/suit.squashfs" > "$APPIMAGE_FILE"
        chmod 755 "$APPIMAGE_FILE"
        rm "$OUT/suit.squashfs"
    '
ls -l "$root/$appimage"
