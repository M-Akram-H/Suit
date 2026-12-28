# Suit for Fedora. The programs, and the Python Suit brings with Manim in it, are built
# before this is run (see build-rpm.sh); this file says what goes where, and what Suit
# needs to find on the system.
#
#   rpmbuild -bb suit.spec --define "srcroot /path/to/Suit" --define "suit_version 1.0.0"

%global debug_package %{nil}

# The Python under %{_libdir}/suit is Suit's own, for Suit alone. Nothing else is to be
# offered what is in it, and it needs nothing from the system but the libraries named
# below; what it carries it brings itself. It is put in as it was built: compiled already,
# and with nothing in it to be stripped or rewritten.
%global __provides_exclude_from ^%{_libdir}/suit/.*$
%global __requires_exclude_from ^%{_libdir}/suit/.*$
%global __os_install_post %{nil}
%global __arch_install_post %{nil}

Name:           suit
Version:        %{suit_version}
Release:        1%{?dist}
Summary:        A visual editor for Manim slides
# Suit itself is MIT (LICENSE). The Rust crates it is built with, and the Python
# and the packages it brings, are under their own licences, listed in RUST-CRATES.txt and
# THIRD-PARTY.md: these are the main ones.
License:        MIT AND Apache-2.0 AND PSF-2.0 AND BSD-3-Clause AND LGPL-2.1-or-later AND LGPL-3.0-or-later AND GPL-2.0-or-later

# What the window is drawn with. Any Fedora desktop has these already; they are loaded
# while Suit runs, so rpm cannot find them by itself. X11's are for an X11 session, and
# for programs under Wayland that are shown through Xwayland.
Requires:       libxkbcommon
Requires:       libwayland-client
Requires:       vulkan-loader
Requires:       libxkbcommon-x11
Requires:       libX11
Requires:       libX11-xcb
Requires:       libXcursor
Requires:       libXrandr
Requires:       libXi
Recommends:     mesa-vulkan-drivers

# What the two parts of Manim that are compiled for Fedora (pycairo and ManimPango) were
# compiled against.
Requires:       cairo
Requires:       pango
Requires:       glib2
Requires:       harfbuzz
Requires:       fontconfig
Requires:       freetype

# LaTeX, which Manim typesets formulas with: what its usual formulas use, and no more.
Requires:       texlive-latex
Requires:       texlive-standalone
Requires:       texlive-preview
Requires:       texlive-babel-english
Requires:       texlive-amsmath
Requires:       texlive-amsfonts
Requires:       texlive-dvisvgm
Requires:       texlive-collection-fontsrecommended

%description
Suit is a window in which animated mathematical slides are made by clicking
instead of writing Python: objects are put on a slide, what happens to them is
said step by step, and the result is presented. The drawing is done by Manim
itself, so what is seen is what Manim makes.

Manim comes with the package, in a Python of Suit's own under /usr/lib64/suit,
which nothing else uses. Nothing has to be set up afterwards.

%install
install -Dm755 %{srcroot}/target/fedora/release/suit      %{buildroot}%{_bindir}/suit
install -Dm755 %{srcroot}/target/fedora/release/suit-cli  %{buildroot}%{_bindir}/suit-cli
strip --strip-unneeded %{buildroot}%{_bindir}/suit %{buildroot}%{_bindir}/suit-cli
install -d %{buildroot}%{_libdir}/suit
cp -a %{srcroot}/target/fedora/python                     %{buildroot}%{_libdir}/suit/python
install -Dm644 %{srcroot}/packaging/linux/suit.desktop    %{buildroot}%{_datadir}/applications/suit.desktop
install -Dm644 %{srcroot}/packaging/linux/suit.xml        %{buildroot}%{_datadir}/mime/packages/suit.xml
install -Dm644 %{srcroot}/crates/ui/assets/icon.png       %{buildroot}%{_datadir}/icons/hicolor/256x256/apps/suit.png
install -Dm644 -t %{buildroot}%{_datadir}/suit/examples   %{srcroot}/examples/*.suit.json
install -Dm644 %{srcroot}/LICENSE                         %{buildroot}%{_licensedir}/suit/LICENSE
install -Dm644 %{srcroot}/packaging/THIRD-PARTY.md        %{buildroot}%{_licensedir}/suit/THIRD-PARTY.md
install -Dm644 %{srcroot}/crates/ui/assets/fonts/Inter-LICENSE.txt %{buildroot}%{_licensedir}/suit/Inter-LICENSE.txt
install -Dm644 %{srcroot}/packaging/licenses/Phosphor-LICENSE.txt  %{buildroot}%{_licensedir}/suit/Phosphor-LICENSE.txt
install -Dm644 %{srcroot}/packaging/licenses/RUST-CRATES.txt      %{buildroot}%{_licensedir}/suit/RUST-CRATES.txt
install -Dm644 %{srcroot}/README.md                       %{buildroot}%{_docdir}/suit/README.md

%check
desktop-file-validate %{buildroot}%{_datadir}/applications/suit.desktop
%{buildroot}%{_libdir}/suit/python/bin/python3 -c "import manim, manim_slides"

%files
%{_bindir}/suit
%{_bindir}/suit-cli
%{_libdir}/suit/
%{_datadir}/applications/suit.desktop
%{_datadir}/mime/packages/suit.xml
%{_datadir}/icons/hicolor/256x256/apps/suit.png
%{_datadir}/suit/
%license %{_licensedir}/suit/LICENSE
%license %{_licensedir}/suit/THIRD-PARTY.md
%license %{_licensedir}/suit/Inter-LICENSE.txt
%license %{_licensedir}/suit/Phosphor-LICENSE.txt
%license %{_licensedir}/suit/RUST-CRATES.txt
%doc %{_docdir}/suit/README.md

%changelog
* Mon Dec 28 2026 Mohamed Akram Hlali - 1.2.2-1
- Words on the slide can be read on any background, in the light theme and the
  dark one: the hint on an empty slide, and the slide's number while presenting.

* Sat Dec 26 2026 Mohamed Akram Hlali - 1.2.1-1
- In Properties, any part of an object can be chosen from a menu or typed, the
  members of a group can be changed, and what came on part by part can leave
  as a whole.

* Sat Dec 26 2026 Mohamed Akram Hlali - 1.2.0-1
- A clearer look, side panels that keep to sensible widths, less memory and less
  work while idle; on Omarchy, Suit follows the desktop's theme.

* Mon Dec 21 2026 Mohamed Akram Hlali - 1.1.1-1
- In Properties, a text of many lines no longer covers the settings below it,
  and the code of a listing is shown at a width it can be read at.

* Mon Dec 21 2026 Mohamed Akram Hlali - 1.1.0-1
- A website can be locked with a password; Suit updates itself; texts and
  formulas of several lines; lines can be grabbed on the canvas.

* Wed Dec 09 2026 Mohamed Akram Hlali - 1.0.1-1
- Suit is open source again, under the MIT licence.

* Sun Dec 06 2026 Mohamed Akram Hlali - 1.0.0-1
- Suit 1.0: recovery after a crash, the Craft look, matrices applied to anything,
  the library of pieces and templates.

* Sun Nov 15 2026 Mohamed Akram Hlali - 0.2.0-1
- Manim comes with the package, in a Python of Suit's own; suit-setup is gone.
- Websites are exported in half the time, with a graphics card where there is one.
- Deck settings in the window, steps copied and pasted, slides cleared and
  duplicated, decks opened lately.
- Ten more objects: vectors, angles, areas under graphs, axis labels, matrices,
  tables, bar charts, bulleted lists and titles.

* Mon Oct 12 2026 Mohamed Akram Hlali - 0.1.0-1
- First package.
