#!/usr/bin/env bash
# Compiles Cairo for pycairo on a Mac with Apple silicon, and what it needs that macOS
# does not have (Pixman, libpng), into PREFIX:
#
#   packaging/macos/build-cairo.sh PREFIX TOOLS SOURCE...
#
# TOOLS is the folder with Meson and Ninja in it (bundle.py macos-tools), and the sources
# are those bundle.py cairo-sources fetched, in the order it gives them. Called by
# build-macos.sh. Cairo draws on its own (into pictures) and through Quartz, and
# lays text out with Core Text: Manim gives it shapes only, and ManimPango brings its own
# Cairo and Pango for text. Everything is built for macOS 14 and newer, as Suit is. What
# was built is kept, and built again only when the sources or this script change.
set -euo pipefail

prefix="$1"
tools="$2"
shift 2
stamp="$prefix/.built-from"
sources="$(basename -a "$@"; shasum -a 256 <"$0")"
if [[ -f "$stamp" && "$(cat "$stamp")" == "$sources" ]]; then
    echo "build-cairo: $prefix is up to date"
    exit 0
fi

export MACOSX_DEPLOYMENT_TARGET="${MACOSX_DEPLOYMENT_TARGET:-14.0}"
export PATH="$tools:$PATH"
# Only what is built here is found, not what Homebrew may have put on the Mac.
export PKG_CONFIG_LIBDIR="$prefix/lib/pkgconfig"
export PKG_CONFIG_PATH=""
command -v pkg-config >/dev/null || {
    echo "build-cairo: needs pkg-config (brew install pkgconf)" >&2
    exit 1
}

rm -rf "$prefix"
mkdir -p "$prefix/lib/pkgconfig"
# macOS has zlib, which libpng asks for, but no pkg-config file for it.
cat >"$prefix/lib/pkgconfig/zlib.pc" <<EOF
Name: zlib
Description: The zlib of macOS
Version: 1.2.12
Libs: -lz
Cflags:
EOF
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
for source in "$@"; do
    tar -xf "$source" -C "$work"
done
jobs="$(sysctl -n hw.ncpu)"

meson_build() {
    local name="$1"
    shift
    meson setup "$work/build-$name" "$work/$name"-* --prefix "$prefix" --libdir lib \
        --buildtype release --wrap-mode nofallback "$@"
    ninja -C "$work/build-$name" -j "$jobs" install >/dev/null
}

meson_build pixman -Dtests=disabled -Ddemos=disabled -Dgtk=disabled -Dlibpng=disabled \
    -Dopenmp=disabled

(
    cd "$work"/libpng-*
    ./configure --prefix="$prefix" --enable-shared --disable-static >/dev/null
    make -j "$jobs" install >/dev/null
)

meson_build cairo -Dquartz=enabled -Dpng=enabled -Dzlib=enabled \
    -Dfreetype=disabled -Dfontconfig=disabled -Dxlib=disabled -Dxcb=disabled \
    -Ddwrite=disabled -Dtee=disabled -Dglib=disabled -Dspectre=disabled -Dlzo=disabled \
    -Dsymbol-lookup=disabled -Dtests=disabled

# Meson names the libraries it makes for @rpath, which a program finds only where it says
# to look, and pycairo would say nowhere. Named by their full paths, they are found, and
# delocate can copy them into pycairo's wheel. A changed library is signed again.
for library in "$prefix"/lib/*.dylib; do
    [[ -L "$library" ]] && continue
    name="$(otool -D "$library" | tail -1)"
    if [[ "$name" == @rpath/* ]]; then
        install_name_tool -id "$prefix/lib/${name#@rpath/}" "$library"
    fi
    otool -L "$library" | awk 'NR > 1 && $1 ~ /^@rpath\// { print $1 }' | while read -r used; do
        install_name_tool -change "$used" "$prefix/lib/${used#@rpath/}" "$library"
    done
    codesign --force --sign - "$library"
done

# The licences of what was built, for Suit's licences folder.
mkdir -p "$prefix/licenses"
for name in pixman libpng cairo; do
    for file in "$work/$name"-*/{COPYING,COPYING-MPL-1.1,COPYING-LGPL-2.1,LICENSE}; do
        if [[ -f "$file" ]]; then
            install -m644 "$file" "$prefix/licenses/$name-$(basename "$file")"
        fi
    done
done

echo "$sources" >"$stamp"
echo "build-cairo: built into $prefix"
