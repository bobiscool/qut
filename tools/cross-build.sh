#!/bin/bash
# Cross compile on a Mac with Rust targets and an existing xwin SDK.
set -eu
cd "$(dirname "$0")/.."
mkdir -p dist/0.2
export CARGO_TARGET_X86_64_UNKNOWN_LINUX_MUSL_LINKER=rust-lld
export CARGO_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_LINKER=rust-lld
for arch in x86_64 aarch64; do
    target=$arch-unknown-linux-musl
    cargo build --offline --locked --release --target "$target"
    cp "target/$target/release/qut" "dist/0.2/qut-linux-$arch"
done
root="${XWIN_ROOT:-$HOME/Library/Caches/cargo-xwin/xwin}"
export CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_LINKER=lld-link
export CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_RUSTFLAGS="-Ctarget-feature=+crt-static -Lnative=$root/crt/lib/x86_64 -Lnative=$root/sdk/lib/ucrt/x86_64 -Lnative=$root/sdk/lib/um/x86_64"
cargo build --offline --locked --release --target x86_64-pc-windows-msvc
cp target/x86_64-pc-windows-msvc/release/qut.exe dist/0.2/qut-win-x64.exe
wc -c dist/0.2/qut-*
