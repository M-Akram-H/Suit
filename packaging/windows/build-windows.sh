#!/usr/bin/env bash
# Builds Suit for Windows, on Linux, and makes its setup program:
#
#   out/dist/Suit-<version>-Setup.exe
#
# The setup program brings everything Suit needs: a Python of its own with Manim in it,
# and TinyTeX for formulas (packaging/bundle.py puts them together; the first time, that
# downloads about 250 MB, which is kept in target/bundle for the next time).
#
# Needs the Windows side of Rust and of GCC, NSIS, which makes the setup program, and
# Python 3.10 or newer:
#
#   rustup target add x86_64-pc-windows-gnu
#   sudo apt install mingw-w64 nsis python3-venv     (Fedora: mingw64-gcc mingw32-nsis)
set -euo pipefail

root="$(cd "$(dirname "$0")/../.." && pwd)"
version="$(sed -n 's/^version = "\(.*\)"$/\1/p' "$root/Cargo.toml" | head -1)"
target=x86_64-pc-windows-gnu

if ! command -v cargo >/dev/null 2>&1 && [ -f "$HOME/.cargo/env" ]; then
    . "$HOME/.cargo/env"
fi
for needed in cargo x86_64-w64-mingw32-gcc makensis python3; do
    command -v "$needed" >/dev/null 2>&1 || { echo "build-windows.sh: $needed was not found" >&2; exit 1; }
done

python3 "$root/packaging/rust-notices.py" --check
# Not optimised across crates, as Cargo.toml asks for elsewhere: a suit-cli.exe that was
# ended as it started on Windows (0xC0000005), though not under Wine, which is no proof
# that it runs. packaging/windows/test-windows.ps1 on Windows is.
export CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16
cargo build --release --locked --target "$target" --target-dir "$root/target/windows" \
    --manifest-path "$root/Cargo.toml" -p suit -p suit-cli

# What goes into the setup program, without what only a debugger would read.
stage="$root/target/windows/stage"
rm -rf "$stage"
mkdir -p "$stage" "$root/out/dist"
cp "$root/target/windows/$target/release/suit.exe" "$root/target/windows/$target/release/suit-cli.exe" "$stage/"
x86_64-w64-mingw32-strip "$stage/suit.exe" "$stage/suit-cli.exe"
python3 "$root/packaging/bundle.py" windows "$stage"

# What Windows lists as the size of the installed program, in kilobytes.
size="$(du -sk "$stage" | cut -f1)"
setup="$root/out/dist/Suit-$version-Setup.exe"
makensis -V2 -DVERSION="$version" -DBIN="$stage" -DROOT="$root" -DOUT="$setup" -DSIZE="$size" \
    "$root/packaging/windows/suit.nsi"
ls -l "$setup"
