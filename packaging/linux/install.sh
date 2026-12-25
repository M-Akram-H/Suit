#!/usr/bin/env bash
# Puts Suit where a distribution's package has it, under ROOT. The RPM, the Debian
# package and the Arch package all install with this, so that they hold the same.
#
#   packaging/linux/install.sh ROOT TARGET LIBDIR LICENCES
#
# TARGET is where build-programs.sh built, LIBDIR the distribution's library folder
# (/usr/lib or /usr/lib64), LICENCES its folder for Suit's licences.
set -euo pipefail
out="${1:?}" target="${2:?}" libdir="${3:?}" licences="${4:?}"
cd "$(dirname "$0")/../.."

install -Dm755 -t "$out/usr/bin" "$target/release/suit" "$target/release/suit-cli"
strip --strip-unneeded "$out/usr/bin/suit" "$out/usr/bin/suit-cli"
install -d "$out$libdir/suit"
cp -a "$target/python" "$out$libdir/suit/python"
install -Dm644 packaging/linux/suit.desktop "$out/usr/share/applications/suit.desktop"
install -Dm644 packaging/linux/suit.xml "$out/usr/share/mime/packages/suit.xml"
install -Dm644 crates/ui/assets/icon.png "$out/usr/share/icons/hicolor/256x256/apps/suit.png"
install -Dm644 -t "$out/usr/share/suit/examples" examples/*.suit.json
install -Dm644 -t "$out$licences" LICENSE packaging/THIRD-PARTY.md \
    crates/ui/assets/fonts/Inter-LICENSE.txt packaging/licenses/Phosphor-LICENSE.txt \
    packaging/licenses/RUST-CRATES.txt

# Suit on Omarchy, where the source has it: the shell plugins, and the command that sets
# them up.
if [ -d omarchy ]; then
    for plugin in omarchy/plugins/*; do
        install -Dm644 -t "$out/usr/share/suit/omarchy/plugins/$(basename "$plugin")" \
            "$plugin"/*.json "$plugin"/*.qml
    done
    install -Dm644 omarchy/suit.lua "$out/usr/share/suit/omarchy/suit.lua"
    install -Dm755 omarchy/suit-omarchy "$out/usr/bin/suit-omarchy"
fi
