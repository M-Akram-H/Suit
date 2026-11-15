# What Suit's RPM is built with: Fedora's own Rust and packaging tools, and what the two
# parts of Manim that are compiled when they are installed (pycairo and ManimPango) are
# compiled with: clang, which the Python they are compiled for was built with and so
# asks for, and Fedora's Cairo and Pango. Nothing of Suit is in this image; the source is handed to it when it runs
# (see build-rpm.sh).
ARG FEDORA=44
FROM fedora:${FEDORA}
RUN dnf install -y rust cargo gcc gcc-c++ rpm-build desktop-file-utils rpmlint \
        clang pkgconf-pkg-config cairo-devel pango-devel findutils \
    && dnf clean all
