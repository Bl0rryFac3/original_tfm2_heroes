# Original TFM2 Heroes

Maiden Ghost (처녀귀신) is a melee magic assassin for Teamfight Manager 2. This Windows candidate targets game 0.8.0 and Stable ABI 13.

## Possession

Maiden follows the enemy host for up to three seconds. The host moves toward its closest eligible teammate. After the first half-second, Maiden can land one spectral strike if such a teammate comes within 28 units. It deals physical skill damage equal to half of the host’s current Attack, rounded down, with Maiden as the attacker.

## Install the candidate

Extract the Windows package into the game's `mods` directory, so that `mods/original_tfm2_heroes/mod.mod_info` sits beside the DLL. Enable Original TFM2 Heroes in Mods and restart the game. From a source checkout, copy the inner `original_tfm2_heroes` directory to the same location.

## Rebuild

Copy `mod-sdk-stable/mod-api-stable` from the 0.8.0 installation to the repository root. In `native`, run `cargo build --release --locked` on Windows with the MSVC Rust target. Copy the resulting DLL into the package folder. For the tested Linux cross-build, install Rust 1.90's x86_64-pc-windows-gnullvm target and llvm-mingw, then run:

```sh
export CARGO_TARGET_X86_64_PC_WINDOWS_GNULLVM_LINKER=x86_64-w64-mingw32-clang
RUSTFLAGS='-C target-feature=+crt-static -C link-arg=-static -C panic=abort' cargo build --release --locked --target x86_64-pc-windows-gnullvm
```

## Assets

The owner supplied the 19 source sheets in `art`. Run `python tools/assets.py` with Pillow to regenerate the body, effects, stack indicators and icons. Each cell is 72 × 72 pixels. The two similarly named possession hold and release pairs were assigned by their visible contents.

Run `python tools/audio.py` with FFmpeg and libflite to reproduce the eight original synthesized effects and four English vocal cues. The voice uses Flite's SLT synthesizer. The basic is an exertion. The three ability lines are “Behind you”, “So cold” and “Mine”. Repeating hold audio uses a short one-shot. No third-party sound recordings were imported.

See [the implementation plan](docs/implementation.md) and [verification notes](docs/verification.md).
