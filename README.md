# Super Mario MVP Demo

A runnable single-level pixel Super Mario MVP built with Rust + macroquad.

## Quick start

```
cargo run
```

Requires the macroquad `audio` feature (already enabled in `Cargo.toml`).
On first build, cargo will download and compile macroquad and its
transitive dependencies (2-10 minutes); incremental builds are seconds.

## Controls

| Key | Action |
|-----|--------|
| A / Left Arrow | Move left |
| D / Right Arrow | Move right |
| Space / W / Up Arrow | Jump (variable height) |
| R | Restart (after Game Over) |
| Escape | Quit |

## What you see

The current build ships with **procedural placeholder assets**: each
entity is rendered as a colored rectangle, and audio is a sine-wave tone
(BGM 220 Hz; SFX 880 Hz). Replace with real CC0 assets before shipping —
see `assets/README.md`.

Visual identity:
- Sky: blue
- Ground tile: brown
- Brick: lighter brown
- Question block: yellow
- Pipe: green
- Mario: red
- Goomba: dark brown
- Coin: gold

## Assets

See `assets/README.md`. All third-party assets are CC0.

## Verification

```
cargo build --release
cargo test
```

Both should complete without errors. `cargo test` runs 104 tests across
the library and two integration test files.

## Known limitations

MVP scope: one hand-authored starting area, Goombas only, no power-ups, no
multi-level, no save. See
`docs/superpowers/specs/2026-07-04-super-mario-mvp-demo-design.md` for the
full design.

Manual GUI smoke (the 10 scenarios in the original task list) was not
exercised in the headless build environment. **Please run `cargo run` and
walk through the smoke list before merging.**