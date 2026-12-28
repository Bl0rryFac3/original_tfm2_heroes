# Building Original TFM2 Heroes

For play, use the [Windows x64 download](https://github.com/Bl0rryFac3/original_tfm2_heroes/releases/download/v1.13.0/original_tfm2_heroes_v1.13.0.zip). The repository includes the finished mod assets and the native Rust project.

## Windows x64 build from Linux

Supply the Teamfight Manager 2 v0.8.0 stable ABI 13 SDK at `mod-api-stable/Cargo.toml`. The game and SDK are distributed separately. Use Rust 1.90.0, LLVM-MinGW UCRT with `x86_64-w64-mingw32-clang` on PATH, Python 3 and Pillow.

From a clean checkout, run the following commands.

```sh
rustup target add x86_64-pc-windows-gnullvm
cargo test --locked --manifest-path native/Cargo.toml
python tools/verify.py
export SOURCE_DATE_EPOCH=1798444800
bash tools/build.sh
```

The last step replaces the DLL in the working tree, checks the runtime assets and writes the player ZIP under `builds/`. Leave optional trace and trial features disabled for a normal build. Rust embeds source paths in the DLL, and the ZIP stores modification times. Both can change the file hashes across checkouts.

To compare an official player ZIP with GitHub's source ZIP for the same tag, use `python tools/verify_pair.py INSTALL.zip SOURCE.zip --version 1.13.0` before building. To preview the champions, see the [showcase index](docs/showcase/v1.13.0/README.md).
