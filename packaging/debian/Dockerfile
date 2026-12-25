# What Suit's Debian package is built with: Ubuntu 22.04, whose C library is older than
# that of Ubuntu 24.04 and Debian 12 and newer, so that one package does for all of them.
# Its own Rust is too old, so Rust comes from rustup. Nothing of Suit is in this image;
# the source is handed to it when it runs (see build-deb.sh).
FROM ubuntu:22.04
RUN apt-get update \
    && DEBIAN_FRONTEND=noninteractive apt-get install -y --no-install-recommends \
        build-essential clang pkg-config libcairo2-dev libpango1.0-dev ca-certificates curl \
    && rm -rf /var/lib/apt/lists/*
ENV RUSTUP_HOME=/opt/rust PATH=/opt/cargo/bin:$PATH
RUN curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs \
    | CARGO_HOME=/opt/cargo sh -s -- -y --no-modify-path --profile minimal \
        --default-toolchain 1.99.0 \
    && chmod -R a+rX /opt/rust /opt/cargo
