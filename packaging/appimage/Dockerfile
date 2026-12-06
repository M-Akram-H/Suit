# What Suit's AppImage is built on: AlmaLinux 8. Its C library (glibc 2.28, from 2018) is
# older than that of every distribution the AppImage is for, and a program built against
# an older one runs on the newer ones, not the other way round. Nothing of Suit is in this
# image; the source is handed to it when it runs (see build-appimage.sh).
#
# Besides Rust: what pycairo and ManimPango, the two parts of Manim written in C, are
# compiled with (clang, which the Python they are compiled for was built with and so asks
# for, and Cairo, which goes into the AppImage with them), and what Pango and the
# libraries it lays text out with are compiled from in turn (build-text.sh; gperf and
# libthai-devel are in the PowerTools repository).
FROM almalinux:8
RUN dnf install -y --enablerepo=powertools gcc gcc-c++ clang make pkgconf-pkg-config \
        cairo-devel freetype-devel expat-devel libffi-devel pcre2-devel zlib-devel \
        libthai-devel gperf findutils file xz \
    && dnf clean all
ENV RUSTUP_HOME=/opt/rust PATH=/opt/cargo/bin:$PATH
RUN curl -sSf https://sh.rustup.rs | CARGO_HOME=/opt/cargo sh -s -- -y --no-modify-path \
        --profile minimal --default-toolchain 1.99.0 \
    && chmod -R a+rX /opt/rust /opt/cargo
# The licences of the libraries that go into the AppImage are copied from their packages;
# libxcb's has none, and it is taken from its source.
RUN dnf install -y dnf-plugins-core cpio bzip2 && dnf clean all \
    && cd /tmp && dnf download -q --source libxcb \
    && rpm2cpio libxcb-*.src.rpm | cpio -i --quiet "libxcb-*.tar.*" \
    && mkdir -p /usr/share/licenses/libxcb \
    && tar -xf libxcb-*.tar.* --wildcards "*/COPYING" -O > /usr/share/licenses/libxcb/COPYING \
    && rm -f /tmp/libxcb-*
