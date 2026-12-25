# What Suit's RPM for Red Hat Enterprise Linux is built with, in AlmaLinux, which is the
# same system: its Rust and packaging tools, and what the two parts of Manim that are
# compiled when they are installed (pycairo and ManimPango) are compiled with. Nothing of
# Suit is in this image; the source is handed to it when it runs (see build-rpm.sh).
ARG EL=9
FROM almalinux:${EL}
RUN dnf install -y rust cargo gcc gcc-c++ rpm-build desktop-file-utils \
        clang pkgconf-pkg-config cairo-devel pango-devel findutils tar gzip \
    && dnf clean all
