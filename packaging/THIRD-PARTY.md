# What comes with Suit

Suit's installers bring the programs Suit draws with, so that nothing has to be installed
besides. They are not Suit's: each keeps its own licence, which is installed with it.

| What | For | Licence | Where its licence is |
|---|---|---|---|
| Inter 4.1, by Rasmus Andersson | The window's typeface, built into Suit | SIL Open Font License 1.1 | `Inter-LICENSE.txt`, beside this file's licences (below) |
| Phosphor icons, through the egui-phosphor crate | The window's icons, built into Suit | MIT | `Phosphor-LICENSE.txt`, likewise |
| Python 3.12, built by python-build-standalone | Running Manim | Python Software Foundation License, and those of the libraries built into it | `python/LICENSE.txt` (Windows), `python/lib/python3.12/LICENSE.txt` (Linux) |
| Manim Community 0.21.0 | Drawing and animating | MIT | `…/site-packages/manim-0.21.0.dist-info` |
| manim-slides 5.7.0 | Rendering slides for the website | MIT | `…/site-packages/manim_slides-5.7.0.dist-info` |
| NumPy, SciPy | Manim's arithmetic | BSD-3-Clause, and others for their parts | their `.dist-info` folders |
| PyAV, with FFmpeg | Writing videos | BSD-3-Clause; FFmpeg's libraries are under the LGPL | `…/site-packages/av-19.0.2.dist-info` |
| Pycairo, with Cairo; ManimPango, with Pango | Drawing shapes and text | LGPL-2.1 or MPL-1.1; MIT; Cairo and Pango under the LGPL | their `.dist-info` folders. In the AppImage, the libraries they use are in `usr/lib/suit/python/lib/native`: Pango 1.50, HarfBuzz, FriBidi, GLib (with PCRE2 built into it) and Fontconfig compiled from their makers' sources (LGPL, MIT and BSD; Fontconfig without one warning, see `packaging/appimage/build-text.sh`), and Cairo, FreeType, Pixman, libpng and the rest from AlmaLinux 8, whose source packages are their sources; the licence of each is in `usr/share/doc/suit/licenses` |
| Pillow, skia-pathops, and the other packages Manim uses | | Their own, mostly MIT and BSD | their `.dist-info` folders |
| TinyTeX, a TeX Live (Windows and the AppImage) | Typesetting formulas | TeX Live is free software under several licences, each package under its own; TinyTeX's own files under the GPL-2 | `TinyTeX/LICENSE.TL`, `TinyTeX/LICENSE.CTAN` |

On Fedora, LaTeX is not brought by Suit's package but installed from Fedora's own
packages, which `dnf` does by itself.

Where the licences are: on Windows in Suit's folder (this file as `THIRD-PARTY.txt`, the
two above in `licenses`, the Python and TinyTeX in theirs); in the AppImage under
`usr/share/doc/suit` and, for the Python and TinyTeX, `usr/lib/suit`; in the Fedora
package in `/usr/share/licenses/suit`.

The exact versions of every Python package are those in `docker/constraints.txt` of Suit's
source. The Python and TinyTeX downloads are checked against fixed checksums when the
installers are made (`packaging/bundle.py`).
