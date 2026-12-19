#!/usr/bin/env bash
# Linux / llvm-mingw. Requires rustup target x86_64-pc-windows-gnullvm.
set -eu
cd "$(dirname "$0")/.."
export CARGO_TARGET_X86_64_PC_WINDOWS_GNULLVM_LINKER=${CARGO_TARGET_X86_64_PC_WINDOWS_GNULLVM_LINKER:-x86_64-w64-mingw32-clang}
export RUSTFLAGS="-C target-feature=+crt-static -C link-arg=-static -C panic=abort"
cargo build --manifest-path native/Cargo.toml --locked --release --target x86_64-pc-windows-gnullvm "$@"
cp "${CARGO_TARGET_DIR:-native/target}/x86_64-pc-windows-gnullvm/release/original_tfm2_heroes.dll" original_tfm2_heroes/
python tools/verify.py
python tools/package.py
