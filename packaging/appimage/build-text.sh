#!/usr/bin/env bash
# Compiles what Pango lays text out with (FriBidi, GLib, HarfBuzz, Fontconfig) and Pango
# into PREFIX, from the sources `bundle.py text-sources` fetched, in that order. AlmaLinux
# 8's own are too old: its Pango (1.42) cannot place letters as exactly as Manim asks
# (1.44 can), and its Fontconfig cannot read the font settings today's distributions
# have. Built here, they still need no newer C library than AlmaLinux 8's.
#
#   build-text.sh PREFIX PYTHON SOURCE...
#
# Runs in the AppImage's build image (Dockerfile), from build-appimage.sh. PYTHON runs
# Meson, which builds them. What it builds is kept, and built again only when the sources
# or this script are others. Each one's licence goes into PREFIX/share/licenses.
set -euo pipefail

prefix="$(realpath -m "$1")"
python="$2"
shift 2
sources="$(basename -a "$@"; sha256sum <"$0")"
if [ "$(cat "$prefix/.sources" 2>/dev/null)" = "$sources" ]; then
    echo "text: built already"
    exit 0
fi
work="$prefix.work"
rm -rf "$prefix" "$work"
mkdir -p "$prefix" "$work"
for source in "$@"; do
    tar -xf "$source" -C "$work"
done
# Pango starts Fontconfig in a thread of its own and meanwhile names the fields it adds to
# what it asks Fontconfig for. Fontconfig then warns that it is used "without calling
# FcInit()", and starts itself there and then: all works, and the warning is left out.
fcobjs="$(echo "$work"/fontconfig-*/src/fcobjs.c)"
grep -q 'using without calling FcInit' "$fcobjs"
sed -i '/using without calling FcInit/d' "$fcobjs"

"$python" -m venv "$work/tools"
"$work/tools/bin/pip" install --quiet --disable-pip-version-check \
    meson==1.12.1 ninja==1.13.2 packaging==25.0
export PATH="$work/tools/bin:$PATH"
export PKG_CONFIG_PATH="$prefix/lib/pkgconfig"
export LD_LIBRARY_PATH="$prefix/lib"

# Builds the source NAME-* with Meson's OPTIONS, and installs it into PREFIX. It is
# installed by way of a stage, as Fontconfig would also put its settings into /etc.
# Meson downloads nothing, unless WRAP says it may (what a source's own wraps name, each
# checked against the checksum written in it).
build() {
    local name="$1"
    shift
    local source
    source="$(echo "$work/$name"-*/)"
    echo "text: $(basename "$source")"
    if ! {
        meson setup "$work/build-$name" "$source" --prefix="$prefix" --libdir=lib \
            --buildtype=release --wrap-mode="${WRAP:-nodownload}" "$@" &&
            ninja -C "$work/build-$name" &&
            DESTDIR="$work/stage-$name" meson install -C "$work/build-$name" --no-rebuild
    } >"$work/$name.log" 2>&1; then
        tail -40 "$work/$name.log"
        exit 1
    fi
    cp -a "$work/stage-$name$prefix/." "$prefix/"
    mkdir -p "$prefix/share/licenses/$name"
    for licence in "$source"/COPYING* "$source"/LICENSE* "$source"/LICENSES; do
        if [ -e "$licence" ]; then cp -r "$licence" "$prefix/share/licenses/$name/"; fi
    done
    # And of what it builds into itself.
    for part in "$source"/subprojects/*/; do
        for licence in "$part"COPYING* "$part"LICEN[CS]E*; do
            if [ -f "$licence" ]; then
                mkdir -p "$prefix/share/licenses/$(basename "$part")"
                cp "$licence" "$prefix/share/licenses/$(basename "$part")/"
            fi
        done
    done
}

build fribidi -Ddocs=false -Dbin=false -Dtests=false
# GLib needs a newer PCRE2 than AlmaLinux 8's (10.32), though it says otherwise: it builds
# the one its wrap names into itself.
WRAP=default build glib --force-fallback-for=libpcre2-8 -Dtests=false -Dinstalled_tests=false -Dintrospection=disabled \
    -Dlibmount=disabled -Dselinux=disabled -Dxattr=false -Dman-pages=disabled \
    -Ddocumentation=false -Dnls=disabled -Dsysprof=disabled -Dlibelf=disabled \
    -Ddtrace=disabled -Dsystemtap=disabled -Dglib_debug=disabled
# Pango uses HarfBuzz's FreeType part, and nothing else of what it can have.
build harfbuzz -Dfreetype=enabled -Dglib=disabled -Dgobject=disabled -Dcairo=disabled \
    -Dchafa=disabled -Dpng=disabled -Dzlib=disabled -Dicu=disabled -Dgraphite=disabled \
    -Dgraphite2=disabled -Dfontations=disabled -Dharfrust=disabled -Dkbts=disabled \
    -Dwasm=disabled -Draster=disabled -Dvector=disabled -Dgpu=disabled \
    -Dgpu_demo=disabled -Dsubset=disabled -Dtests=disabled -Dintrospection=disabled \
    -Ddocs=disabled -Dutilities=disabled -Dbenchmark=disabled
# Fontconfig reads the settings and the fonts of the system it runs on, where every
# distribution has them, and shares the system's cache of what fonts there are.
build fontconfig -Ddoc=disabled -Dnls=disabled -Dtests=disabled -Dtools=disabled \
    -Dcache-build=disabled -Diconv=disabled -Dxml-backend=expat -Dfontations=disabled \
    -Dbaseconfig-dir=/etc/fonts -Dconfig-dir=/etc/fonts/conf.d \
    -Dcache-dir=/var/cache/fontconfig -Dtemplate-dir=/usr/share/fontconfig/conf.avail \
    -Dxml-dir=/usr/share/xml/fontconfig \
    -Ddefault-fonts-dirs=/usr/share/fonts,/usr/local/share/fonts
# Its own settings, for a system that has none (a container, say): the same, without
# what a distribution adds.
mkdir -p "$prefix/etc/fonts"
cp "$work/stage-fontconfig/etc/fonts/fonts.conf" "$prefix/etc/fonts/fonts.conf"
build pango -Dintrospection=disabled -Dgtk_doc=false -Dinstall-tests=false \
    -Dxft=disabled -Dfontconfig=enabled -Dfreetype=enabled -Dcairo=enabled \
    -Dlibthai=enabled -Dsysprof=disabled

rm -rf "$work"
echo "$sources" >"$prefix/.sources"
echo "text: built into $prefix"
