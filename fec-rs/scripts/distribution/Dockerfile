FROM rust:1.101.0-bookworm
RUN apt-get update && apt-get install -y --no-install-recommends \
    gcc-mingw-w64-x86-64 g++-mingw-w64-x86-64 pkg-config \
    libxkbcommon-dev libwayland-dev libgl1-mesa-dev libx11-dev \
    xvfb xauth libgl1-mesa-dri dbus-x11 libxml2-utils file binutils \
    && rm -rf /var/lib/apt/lists/*
RUN rustup target add x86_64-pc-windows-gnu
ENV CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER=x86_64-w64-mingw32-gcc
WORKDIR /work
