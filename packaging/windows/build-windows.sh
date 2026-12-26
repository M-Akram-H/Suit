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
#   rustup toolchain install 1.100.1 --target x86_64-pc-windows-gnu     (not 1.101: below)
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
cargo build --release --locked --target "$target" --target-dir "$root/target/windows" \
    --manifest-path "$root/Cargo.toml" -p suit -p suit-cli

# Rust 1.101 keeps what belongs to a thread in another way than those before it, and GNU ld
# 2.41 then marks places as addresses that are none. Windows changes them when it loads the
# program, which ends as it starts, without a word; under Wine it runs.
for program in suit suit-cli; do
    wrong="$(x86_64-w64-mingw32-objdump -p "$root/target/windows/$target/release/$program.exe" |
        grep -c HIGHLOW || true)"
    if [ "$wrong" != 0 ]; then
        echo "build-windows.sh: $program.exe would not start on Windows: $wrong wrong relocations." >&2
        echo "Build it with Rust 1.100.1, which .github/workflows/windows.yml uses:" >&2
        echo "  RUSTUP_TOOLCHAIN=1.100.1 packaging/windows/build-windows.sh" >&2
        exit 1
    fi
done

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
