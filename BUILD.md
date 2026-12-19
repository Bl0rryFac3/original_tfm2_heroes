# Building Original TFM2 Heroes v1.8.0

Players can install the [Windows x64 ZIP](https://github.com/Bl0rryFac3/original_tfm2_heroes/releases/download/v1.8.0/original_tfm2_heroes_v1.8.0.zip) directly. These steps are for contributors.

Start from a clean checkout. Supply the stable ABI 13 SDK for Teamfight Manager 2 0.8.0 at `mod-api-stable/Cargo.toml`. The game SDK is excluded from this repository. Use Rust 1.90.0 with the Windows GNU LLVM target, llvm-mingw on your PATH, and Python 3 with Pillow. The game reads the finished assets from `original_tfm2_heroes/`. The scripts in `tools/` for editing art and text are optional and can overwrite assets.

```sh
rustup target add x86_64-pc-windows-gnullvm
cargo test --locked --manifest-path native/Cargo.toml
python tools/verify.py
bash tools/build.sh
```

The build replaces the DLL in the working tree and writes a new archive under `builds/`. Keep diagnostics disabled for player builds. Verify the mod on a clean installation before sharing a new build. Link timestamps and archive metadata can differ across builds. The official Windows download has SHA-256 `f5fca46daaf135250d6e8d7f0a3726f4fe6176a883a7dfe7aae0d7f41a549904`.

The [showcase editing guide](docs/showcase/v1.8.0/source/README.md) covers stills, captions and motion exports.
