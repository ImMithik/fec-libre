#!/bin/sh
# Run inside the distribution builder with /work read-only and /output writable.
set -eu
cd /work/fec-rs
export CARGO_TARGET_DIR=/build
export CARGO_BUILD_JOBS=4
export CARGO_PROFILE_DEV_DEBUG=0
export CARGO_PROFILE_TEST_DEBUG=0
export CARGO_PROFILE_RELEASE_STRIP=symbols
mkdir -p /output/linux /output/windows /output/runtime-licenses/rust /output/runtime-licenses/mingw
rustc -Vv > /output/toolchain.txt
cargo test --locked --offline --features desktop > /output/linux-tests.log 2>&1
cargo build --locked --offline --release --features desktop
cp /build/release/fec-libre /build/release/fec-libre-gui /output/linux/
ldd /build/release/fec-libre-gui > /output/linux/dependencies.txt
readelf --version-info /build/release/fec-libre-gui > /output/linux/symbol-versions.txt
# Statically include compiler support libraries; Windows system DLLs stay dynamic.
RUSTFLAGS='-C target-feature=+crt-static -C link-arg=-static' cargo build --locked --offline --release --features desktop --target x86_64-pc-windows-gnu
cp /build/x86_64-pc-windows-gnu/release/fec-libre.exe /build/x86_64-pc-windows-gnu/release/fec-libre-gui.exe /output/windows/
x86_64-w64-mingw32-objdump -p /output/windows/fec-libre-gui.exe > /output/windows/pe-headers.txt
cp "$(rustc --print sysroot)/share/doc/rust/COPYRIGHT.html" /output/runtime-licenses/rust/
cp "$(rustc --print sysroot)/share/doc/rust/COPYRIGHT-library.html" /output/runtime-licenses/rust/
cp -r "$(rustc --print sysroot)/share/doc/rust/licenses" /output/runtime-licenses/rust/
for package in mingw-w64-common gcc-mingw-w64-base; do
    cp "/usr/share/doc/$package/copyright" "/output/runtime-licenses/mingw/$package.txt"
done
file /output/linux/fec-libre* /output/windows/*.exe > /output/binary-formats.txt
