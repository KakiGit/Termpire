# Termpire README GIF

Builds the deterministic 1000 × 420 Delve battle + loot-reveal GIF (`assets/termpire-delve.gif`) from the real app, capturing at 25 fps and encoding at 12 fps.

Shared cell rasterization, chapter pills, fonts, and GIF encoding live in **[termrec](https://github.com/KakiGit/termrec)**. This folder keeps only the Termpire storyboard.

## Requirements

- Recent stable Rust toolchain
- Python 3.10+, `ffmpeg` on `PATH`, and the `termrec` toolkit:

```sh
python3 -m pip install -r tools/record-gif/requirements.txt
# or, for local development beside the repos:
python3 -m pip install -e ../termrec
```

## Build

```sh
cargo run --release --features demo-recorder --bin record-demo -- target/battle-frames
python3 tools/record-gif/build_battle_gif.py
```

Useful options:

```sh
python3 tools/record-gif/build_battle_gif.py --preview
python3 tools/record-gif/build_battle_gif.py --out /tmp/delve.gif --max-colors 128 --fps 12 --dither none
```

## How it works

1. **`src/recorder.rs`** (compiled only with `--features demo-recorder`) drives the real app at 25 fps: a geared hero kites a late-game Delve swarm, wins, and lingers on the animated loot-reveal ceremony. It writes `frames.bin` (13 bytes per cell, 100 × 21 cells), `scene.bin` (native-resolution live battle pixels so camera motion stays as smooth as Kitty/Ghostty presentation), and `manifest.json`, which declares `scene.bin` as a termrec `image_layers` entry.
2. **`build_battle_gif.py`** loads the capture through `termrec` (which validates and composites the native scene layer automatically), adds the Termpire/Delve/Loot-reveal chapter ribbons and a victory flash, resamples the 25 fps capture to 12 fps with 128 colors, then encodes through `termrec.encode_gif` (`palettegen` + `paletteuse`, `dither=none`, `diff_mode=rectangle`) for crisp, compact pixel art.
