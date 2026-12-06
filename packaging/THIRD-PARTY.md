# What comes with Suit

Suit itself is proprietary: its licence is in `LICENSE`. It is built with programs and
libraries by others, and its installers bring the programs Suit draws with, so that
nothing has to be installed besides. These are not Suit's: each keeps its own licence,
which is installed with it, and nothing in Suit's licence limits what theirs allow.

| What | For | Licence | Where its licence is |
|---|---|---|---|
| Inter 4.1, by Rasmus Andersson | The window's typeface, built into Suit | SIL Open Font License 1.1 | `Inter-LICENSE.txt`, beside this file's licences (below) |
| Phosphor icons, through the egui-phosphor crate | The window's icons, built into Suit | MIT | `Phosphor-LICENSE.txt`, likewise |
| egui and the other Rust crates Suit is built with | Suit's programs | MIT, Apache-2.0 and other licences that allow it, as listed | `RUST-CRATES.txt`, likewise: every crate, its licence and its notices |
| Python 3.12, built by python-build-standalone | Running Manim | Python Software Foundation License, and those of the libraries built into it | `python/LICENSE.txt` (Windows), `python/lib/python3.12/LICENSE.txt` (Linux and Macs) |
| Manim Community 0.21.0 | Drawing and animating | MIT | `…/site-packages/manim-0.21.0.dist-info` |
| manim-slides 5.7.0 | Rendering slides for the website | MIT | `…/site-packages/manim_slides-5.7.0.dist-info` |
| NumPy, SciPy | Manim's arithmetic | BSD-3-Clause, and others for their parts | their `.dist-info` folders |
| PyAV, with FFmpeg | Writing videos | PyAV: BSD-3-Clause. The FFmpeg libraries it brings (in `av.libs`): LGPL-3.0-or-later, built with the H.264 and H.265 encoders x264 and x265, which are under the GPL-2.0-or-later, and with other libraries under their own licences (BSD, MIT, LGPL) | PyAV's in `…/site-packages/av-19.0.2.dist-info` |
| Pycairo, with Cairo; ManimPango, with Pango | Drawing shapes and text | LGPL-2.1 or MPL-1.1; MIT; Cairo and Pango under the LGPL | their `.dist-info` folders. In the AppImage, the libraries they use are in `usr/lib/suit/python/lib/native`: Pango 1.50, HarfBuzz, FriBidi, GLib (with PCRE2 built into it) and Fontconfig compiled from their makers' sources (LGPL, MIT and BSD; Fontconfig without one warning, see `packaging/appimage/build-text.sh`), and Cairo, FreeType, Pixman, libpng and the rest from AlmaLinux 8, whose source packages are their sources; the licence of each is in `usr/share/doc/suit/licenses`. On a Mac, ManimPango's wheel brings Pango and the libraries it uses inside itself, and Cairo 1.18 with Pixman and libpng, compiled from their makers' sources (`packaging/macos/build-cairo.sh`), is inside Pycairo's (`cairo/.dylibs`); their licences are in `Suit.app/Contents/Resources/licenses` |
| Pillow, skia-pathops, and the other packages Manim uses | | Their own, mostly MIT and BSD | their `.dist-info` folders |
| TinyTeX, a TeX Live (Windows, Macs and the AppImage) | Typesetting formulas | TeX Live is free software under several licences, each package under its own; TinyTeX's own files under the GPL-2 | `TinyTeX/LICENSE.TL`, `TinyTeX/LICENSE.CTAN` |

On Fedora, LaTeX is not brought by Suit's package but installed from Fedora's own
packages, which `dnf` does by itself.

Where the licences are: on Windows in Suit's folder (this file as `THIRD-PARTY.txt`, the
three above in `licenses`, the Python and TinyTeX in theirs); on a Mac in
`Suit.app/Contents/Resources` (right-click Suit.app → Show Package Contents), laid out as on
Windows; in the AppImage under `usr/share/doc/suit` and, for the Python and TinyTeX,
`usr/lib/suit`; in the Fedora package in `/usr/share/licenses/suit`.

`suit-cli python -m pip list` lists every Python package with its exact version.

## Source code

Some of these are under licences that ask for their source code to be given with them, or
offered: the GNU GPL (x264 and x265; the programs of TinyTeX) and the GNU LGPL (FFmpeg;
Cairo, Pango, GLib, FriBidi and the other libraries of the AppImage and of Suit for Macs;
Pycairo). For three
years from the day a version of Suit was last given out, the copyright holder of Suit
gives anyone who asks the complete source code of the versions of them that version of
Suit brought, for no more than the cost of making and sending it. Ask where you obtained
Suit.
