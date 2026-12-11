# Build Original TFM2 Heroes for Windows x64

Use this archive with Teamfight Manager 2 v0.8.0. Copy or link the game's Stable ABI 13 SDK crate to the repository root as `mod-api-stable/`. Confirm that `mod-api-stable/Cargo.toml` exists beside the `native/` directory.

For a Linux cross-build with Rust, the Windows GNU LLVM Rust target, and an LLVM-MinGW toolchain on PATH:

```sh
export CARGO_TARGET_X86_64_PC_WINDOWS_GNULLVM_LINKER=x86_64-w64-mingw32-clang
export RUSTFLAGS="-C target-feature=+crt-static -C link-arg=-static -C panic=abort"
cargo build --release --locked --target x86_64-pc-windows-gnullvm --manifest-path native/Cargo.toml
cp native/target/x86_64-pc-windows-gnullvm/release/original_tfm2_heroes.dll original_tfm2_heroes/
python tools/verify.py
```

The shipped asset sheets and audio are already compiled. Install Pillow and use `python tools/mangtae_assets.py` to regenerate the Mangtae sprite bank, icons and effect bindings. Use `python tools/mangtae_audio.py` with FFmpeg and libflite to regenerate his audio. Source sprites and effect sheets are in `art/mangtae/`.

Create the install ZIP with `original_tfm2_heroes/` as its single top-level folder. The normal DLL is built with default features. The optional `mangtae-trace` feature writes combat diagnostics during a separate test run.

## Audio provenance

- All Mangtae artwork source sheets in `art/mangtae/` were supplied by the project owner.
- Wicker hit, rope, rattle, Burden, capture, and release cues were synthesized for this build by `tools/mangtae_audio.py` using original waveforms and seeded noise.
- The four English voice cues are original lines rendered locally by Flite's `awb` voice and processed with FFmpeg. The lines are “Hah,” “Come here,” “Hear them,” and “Into the sack.” CMU Flite and its bundled voices use the permissive CMU license. [Flite source and license](https://github.com/festvox/flite)
