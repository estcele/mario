# Assets

All assets are CC0 / Public Domain.

This MVP ships with **procedurally generated placeholders**:

- `assets/sprites/*.png` — valid 1×1 PNGs (green). Each entity renders as a
  colored rectangle; the placeholder PNGs are tiny but valid so macroquad's
  PNG decoder accepts them.
- `assets/audio/*.wav` — short procedurally-generated WAV tones
  (220 Hz sine, 2 s for BGM, 880 Hz 0.1 s for SFX). Replaces the earlier
  empty 0-byte stubs that crashed `audrey::Reader::new(...).unwrap()`
  inside macroquad's audio mixer.

Replace with Kenney.nl "Pixel Platformer" / "Game Music" packs before
shipping. Real sprite atlas dimensions and audio sample rates will be
applied once the render and audio modules integrate.

Source targets:
- Sprites/Tiles: https://kenney.nl/assets/pixel-platformer (CC0)
- Audio: https://kenney.nl/assets/game-music (CC0)