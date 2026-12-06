#!/usr/bin/env bash
# Checks Suit's disk image on a Mac, used as someone who downloaded it would use it: that
# it asks for the licence agreement to be accepted before it opens, that Suit.app in it is
# signed whole, that Suit uses the Python and LaTeX it brings and Manim draws a text and a
# formula with them, that a deck becomes a PDF and a website, that the window opens
# (OUT/window.png is what it showed), and that a deck opened from the Finder opens in it
# (OUT/finder.png).
#
#   packaging/macos/test-macos.sh                       the newest disk image
#   packaging/macos/test-macos.sh out/dist/Suit-….dmg [OUT]
#
# OUT is out/macos-test unless named. Nothing is installed: Suit.app is copied into an
# Applications folder in OUT. The window must be able to open, so this runs in a Mac's
# own session (as GitHub's Mac runners have), not over SSH.
set -euo pipefail

root="$(cd "$(dirname "$0")/../.." && pwd)"
# shellcheck disable=SC2012 # the names are Suit-<version>-arm64.dmg
dmg="${1:-$(ls -t "$root"/out/dist/Suit-*-arm64.dmg | head -1)}"
dmg="$(cd "$(dirname "$dmg")" && pwd)/$(basename "$dmg")"
test="${2:-$root/out/macos-test}"
mkdir -p "$test"
test="$(cd "$test" && pwd)"
rm -rf "${test:?}"/*
echo "== macOS $(sw_vers -productVersion) ($(uname -m)), $(basename "$dmg")"

fail() {
    echo "test-macos: $*" >&2
    exit 1
}

# Runs a command for at most SECONDS, then stops it and fails. It looks once a second
# rather than leaving a `sleep` behind, which would keep a pipe after it open until done.
within() {
    local seconds="$1"
    shift
    "$@" &
    local running=$!
    while kill -0 "$running" 2>/dev/null; do
        if ((seconds-- <= 0)); then
            echo "test-macos: stopped after too long: $*" >&2
            kill "$running" 2>/dev/null || true
            break
        fi
        sleep 1
    done
    wait "$running"
}

# The licence agreement: declined, the disk image stays shut; agreed to, it opens.
hdiutil imageinfo "$dmg" | grep -q 'Software License Agreement: true' ||
    fail "the disk image has no licence agreement"
mount="$test/mount"
mkdir -p "$mount"
# hdiutil shows the agreement and asks; `yes` answers until hdiutil is done, and is then
# stopped, which is no failure.
if echo n | PAGER="cat" hdiutil attach -nobrowse -noautoopen -mountpoint "$mount" "$dmg" \
    >"$test/declined.log" 2>&1 || [[ -d "$mount/Suit.app" ]]; then
    hdiutil detach -quiet "$mount" || true
    fail "the disk image opened although its licence agreement was declined"
fi
grep -q "Suit licence agreement" "$test/declined.log" ||
    fail "the disk image was not declined at its licence agreement: $(tail -3 "$test/declined.log")"
{ yes || true; } | PAGER="cat" hdiutil attach -nobrowse -noautoopen -mountpoint "$mount" "$dmg" \
    >"$test/agreed.log" 2>&1 || {
    cat "$test/agreed.log"
    fail "the disk image did not open"
}
grep -q "Suit licence agreement" "$test/agreed.log" ||
    fail "the licence agreement shown is not Suit's"
ls -la "$mount"
[[ -L "$mount/Applications" && -d "$mount/Suit.app" ]] ||
    fail "the disk image does not hold Suit.app and Applications"

# Installed as the Finder does it, into an Applications folder of the test's own.
apps="$test/Applications"
mkdir -p "$apps"
ditto "$mount/Suit.app" "$apps/Suit.app"
hdiutil detach -quiet "$mount"
app="$apps/Suit.app"
codesign --verify --deep --strict "$app" || fail "Suit.app is not signed whole"
codesign -dv "$app" 2>&1 | grep -E '^(Identifier|Signature|TeamIdentifier|Runtime)' || true
spctl --assess --type execute "$app" 2>&1 ||
    echo "(Gatekeeper would ask before the first start: Suit.app is not notarized)"
du -sh "$app"

cli="$app/Contents/MacOS/suit-cli"
work="$test/work"
mkdir -p "$work"
cd "$work"
within 600 "$cli" doctor | tee "$test/doctor.log"
grep -q '(the one that came with Suit)' "$test/doctor.log" ||
    fail "Suit does not use the Python and LaTeX it brings"
grep -q 'TinyTeX/bin/universal-darwin' "$test/doctor.log" ||
    fail "Suit does not use the TinyTeX it brings"
cp "$root/examples/sample.suit.json" "$root/examples/tangent.suit.json" .
within 900 "$cli" pdf sample.suit.json
ls -l sample.pdf
cp sample.pdf "$test/"
within 1200 "$cli" website sample.suit.json --height 270 --no-pdf | tail -1
ls -l sample-website/index.html

# The window, started from the Terminal with a deck.
within 600 "$app/Contents/MacOS/suit" sample.suit.json --screenshot "$test/window.png"
[[ -s "$test/window.png" ]] || fail "the window did not open"

# A deck opened from the Finder: `open` hands it over as the Finder does, in an Apple
# event, not as an argument. Suit opens it in place of its sample, and shows it.
within 600 open -W -n -a "$app" tangent.suit.json --args --screenshot "$test/finder.png" ||
    {
        pgrep -x suit | xargs kill 2>/dev/null || true
        fail "Suit did not open the deck from the Finder and show it"
    }
[[ -s "$test/finder.png" ]] || fail "Suit opened from the Finder showed nothing"

ls -d "$HOME/Library/Caches/Suit" || fail "Manim did not run in Suit's cache folder"
echo "Suit works on macOS $(sw_vers -productVersion): $test/window.png, $test/finder.png"
