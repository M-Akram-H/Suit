#!/usr/bin/env bash
# Builds Suit for Macs with Apple silicon, on such a Mac:
#
#   out/dist/Suit-<version>-arm64.dmg
#
# The disk image holds Suit.app, to be dragged into Applications: Suit, a Python of its own
# with Manim in it, and TinyTeX for formulas. It shows Suit's licence agreement, to be
# accepted, before it opens. Suit runs on macOS 14 Sonoma and newer.
#
# Needs Xcode's command line tools, Rust, Python 3.10 or newer, pkg-config (Homebrew's
# pkgconf) and an internet connection the first time; the downloads are checked against
# the checksums in bundle.py and kept in target/bundle for the next time. Nothing is
# installed on the Mac: the tools the build uses go into target/bundle/tools-macos.
#
# Suit.app is signed ad hoc, which is enough for the Mac that built it; a Mac it is
# downloaded to asks for it to be allowed once (docs/02-installing.md). To sign it with a
# Developer ID, under the hardened runtime, and have Apple notarize it:
#
#   SUIT_SIGN_IDENTITY="Developer ID Application: Name (TEAMID)"
#                     the certificate in the keychain to sign Suit.app and the disk image
#                     with
#   SUIT_NOTARY_PROFILE=name
#                     the credentials stored with `xcrun notarytool store-credentials
#                     name`; the disk image is then notarized and the ticket stapled to it
set -euo pipefail

root="$(cd "$(dirname "$0")/../.." && pwd)"
cd "$root"
version="$(sed -n 's/^version = "\(.*\)"$/\1/p' Cargo.toml | head -1)"
export MACOSX_DEPLOYMENT_TARGET=14.0
target=aarch64-apple-darwin
out="target/macos"
app="$out/Suit.app"
resources="$app/Contents/Resources"
dmg="out/dist/Suit-$version-arm64.dmg"
identity="${SUIT_SIGN_IDENTITY:--}"

[[ "$(uname -s)-$(uname -m)" == "Darwin-arm64" ]] || {
    echo "build-macos: builds on a Mac with Apple silicon only" >&2
    exit 1
}
python3 packaging/rust-notices.py --check
tools="$(python3 packaging/bundle.py macos-tools)"
python_archive="$(python3 packaging/bundle.py macos-python)"
cairo_sources=()
while IFS= read -r source; do
    cairo_sources+=("$source")
done < <(python3 packaging/bundle.py cairo-sources)
mkdir -p out/dist

# Suit itself.
rustup target add "$target" >/dev/null 2>&1 || true
cargo build --release --locked -p suit -p suit-cli --target "$target" --target-dir "$out"
rm -rf "$app"
mkdir -p "$app/Contents/MacOS" "$resources/licenses" "$resources/examples"
cp "$out/$target/release/suit" "$out/$target/release/suit-cli" "$app/Contents/MacOS/"
strip -x "$app/Contents/MacOS/suit" "$app/Contents/MacOS/suit-cli"
sed "s/@VERSION@/$version/g" packaging/macos/Info.plist >"$app/Contents/Info.plist"
printf 'APPL????' >"$app/Contents/PkgInfo"
cp packaging/macos/suit.icns "$resources/"

# The Python Suit brings, with exactly the packages all of Suit's tests pass with.
tar -xzf "$python_archive" -C "$resources"
python="$resources/python/bin/python3"
pip() { "$python" -m pip --disable-pip-version-check --no-cache-dir --quiet "$@"; }

# pycairo has no ready-made wheel for Macs: it is compiled here, against a Cairo compiled
# before it (build-cairo.sh), and that Cairo is put into its wheel (delocate), as the
# wheels of the other packages carry the libraries they use.
cairo="$root/$out/cairo"
packaging/macos/build-cairo.sh "$cairo" "$tools" "${cairo_sources[@]}"
wheels="$out/wheels"
rm -rf "$wheels"
PKG_CONFIG_LIBDIR="$cairo/lib/pkgconfig" PKG_CONFIG_PATH="" \
    pip wheel --no-deps --no-binary pycairo -c docker/constraints.txt -w "$wheels" pycairo
"$tools/delocate-wheel" --require-archs arm64 -w "$wheels/whole" "$wheels"/pycairo-*.whl
pip install --no-deps "$wheels"/whole/pycairo-*.whl
pip install -r requirements.txt -c docker/constraints.txt
"$python" -c "if True:
    import cairo, manim, manim_slides, manimpango
    print('build-macos: Cairo', cairo.cairo_version_string(), 'Pango', manimpango.pango_version())"
python3 packaging/bundle.py macos-latex "$resources"
"$python" packaging/bundle.py finish "$resources/python"

# Mach-O files: every program and library Suit.app holds, one on a line (not the object
# files Python keeps for building programs with it, which are not signed); with `fat`,
# only those made for Intel Macs as well.
machos() {
    python3 - "$@" <<'EOF'
import struct, sys
from pathlib import Path

for path in sorted(Path(sys.argv[1]).rglob("*")):
    if path.is_symlink() or not path.is_file():
        continue
    with open(path, "rb") as file:
        head = file.read(16)
    if len(head) < 16:
        continue
    magic, count = struct.unpack(">II", head[:8])
    # A file for several processors starts with 0xcafebabe and their number, which a
    # Java class (that starts so too) never has this small.
    fat = magic == 0xCAFEBABE and count < 20
    # One for a single processor says what it is: a program, a library or a bundle (2,
    # 6, 8), or an object file (1), which is left out.
    kind = struct.unpack("<I", head[12:16])[0]
    thin = head[:4] in (b"\xcf\xfa\xed\xfe", b"\xce\xfa\xed\xfe") and kind in (2, 6, 8)
    if fat or (thin and sys.argv[2:] != ["fat"]):
        print(path)
EOF
}

# TeX Live's programs are made for Intel Macs as well; only the half for Apple silicon is
# kept, which halves them.
while IFS= read -r program; do
    if lipo -archs "$program" | grep -qw arm64; then
        lipo "$program" -thin arm64 -output "$program.arm64"
        mv "$program.arm64" "$program"
    fi
done < <(machos "$resources/TinyTeX" fat)

# What the person reads: the licence, who made what Suit brings, and examples.
cp LICENSE "$resources/LICENSE.txt"
cp packaging/THIRD-PARTY.md "$resources/THIRD-PARTY.txt"
cp crates/ui/assets/fonts/Inter-LICENSE.txt packaging/licenses/Phosphor-LICENSE.txt \
    packaging/licenses/RUST-CRATES.txt "$cairo"/licenses/* "$resources/licenses/"
cp examples/*.suit.json "$resources/examples/"

# Signing, from the inside out: every program and library, then Suit's second program,
# then Suit.app, which seals everything in it. A Developer ID signs under the hardened
# runtime, with a time stamp, as notarization asks.
# Extended attributes (what the Finder or a download left on a file) are not allowed in a
# signed app.
xattr -cr "$app"
options=(--force --sign "$identity")
if [[ "$identity" != "-" ]]; then
    options+=(--options runtime --timestamp --entitlements packaging/macos/entitlements.plist)
fi
machos "$resources" | tr '\n' '\0' | xargs -0 -n 200 codesign "${options[@]}"
codesign "${options[@]}" "$app/Contents/MacOS/suit-cli"
codesign "${options[@]}" "$app"
codesign --verify --deep --strict "$app"
du -sh "$app"

# The disk image, with the licence agreement and the window drawn for it (art.py).
rm -f "$dmg"
"$tools/dmgbuild" -s packaging/macos/dmg-settings.py -D app="$app" -D licence=LICENSE \
    "Suit $version" "$dmg"
if [[ "$identity" != "-" ]]; then
    codesign --force --sign "$identity" --timestamp "$dmg"
fi
if [[ -n "${SUIT_NOTARY_PROFILE:-}" ]]; then
    xcrun notarytool submit "$dmg" --keychain-profile "$SUIT_NOTARY_PROFILE" --wait
    xcrun stapler staple "$dmg"
fi
ls -l "$dmg"
