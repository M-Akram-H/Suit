# What Suit's Arch package is built with. Nothing of Suit is in this image; the source is
# handed to it when it runs (see build-pkg.sh).
FROM archlinux:base-devel
RUN pacman -Syu --noconfirm --needed rust clang cairo pango pkgconf python \
    && pacman -Scc --noconfirm
