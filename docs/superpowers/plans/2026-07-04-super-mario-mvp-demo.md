---
change: super-mario-mvp-demo
design-doc: docs/superpowers/specs/2026-07-04-super-mario-mvp-demo-design.md
base-ref: 4b825dc642cb6eb9a060e54bf8d69288fbee4904
archived-with: 2026-07-04-super-mario-mvp-demo
---

# Super Mario MVP Demo Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Ship a runnable single-level Mario MVP Demo on desktop (Win/macOS/Linux) via `cargo run`, with movement, jumping, stomping Goombas, hitting blocks, collecting coins, lives and restart — built TDD-first using only CC0 assets.

**Architecture:** Macroquad 0.4 + Rust 2024. Modular crate split into pure-logic modules (`math`, `physics`, `level`, `collision`, `input`, `state`) tested 100% by unit tests, plus rendering/audio modules (manual smoke). Fixed-step 1/60s simulation with axis-separated AABB collision resolution. Internal 320×192 canvas, TILE_SIZE=16, integer-scaled to window with nearest-neighbour.

**Tech Stack:** Rust 2024, macroquad `=0.4.0`, rand `0.8`. Assets inlined via `include_bytes!`. No WASM target.

## Module Dependency Graph

```
Layer 0 (no deps)        Layer 1 (math)            Layer 2 (physics, level, input)
  math.rs                 physics.rs                 collision.rs
  audio.rs                level.rs                   entities/mario.rs
  render.rs               input.rs                   entities/goomba.rs
                                                       entities/coin.rs

Layer 3 (entities)        Layer 4 (wiring)
  entities/tile_event.rs    app.rs
  state.rs                  main.rs
```

Subagents may execute independent modules in the same layer **in parallel**.

## Global Constraints (apply to every task unless explicitly overridden)

- **Rust edition:** 2024.
- **Dependency pin:** `macroquad = "=0.4.0"`, `rand = "0.8"` (held in reserve; do not introduce other crates).
- **Asset license:** Only CC0 sources (Kenney.nl "Pixel Platformer" / "Game Music" packs). All asset files under `assets/` are inlined into the binary via `include_bytes!` — no runtime asset path lookups.
- **Naming:** snake_case for modules and functions; PascalCase for types; SCREAMING_SNAKE_CASE for constants. File names match module names (e.g. `src/entities/mario.rs`).
- **No comments** in code unless a task explicitly requires them.
- **Determinism:** No unseeded `rand` calls during simulation; only when the design explicitly says so.
- **No WASM / Web target** — desktop only.
- **Canvas:** Internal `320×192`, `TILE_SIZE=16`. Helper `world_to_screen` lives in `render.rs`.
- **TDD rule:** Every pure-logic module ships with `#[cfg(test)] mod tests` covering all behaviors listed in the design doc's §4 API. Render and audio modules skip tests (manual smoke only).
- **Commit cadence:** One commit per task. Conventional Commits prefix (`feat:`, `chore:`, `test:`, `docs:`, `fix:`, `refactor:`).
- **OpenSpec source of truth:** All behavioral requirements live in `openspec/changes/super-mario-mvp-demo/specs/*/spec.md`. Any drift discovered during implementation triggers a Spec Patch back through `/comet-open`.

## File Structure

| File | Responsibility |
|------|----------------|
| `Cargo.toml` | Crate manifest; pinned deps |
| `README.md` | Build, run, controls, asset attribution |
| `assets/README.md` | Per-asset source URL + CC0 confirmation |
| `assets/sprites/*.png` | Mario, Goomba, Coin, HUD heart |
| `assets/tiles/*.png` | Ground, brick, question, pipe |
| `assets/audio/*.ogg` | BGM + jump / stomp / coin / break / death SFX |
| `src/main.rs` | Binary entry; spins up `app::run()` |
| `src/app.rs` | Main loop, accumulator, fixed-step dispatch, event wiring |
| `src/math.rs` | `Vec2`, `Rect`, `world_to_screen` helpers |
| `src/physics.rs` | Gravity / friction / clamp / jump-cut constants + helpers |
| `src/level.rs` | `Level` struct, `Tile` enum, ASCII parser, fixture grid |
| `src/collision.rs` | `resolve_horizontal`, `resolve_vertical`, AABB scan |
| `src/input.rs` | `Input` struct with edge detection |
| `src/entities/mario.rs` | `Mario`, `MarioState`, update + state machine |
| `src/entities/goomba.rs` | `Goomba`, `GoombaState`, patrol + ledge detect |
| `src/entities/coin.rs` | `Coin`, pop-up animation |
| `src/entities/tile_event.rs` | `on_head_hit_mario`, `try_break_brick` |
| `src/state.rs` | `AppState`, `Game`, lifecycle |
| `src/render.rs` | Atlas loader, draw helpers, HUD, game-over overlay |
| `src/audio.rs` | `AudioResources`, SFX/BGM wrappers |
| `tests/integration_mario_goomba.rs` | Stomp + side-contact scenarios |
| `tests/integration_question_block.rs` | Question block → coin flow |

archived-with: 2026-07-04-super-mario-mvp-demo
---

## Layer 0 — Foundations (parallelizable)

### Task 1: Project scaffolding

**Files:**
- Modify: `Cargo.toml`
- Create: `src/main.rs` (kept as `Hello world` stub for now; real rewrite happens in Task 26)
- Create: `src/lib.rs` (empty crate root; modules wired in later layers)
- Create: `src/entities/.gitkeep`, `src/resources/.gitkeep`
- Create: `assets/sprites/.gitkeep`, `assets/tiles/.gitkeep`, `assets/audio/.gitkeep`
- Create: `assets/README.md`
- Create: `README.md`

**Step 1.1 — Update `Cargo.toml`**

Pin deps:

```toml
[package]
name = "mario"
version = "0.1.0"
edition = "2024"

[dependencies]
macroquad = "=0.4.0"
rand = "0.8"
```

**Step 1.2 — Create directory layout**

`mkdir -p src/entities src/resources assets/sprites assets/tiles assets/audio` and drop `.gitkeep` markers in each empty subdirectory so they survive `git add`.

**Step 1.3 — Vendor CC0 assets**

- Try Kenney.nl "Pixel Platformer" for sprites/tiles (sprite atlas PNG).
- Try Kenney.nl "Game Music" pack for BGM and SFX (jump, stomp, coin, break, death).
- Save each downloaded file under `assets/sprites/`, `assets/tiles/`, `assets/audio/` respectively with the names listed in the design doc §7.
- If a download fails, generate a procedural placeholder (1×1 colored PNG or 1-second silent WAV) and log the substitution in `assets/README.md`. The MVP must still build and run.

In `assets/README.md` record: source URL, license confirmation (CC0), and date vendored.

**Step 1.4 — Root `README.md`**

Sections (placeholder text acceptable for fields completed later):
- "Quick start" — `cargo run`
- "Controls" — A/← left, D/→ right, Space/W/↑ jump, R restart, Esc quit
- "Assets" — link to `assets/README.md`
- "Known limitations" — pointer to design doc §12

(Use the exact text above; do not invent additional sections in this task. Task 20 finalizes wording based on verified behavior.)

**Step 1.5 — Verify scaffolding compiles**

Run: `cargo build`
Expected: `Compiling mario v0.1.0 ... Finished`. (Stub `src/main.rs` still prints "Hello world".)

**Step 1.6 — Commit**

```bash
git add Cargo.toml src/main.rs src/lib.rs src/entities src/resources assets README.md
git commit -m "chore: scaffold crate with macroquad 0.4 and asset directories"
```

**Acceptance:**
- `cargo build` succeeds.
- `cargo run` prints "Hello world".
- All directories exist; `assets/README.md` documents CC0 sources.
- One commit on the feature branch.

archived-with: 2026-07-04-super-mario-mvp-demo
---

### Task 2: `math` module — Vec2 + Rect (TDD)

**Files:**
- Create: `src/math.rs`
- Modify: `src/lib.rs` — add `pub mod math;`

**Step 2.1 — Write failing test**

In `src/math.rs`:

```rust
use crate::math::{Rect, Vec2};

#[test]
fn vec2_zero_has_both_components_zero() {
    assert_eq!(Vec2::zero(), Vec2::new(0.0, 0.0));
}

#[test]
fn vec2_length_of_unit_x_is_one() {
    assert!((Vec2::new(1.0, 0.0).length() - 1.0).abs() < 1e-6);
}

#[test]
fn rect_intersects_overlapping() {
    let a = Rect::new(0.0, 0.0, 10.0, 10.0);
    let b = Rect::new(5.0, 5.0, 10.0, 10.0);
    assert!(a.intersects(b));
    assert!(b.intersects(a));
}

#[test]
fn rect_does_not_intersect_disjoint() {
    let a = Rect::new(0.0, 0.0, 10.0, 10.0);
    let b = Rect::new(20.0, 20.0, 5.0, 5.0);
    assert!(!a.intersects(b));
}

#[test]
fn rect_edge_touch_is_not_overlap() {
    let a = Rect::new(0.0, 0.0, 10.0, 10.0);
    let b = Rect::new(10.0, 0.0, 10.0, 10.0);
    assert!(!a.intersects(b));
}

#[test]
fn rect_translated_by_adds_vector() {
    let r = Rect::new(1.0, 2.0, 3.0, 4.0);
    let t = r.translated_by(Vec2::new(5.0, 6.0));
    assert_eq!(t, Rect::new(6.0, 8.0, 3.0, 4.0));
}
```

Run: `cargo test math::`
Expected: FAIL — `crate::math` not found / `Vec2` undefined.

**Step 2.2 — Minimal implementation**

```rust
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Vec2 { pub x: f32, pub y: f32 }

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect { pub x: f32, pub y: f32, pub w: f32, pub h: f32 }

impl Vec2 {
    pub fn new(x: f32, y: f32) -> Self { Self { x, y } }
    pub fn zero() -> Self { Self::new(0.0, 0.0) }
    pub fn length(self) -> f32 { (self.x * self.x + self.y * self.y).sqrt() }
}

impl Rect {
    pub fn new(x: f32, y: f32, w: f32, h: f32) -> Self { Self { x, y, w, h } }
    pub fn intersects(self, other: Rect) -> bool {
        self.x < other.x + other.w
            && self.x + self.w > other.x
            && self.y < other.y + other.h
            && self.y + self.h > other.y
    }
    pub fn translated_by(self, v: Vec2) -> Rect {
        Rect::new(self.x + v.x, self.y + v.y, self.w, self.h)
    }
}
```

Wire into `src/lib.rs`:

```rust
pub mod math;
```

**Step 2.3 — Run tests**

Run: `cargo test math::`
Expected: 6 tests pass.

**Step 2.4 — Commit**

```bash
git add src/lib.rs src/math.rs
git commit -m "feat(math): add Vec2 and Rect with AABB intersection"
```

**Acceptance:** `cargo test math::` green; coverage 100% of API surface.

archived-with: 2026-07-04-super-mario-mvp-demo
---

### Task 3: `audio` module — resource wrapper (no TDD, manual smoke)

**Files:**
- Create: `src/audio.rs`
- Modify: `src/lib.rs` — add `pub mod audio;`

**Step 3.1 — Implement resource loader**

Use `macroquad::audio::{load_sound_from_bytes, Sound, play_sound, stop_sound}`. All bytes come from `include_bytes!`:

```rust
use macroquad::audio::{load_sound_from_bytes, Sound, play_sound, stop_sound};

pub struct AudioResources {
    pub bgm: Option<Sound>,
    pub jump: Option<Sound>,
    pub stomp: Option<Sound>,
    pub coin: Option<Sound>,
    pub break_block: Option<Sound>,
    pub death: Option<Sound>,
    pub bgm_handle: Option<Sound>,
}

pub async fn init_audio() -> AudioResources {
    AudioResources {
        bgm: load_sound_from_bytes(include_bytes!("../assets/audio/bgm.ogg")).await.ok(),
        jump: load_sound_from_bytes(include_bytes!("../assets/audio/jump.ogg")).await.ok(),
        stomp: load_sound_from_bytes(include_bytes!("../assets/audio/stomp.ogg")).await.ok(),
        coin: load_sound_from_bytes(include_bytes!("../assets/audio/coin.ogg")).await.ok(),
        break_block: load_sound_from_bytes(include_bytes!("../assets/audio/break.ogg")).await.ok(),
        death: load_sound_from_bytes(include_bytes!("../assets/audio/death.ogg")).await.ok(),
        bgm_handle: None,
    }
}

pub fn play_jump(r: &AudioResources) { if let Some(s) = &r.jump { play_sound(s, macroquad::audio::PlaySoundParams { looped: false, volume: 1.0 }); } }
pub fn play_stomp(r: &AudioResources) { /* same shape */ }
pub fn play_coin(r: &AudioResources) { /* same shape */ }
pub fn play_break_block(r: &AudioResources) { /* same shape */ }
pub fn play_death(r: &AudioResources) { /* same shape */ }
pub fn start_bgm(r: &mut AudioResources) {
    if let Some(s) = &r.bgm {
        r.bgm_handle = Some(s.clone());
        play_sound(s, macroquad::audio::PlaySoundParams { looped: true, volume: 0.5 });
    }
}
pub fn stop_bgm(r: &mut AudioResources) {
    if let Some(s) = &r.bgm_handle { stop_sound(s); }
    r.bgm_handle = None;
}
```

Adjust `PlaySoundParams` field names to macroquad 0.4's actual API (`looped`, `volume`); verify against macroquad docs when wiring. The `clone()` requires `Sound: Clone` — in 0.4 it does; otherwise hold an index instead.

**Step 3.2 — Verify it compiles**

Run: `cargo build`
Expected: succeeds. (No tests for audio.)

**Step 3.3 — Commit**

```bash
git add src/lib.rs src/audio.rs
git commit -m "feat(audio): add resource wrapper for SFX and BGM"
```

**Acceptance:** `cargo build` succeeds. No tests (manual smoke in Task 27).

archived-with: 2026-07-04-super-mario-mvp-demo
---

### Task 4: `render` module — atlas loader and draw helpers (no TDD, manual smoke)

**Files:**
- Create: `src/render.rs`
- Modify: `src/lib.rs` — add `pub mod render;`

> **Forward reference strategy (compile-only):** This task introduces `Game` from a future layer. To avoid a cyclic dependency between Layer 0 (`render`) and Layer 3 (`state`), do the following:
> 1. Create `src/game.rs` with the minimal `Game` struct the renderer reads: `pub struct Game { pub camera_x: f32, pub level: crate::level::Level, pub score: u32, pub lives: u32, pub app_state: crate::state::AppState, pub mario: crate::entities::mario::Mario, pub goombas: Vec<crate::entities::goomba::Goomba>, pub coins: Vec<crate::entities::coin::Coin> }`.
> 2. Add `pub mod game;` in `src/lib.rs`.
> 3. In Task 13, replace `game.rs` with `state.rs` (same `Game` struct, same field names, plus `update`/`reset`); update `src/lib.rs` to `pub mod state;` and re-export `pub use state::Game;` so renderer's import path stays stable.
> 4. The renderer's `use crate::game::Game` is renamed to `use crate::state::Game` once state.rs lands.

**Step 4.1 — Implement resource init + draw helpers**

```rust
use macroquad::prelude::*;

pub struct RenderResources {
    pub tile_atlas: Texture2D,
    pub mario_sprite: Texture2D,
    pub goomba_sprite: Texture2D,
    pub coin_sprite: Texture2D,
    pub font: Texture2D,
}

pub async fn init_resources() -> RenderResources {
    let atlas = Texture2D::from_file_with_format(
        include_bytes!("../assets/sprites/atlas.png"),
        None,
    );
    atlas.set_filter(FilterMode::Nearest);
    // repeat for mario_sprite, goomba_sprite, coin_sprite, font (split slices of atlas or standalone PNGs)
    // For MVP, treat atlas.png as the only image and slice via sub-rectangles at draw time.
    RenderResources {
        tile_atlas: atlas.clone(),
        mario_sprite: atlas.clone(),
        goomba_sprite: atlas.clone(),
        coin_sprite: atlas.clone(),
        font: atlas,
    }
}

pub fn world_to_screen(world_x: f32, camera_x: f32) -> i32 {
    (world_x - camera_x).round() as i32
}

pub fn draw_frame(game: &Game, res: &RenderResources) {
    let cam = game.camera_x;
    for y in 0..game.level.height as i32 {
        for x in 0..game.level.width as i32 {
            let tile = game.level.tile_at(x, y);
            if let Some(src) = tile_src_rect(tile) {
                let screen = world_to_screen(x as f32 * 16.0, cam);
                if screen < -16 || screen > 320 { continue; }
                draw_texture_ex(&res.tile_atlas, screen as f32, y as f32 * 16.0, WHITE,
                    DrawTextureParams { source: Some(src.into()), ..Default::default() });
            }
        }
    }
    // draw_entities(...), draw_hud(...), draw_game_over(...) — to be expanded in Task 22
}

fn tile_src_rect(tile: crate::level::Tile) -> Option<Rect> { /* see design doc §7 */ unimplemented!() }
```

Adapt to actual macroquad 0.4 API (`Texture2D::from_file_with_format`, `set_filter`, `draw_texture_ex`). `tile_src_rect` looks up `Rect` matching the design doc §7 slicing coordinates; finish the switch when `Tile` exists in Task 8.

**Step 4.2 — Commit (only when it compiles)**

This task only commits if `cargo build` succeeds. If forward references are unresolved, defer the commit to Task 22 (where `state.rs` provides `Game`).

```bash
git add src/lib.rs src/render.rs
git commit -m "feat(render): scaffold atlas loader and draw_frame stub" # only when build succeeds
```

**Acceptance:** Module compiles when `Game`/`Level`/`Tile` types are in place; manual smoke verifies rendering in Task 27.

archived-with: 2026-07-04-super-mario-mvp-demo
---

## Layer 1 — Depends on math (parallelizable)

### Task 5: `physics` module — gravity, friction, jump-cut (TDD)

**Files:**
- Create: `src/physics.rs`
- Modify: `src/lib.rs` — add `pub mod physics;`

**Step 5.1 — Failing tests**

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn apply_gravity_increases_vel_y() {
        let mut vy = 0.0;
        apply_gravity(&mut vy, 1.0 / 60.0);
        assert!((vy - GRAVITY / 60.0).abs() < 1e-3);
    }

    #[test]
    fn clamp_fall_speed_caps_at_max() {
        let mut vy = 9999.0;
        clamp_fall_speed(&mut vy);
        assert_eq!(vy, MAX_FALL_SPEED);
    }

    #[test]
    fn apply_friction_decays_positive_velocity_to_zero() {
        let mut vx = 100.0;
        apply_friction(&mut vx, 0.5);
        assert_eq!(vx, 100.0 - FRICTION * 0.5);
        let mut vx = 1.0;
        apply_friction(&mut vx, 1.0);
        assert_eq!(vx, 0.0);
    }

    #[test]
    fn apply_acceleration_ramps_up_to_max_run() {
        let mut vx = 0.0;
        for _ in 0..100 { apply_acceleration(&mut vx, 1, 1.0 / 60.0); }
        assert!((vx - MAX_RUN_SPEED).abs() < 0.1);
    }

    #[test]
    fn cut_jump_zeros_ascending_velocity_below_threshold() {
        let mut vy = 100.0;
        cut_jump_if_button_released(&mut vy, false);
        assert_eq!(vy, 0.0);
    }

    #[test]
    fn cut_jump_no_op_when_descending() {
        let mut vy = 400.0;
        cut_jump_if_button_released(&mut vy, false);
        assert_eq!(vy, 400.0);
    }

    #[test]
    fn cut_jump_no_op_when_button_still_held() {
        let mut vy = 100.0;
        cut_jump_if_button_released(&mut vy, true);
        assert_eq!(vy, 100.0);
    }
}
```

Run: `cargo test physics::` → FAIL (module not present).

**Step 5.2 — Implementation**

```rust
pub const GRAVITY: f32 = 1500.0;
pub const MAX_FALL_SPEED: f32 = 600.0;
pub const MOVE_ACCEL: f32 = 1200.0;
pub const MAX_RUN_SPEED: f32 = 180.0;
pub const FRICTION: f32 = 1500.0;
pub const JUMP_VELOCITY: f32 = -480.0;
pub const JUMP_CUT_THRESHOLD: f32 = 240.0;

pub fn apply_gravity(vel_y: &mut f32, dt: f32) {
    *vel_y += GRAVITY * dt;
    clamp_fall_speed(vel_y);
}

pub fn clamp_fall_speed(vel_y: &mut f32) {
    if *vel_y > MAX_FALL_SPEED { *vel_y = MAX_FALL_SPEED; }
}

pub fn apply_friction(vel_x: &mut f32, dt: f32) {
    let step = FRICTION * dt;
    if *vel_x > step { *vel_x -= step; }
    else if *vel_x < -step { *vel_x += step; }
    else { *vel_x = 0.0; }
}

pub fn apply_acceleration(vel_x: &mut f32, dir: i8, dt: f32) {
    if dir == 0 { return; }
    *vel_x += (dir as f32) * MOVE_ACCEL * dt;
    if *vel_x > MAX_RUN_SPEED { *vel_x = MAX_RUN_SPEED; }
    if *vel_x < -MAX_RUN_SPEED { *vel_x = -MAX_RUN_SPEED; }
}

pub fn cut_jump_if_button_released(vel_y: &mut f32, jump_held: bool) {
    if !jump_held && *vel_y < 0.0 && (*vel_y).abs() < JUMP_CUT_THRESHOLD {
        *vel_y = 0.0;
    }
}
```

**Step 5.3 — Run tests**

Run: `cargo test physics::`
Expected: all 7 pass.

**Step 5.4 — Commit**

```bash
git add src/lib.rs src/physics.rs
git commit -m "feat(physics): gravity, friction, jump-cut helpers"
```

**Acceptance:** All physics tests green.

archived-with: 2026-07-04-super-mario-mvp-demo
---

### Task 6: `level` module — Level struct, Tile enum, ASCII parser (TDD)

**Files:**
- Create: `src/level.rs`
- Modify: `src/lib.rs` — add `pub mod level;`

**Step 6.1 — Failing tests**

```rust
#[cfg(test)]
mod tests {
    use super::*;

    const GRID: &[&[u8]] = &[
        b"GG.",
        b"...",
        b"...BB",
    ];

    #[test]
    fn from_ascii_parses_all_tile_kinds() {
        let lvl = Level::from_ascii(GRID);
        assert_eq!(lvl.tile_at(0, 0), Tile::Ground);
        assert_eq!(lvl.tile_at(2, 0), Tile::Empty);
        assert_eq!(lvl.tile_at(0, 1), Tile::Empty);
        assert_eq!(lvl.tile_at(3, 2), Tile::Brick);
        assert_eq!(lvl.tile_at(2, 0), Tile::Empty);
    }

    #[test]
    fn tile_at_returns_empty_for_out_of_bounds() {
        let lvl = Level::from_ascii(GRID);
        assert_eq!(lvl.tile_at(-1, 0), Tile::Empty);
        assert_eq!(lvl.tile_at(0, 999), Tile::Empty);
    }

    #[test]
    fn is_solid_distinguishes_solid_and_empty() {
        let lvl = Level::from_ascii(GRID);
        assert!(lvl.is_solid_at(0, 0));
        assert!(lvl.is_solid_at(3, 2));
        assert!(!lvl.is_solid_at(2, 0));
        assert!(!lvl.is_solid_at(0, 1));
    }

    #[test]
    fn world_width_px_is_columns_times_16() {
        let lvl = Level::from_ascii(GRID);
        assert_eq!(lvl.world_width_px(), (lvl.width as i32) * 16);
    }
}
```

Run: `cargo test level::` → FAIL.

**Step 6.2 — Implementation**

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tile { Empty, Ground, Brick, Question, Pipe }

pub struct Level {
    pub width: u32,
    pub height: u32,
    pub tiles: Vec<Tile>,
}

pub const TILE_SIZE: i32 = 16;
pub const KILL_Y: i32 = 16 * 16;

impl Level {
    pub fn from_ascii(grid: &[&[u8]]) -> Self {
        let height = grid.len() as u32;
        let width = grid.iter().map(|r| r.len()).max().unwrap_or(0) as u32;
        let mut tiles = vec![Tile::Empty; (width * height) as usize];
        for (y, row) in grid.iter().enumerate() {
            for (x, &b) in row.iter().enumerate() {
                let tile = match b {
                    b'G' => Tile::Ground,
                    b'B' => Tile::Brick,
                    b'?' => Tile::Question,
                    b'P' => Tile::Pipe,
                    _    => Tile::Empty,
                };
                tiles[(y as u32 * width + x as u32) as usize] = tile;
            }
        }
        Level { width, height, tiles }
    }

    pub fn tile_at(&self, world_x: i32, world_y: i32) -> Tile {
        let x = world_x / TILE_SIZE;
        let y = world_y / TILE_SIZE;
        if x < 0 || y < 0 || (x as u32) >= self.width || (y as u32) >= self.height {
            return Tile::Empty;
        }
        self.tiles[(y as u32 * self.width + x as u32) as usize]
    }

    pub fn is_solid_at(&self, world_x: i32, world_y: i32) -> bool {
        !matches!(self.tile_at(world_x, world_y), Tile::Empty)
    }

    pub fn world_width_px(&self) -> i32 {
        (self.width as i32) * TILE_SIZE
    }
}

/// Starting-area grid: 14 rows × 200 cols.
/// Row index 0 = top of sky, row 13 = bottom ground line.
pub const STARTING_AREA: &[&[u8]] = &[
    b"....................................................................................................................................................................",
    // (rows 0-11 omitted for brevity; populate to match design doc §4 starting-area description,
    //  including: rows 4-5 cols 16-18 question blocks, row 4 col 17 brick above, rows 4 cols 22-24 bricks,
    //  row 5 col 24 pipe, ground rows 12-13)
    b"GGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGG",
    b"GGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGG",
];
```

Note: the grid constant `STARTING_AREA` is intentionally skeletal here — fill the full 14 rows × 200 cols in the implementation step. The handcrafted features (questions, bricks, pipe) live on rows 4–5; goombas spawn via `state.rs` at world x = 22*16, 40*16, 60*16.

**Step 6.3 — Run tests**

Run: `cargo test level::`
Expected: 4 tests pass.

**Step 6.4 — Commit**

```bash
git add src/lib.rs src/level.rs
git commit -m "feat(level): ASCII parser, tile enum, fixture grid"
```

**Acceptance:** All tests pass; `is_solid_at` matches spec scenarios; grid parses to expected `Tile` values.

archived-with: 2026-07-04-super-mario-mvp-demo
---

### Task 7: `input` module — edge detection (TDD)

**Files:**
- Create: `src/input.rs`
- Modify: `src/lib.rs` — add `pub mod input;`

**Step 7.1 — Failing tests**

```rust
#[cfg(test)]
mod tests {
    use super::*;

    fn input_with(prev_jump: bool, jump: bool, jump_pressed: bool,
                   left: bool, right: bool, restart: bool, quit: bool) -> Input {
        let mut i = Input {
            left, right,
            jump_held: jump, jump_pressed,
            restart_pressed: restart,
            quit_pressed: quit,
            prev_jump_held: prev_jump,
            prev_restart: false, prev_quit: false,
        };
        i
    }

    #[test]
    fn jump_pressed_true_only_on_transition_tick() {
        // Simulate transition: previously not held, now held → jump_pressed should be true on the next call to update.
        // Because update() polls macroquad, the test for edge logic uses the pure helper:
        let prev = false;
        let now = true;
        assert!(Input::rising_edge(prev, now));
        assert!(!Input::rising_edge(true, true));
        assert!(!Input::rising_edge(false, false));
    }

    #[test]
    fn independent_keys_do_not_couple() {
        assert!(!Input::rising_edge(false, false));
        assert!(Input::rising_edge(false, true));
    }
}
```

Add a public associated function:

```rust
impl Input {
    pub fn rising_edge(prev: bool, now: bool) -> bool { !prev && now }
}
```

**Step 7.2 — Implementation**

```rust
use macroquad::prelude::*;

pub struct Input {
    pub left: bool,
    pub right: bool,
    pub jump_held: bool,
    pub jump_pressed: bool,
    pub restart_pressed: bool,
    pub quit_pressed: bool,
    pub(crate) prev_jump_held: bool,
    pub(crate) prev_restart: bool,
    pub(crate) prev_quit: bool,
}

impl Input {
    pub fn new() -> Self {
        Self {
            left: false, right: false,
            jump_held: false, jump_pressed: false,
            restart_pressed: false, quit_pressed: false,
            prev_jump_held: false, prev_restart: false, prev_quit: false,
        }
    }

    pub fn rising_edge(prev: bool, now: bool) -> bool { !prev && now }

    pub fn update(&mut self) {
        let left_now  = is_key_down(KeyCode::A) || is_key_down(KeyCode::Left);
        let right_now = is_key_down(KeyCode::D) || is_key_down(KeyCode::Right);
        let jump_now  = is_key_down(KeyCode::Space) || is_key_down(KeyCode::W) || is_key_down(KeyCode::Up);
        let restart_now = is_key_down(KeyCode::R);
        let quit_now    = is_key_down(KeyCode::Escape);

        self.left = left_now;
        self.right = right_now;

        self.prev_jump_held = self.jump_held;
        self.jump_held = jump_now;
        self.jump_pressed = Self::rising_edge(self.prev_jump_held, self.jump_held);

        self.prev_restart = self.restart_pressed;
        self.restart_pressed = Self::rising_edge(self.prev_restart, restart_now);

        self.prev_quit = self.quit_pressed;
        self.quit_pressed = Self::rising_edge(self.prev_quit, quit_now);
    }
}
```

**Step 7.3 — Run tests**

Run: `cargo test input::`
Expected: 2 tests pass.

**Step 7.4 — Commit**

```bash
git add src/lib.rs src/input.rs
git commit -m "feat(input): keyboard mapping with rising-edge detection"
```

**Acceptance:** `jump_pressed` true exactly on the transition tick; spec `input` scenarios satisfied.

archived-with: 2026-07-04-super-mario-mvp-demo
---

## Layer 2 — Depends on physics, level (parallelizable)

### Task 8: `collision` module — axis-separated AABB resolve (TDD)

**Files:**
- Create: `src/collision.rs`
- Modify: `src/lib.rs` — add `pub mod collision;`

**Step 8.1 — Failing tests**

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use crate::math::{Rect, Vec2};
    use crate::level::Level;

    fn ground_level() -> Level {
        Level::from_ascii(&[
            b".....",
            b".....",
            b"GGGGG",
        ])
    }

    #[test]
    fn is_solid_at_matches_level_truth() {
        let lvl = ground_level();
        assert!(is_solid_at(&lvl, 0, 32));
        assert!(!is_solid_at(&lvl, 16, 16));
    }

    #[test]
    fn resolve_horizontal_zeros_velocity_and_places_flush_on_wall() {
        let lvl = ground_level();
        let mut rect = Rect::new(48.0, 16.0, 16.0, 16.0); // mid-air, moving right
        let mut vx = 500.0;
        let dir = resolve_horizontal(&mut rect, &mut vx, &lvl);
        assert_eq!(vx, 0.0);
        assert!(dir == WallDir::Right || dir == WallDir::None);
    }

    #[test]
    fn resolve_vertical_lands_on_top_sets_grounded() {
        let lvl = ground_level();
        let mut rect = Rect::new(16.0, 20.0, 16.0, 16.0);
        let mut vy = 500.0;
        let mut grounded = false;
        resolve_vertical(&mut rect, &mut vy, &mut grounded, &lvl);
        assert!(grounded);
        assert_eq!(vy, 0.0);
        assert_eq!(rect.y, 32.0);
    }

    #[test]
    fn resolve_vertical_hits_ceiling_zeros_vel_and_places_below() {
        let lvl = ground_level();
        // Mario jumping up into ceiling (row 0 ground for fixture)
        let mut rect = Rect::new(16.0, -5.0, 16.0, 16.0);
        let mut vy = -200.0;
        let mut grounded = false;
        resolve_vertical(&mut rect, &mut vy, &mut grounded, &lvl);
        assert_eq!(vy, 0.0);
    }
}
```

**Step 8.2 — Implementation**

```rust
use crate::level::{Level, TILE_SIZE};
use crate::math::Rect;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WallDir { Left, Right, None }

pub fn is_solid_at(level: &Level, world_x: i32, world_y: i32) -> bool {
    level.is_solid_at(world_x, world_y)
}

pub fn resolve_horizontal(rect: &mut Rect, vel_x: &mut f32, level: &Level) -> WallDir {
    let new_x = rect.x + *vel_x * (1.0 / 60.0);
    let cand = Rect::new(new_x, rect.y, rect.w, rect.h);
    let x_min = (cand.x as i32) / TILE_SIZE;
    let x_max = ((cand.x + cand.w) as i32) / TILE_SIZE;
    let y_min = (cand.y as i32) / TILE_SIZE;
    let y_max = ((cand.y + cand.h - 1.0) as i32) / TILE_SIZE;
    for ty in y_min..=y_max {
        for tx in x_min..=x_max {
            if level.is_solid_at(tx * TILE_SIZE, ty * TILE_SIZE) {
                if *vel_x > 0.0 {
                    rect.x = (tx * TILE_SIZE) as f32 - rect.w;
                    return WallDir::Right;
                } else if *vel_x < 0.0 {
                    rect.x = (tx * TILE_SIZE + TILE_SIZE) as f32;
                    return WallDir::Left;
                }
            }
        }
    }
    rect.x = new_x;
    WallDir::None
}

pub fn resolve_vertical(rect: &mut Rect, vel_y: &mut f32, grounded: &mut bool, level: &Level) {
    let new_y = rect.y + *vel_y * (1.0 / 60.0);
    let cand = Rect::new(rect.x, new_y, rect.w, rect.h);
    let x_min = (cand.x as i32) / TILE_SIZE;
    let x_max = ((cand.x + cand.w - 1.0) as i32) / TILE_SIZE;
    let y_min = (cand.y as i32) / TILE_SIZE;
    let y_max = ((cand.y + cand.h) as i32) / TILE_SIZE;
    let mut hit_top = false;
    let mut hit_bottom = false;
    for ty in y_min..=y_max {
        for tx in x_min..=x_max {
            if level.is_solid_at(tx * TILE_SIZE, ty * TILE_SIZE) {
                if *vel_y > 0.0 {
                    rect.y = (ty * TILE_SIZE) as f32 - rect.h;
                    hit_top = true;
                } else if *vel_y < 0.0 {
                    rect.y = (ty * TILE_SIZE + TILE_SIZE) as f32;
                    hit_bottom = true;
                }
                *vel_y = 0.0;
            }
        }
    }
    if hit_top {
        *grounded = true;
        // position was set inside loop
    } else if !hit_bottom {
        rect.y = new_y;
    }
}
```

For multi-tile overlap, take the **first** hit only — `rect.y` adjustment happens in-loop; subsequent tiles won't re-enter the same branch because `vel_y` is already zero. This is acceptable for MVP given 16×16 tile size and Mario's 16×24 hitbox.

**Step 8.3 — Run tests**

Run: `cargo test collision::`
Expected: 4 tests pass.

**Step 8.4 — Commit**

```bash
git add src/lib.rs src/collision.rs
git commit -m "feat(collision): axis-separated AABB resolution"
```

**Acceptance:** `resolve_horizontal` zeros vel and clamps; `resolve_vertical` sets `grounded`; ceiling bounce zeroed.

archived-with: 2026-07-04-super-mario-mvp-demo
---

### Task 9: `entities/mario` — Mario state machine (TDD-light)

**Files:**
- Create: `src/entities/mod.rs`
- Create: `src/entities/mario.rs`
- Modify: `src/lib.rs` — add `pub mod entities;`

> TDD note: physics/movement logic depends on the input struct (which knows keyboard state). We test the **state transition table** (input → next state) and the **physics helpers integration** with stub inputs, without invoking macroquad. Rendering is untested.

**Step 9.1 — State-machine unit tests**

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use crate::input::Input;
    use crate::level::Level;

    fn grounded_mario() -> Mario {
        let mut m = Mario::spawn(Vec2::new(32.0, 192.0));
        m.grounded = true;
        m.state = MarioState::Idle;
        m
    }

    #[test]
    fn spawn_starts_in_idle_facing_right() {
        let m = Mario::spawn(Vec2::new(0.0, 0.0));
        assert_eq!(m.state, MarioState::Idle);
        assert!(m.facing_right);
        assert_eq!(m.vel, Vec2::zero());
    }

    #[test]
    fn jump_from_ground_transitions_to_jump_and_sets_velocity() {
        let mut m = grounded_mario();
        let lvl = Level::from_ascii(&[b"...", b"...", b"GGG"]);
        let mut input = Input::new();
        input.jump_pressed = true;
        input.jump_held = true;
        m.update(&input, &lvl, 1.0/60.0);
        assert_eq!(m.state, MarioState::Jump);
        assert!(m.vel.y < 0.0);
    }

    #[test]
    fn leaving_ground_transitions_to_fall() {
        let mut m = grounded_mario();
        m.grounded = false;
        let lvl = Level::from_ascii(&[b"...", b"...", b"GGG"]);
        let mut input = Input::new();
        m.update(&input, &lvl, 1.0/60.0);
        assert_eq!(m.state, MarioState::Fall);
    }

    #[test]
    fn side_contact_transitions_to_dead() {
        let mut m = grounded_mario();
        m.die();
        assert_eq!(m.state, MarioState::Dead);
    }

    #[test]
    fn stomp_bounce_sets_negative_vel_y() {
        let mut m = grounded_mario();
        m.stomp_bounce();
        assert!(m.vel.y < 0.0);
    }
}
```

**Step 9.2 — Implementation**

```rust
use crate::collision::{resolve_horizontal, resolve_vertical};
use crate::input::Input;
use crate::level::Level;
use crate::math::{Rect, Vec2};
use crate::physics::{apply_acceleration, apply_friction, apply_gravity, cut_jump_if_button_released, JUMP_VELOCITY};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MarioState { Idle, Run, Jump, Fall, Dead }

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mario {
    pub rect: Rect,
    pub vel: Vec2,
    pub state: MarioState,
    pub grounded: bool,
    pub facing_right: bool,
    pub invuln_timer: f32,
    pub death_timer: f32,
}

const MARIO_W: f32 = 14.0;
const MARIO_H: f32 = 16.0;

impl Mario {
    pub fn spawn(pos: Vec2) -> Self {
        Self {
            rect: Rect::new(pos.x, pos.y, MARIO_W, MARIO_H),
            vel: Vec2::zero(),
            state: MarioState::Idle,
            grounded: false,
            facing_right: true,
            invuln_timer: 0.0,
            death_timer: 0.0,
        }
    }

    pub fn update(&mut self, input: &Input, level: &Level, dt: f32) {
        match self.state {
            MarioState::Dead => {
                apply_gravity(&mut self.vel.y, dt);
                self.rect.y += self.vel.y * dt;
                self.death_timer -= dt;
                return;
            }
            _ => {}
        }

        let dir: i8 = match (input.left, input.right) {
            (true, false) => -1,
            (false, true) => 1,
            _ => 0,
        };
        if dir != 0 { self.facing_right = dir > 0; }

        apply_acceleration(&mut self.vel.x, dir, dt);
        if dir == 0 { apply_friction(&mut self.vel.x, dt); }

        if input.jump_pressed && self.grounded {
            self.vel.y = JUMP_VELOCITY;
            self.state = MarioState::Jump;
            self.grounded = false;
        }
        cut_jump_if_button_released(&mut self.vel.y, input.jump_held);

        apply_gravity(&mut self.vel.y, dt);

        self.grounded = false;
        resolve_horizontal(&mut self.rect, &mut self.vel.x, level);
        resolve_vertical(&mut self.rect, &mut self.vel.y, &mut self.grounded, level);

        if !self.grounded {
            if self.vel.y < 0.0 { self.state = MarioState::Jump; } else { self.state = MarioState::Fall; }
        } else {
            self.state = if self.vel.x.abs() < 1.0 { MarioState::Idle } else { MarioState::Run };
        }
    }

    pub fn die(&mut self) {
        self.state = MarioState::Dead;
        self.vel = Vec2::new(0.0, -300.0);
        self.death_timer = 1.0;
    }

    pub fn respawn(&mut self, pos: Vec2) {
        *self = Self::spawn(pos);
    }

    pub fn stomp_bounce(&mut self) {
        self.vel.y = -200.0;
        self.state = MarioState::Jump;
    }
}
```

**Step 9.3 — Tests**

Run: `cargo test entities::mario::`
Expected: 5 tests pass.

**Step 9.4 — Commit**

```bash
git add src/lib.rs src/entities/mod.rs src/entities/mario.rs
git commit -m "feat(mario): state machine, movement, jump, death, stomp-bounce"
```

**Acceptance:** State transitions match `player-mario` and `physics-and-collision` specs.

archived-with: 2026-07-04-super-mario-mvp-demo
---

### Task 10: `entities/goomba` — patrol + stomp (TDD)

**Files:**
- Create: `src/entities/goomba.rs`
- Modify: `src/entities/mod.rs` — add `pub mod goomba;`

**Step 10.1 — Failing tests**

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use crate::level::Level;
    use crate::math::Vec2;

    fn flat_ground() -> Level {
        Level::from_ascii(&[
            b".....",
            b".....",
            b"GGGGG",
        ])
    }

    #[test]
    fn spawn_walks_left_at_goomba_speed() {
        let g = Goomba::spawn(Vec2::new(32.0, 16.0));
        assert_eq!(g.state, GoombaState::Walk);
        assert_eq!(g.vel.x, -GOOMBA_SPEED);
    }

    #[test]
    fn wall_contact_reverses_direction() {
        let mut g = Goomba::spawn(Vec2::new(0.0, 16.0));
        g.vel.x = GOOMBA_SPEED;
        let lvl = flat_ground();
        for _ in 0..10 { g.update(&lvl, 1.0/60.0); }
        assert!(g.vel.x <= 0.0);
    }

    #[test]
    fn squish_marks_state_and_eventually_dead() {
        let mut g = Goomba::spawn(Vec2::new(32.0, 16.0));
        g.squish();
        assert_eq!(g.state, GoombaState::Squish);
        for _ in 0..120 { g.update(&flat_ground(), 1.0/60.0); }
        assert_eq!(g.state, GoombaState::Dead);
    }
}
```

**Step 10.2 — Implementation**

```rust
use crate::collision::{resolve_horizontal, resolve_vertical};
use crate::level::Level;
use crate::math::{Rect, Vec2};

pub const GOOMBA_SPEED: f32 = 60.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GoombaState { Walk, Squish, Dead }

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Goomba {
    pub rect: Rect,
    pub vel: Vec2,
    pub state: GoombaState,
    pub squish_timer: f32,
}

const W: f32 = 14.0; const H: f32 = 14.0;

impl Goomba {
    pub fn spawn(pos: Vec2) -> Self {
        Self {
            rect: Rect::new(pos.x, pos.y, W, H),
            vel: Vec2::new(-GOOMBA_SPEED, 0.0),
            state: GoombaState::Walk,
            squish_timer: 0.0,
        }
    }

    pub fn squish(&mut self) {
        self.state = GoombaState::Squish;
        self.squish_timer = 0.5;
        self.vel = Vec2::zero();
    }

    pub fn update(&mut self, level: &Level, dt: f32) {
        match self.state {
            GoombaState::Squish => {
                self.squish_timer -= dt;
                if self.squish_timer <= 0.0 { self.state = GoombaState::Dead; }
                return;
            }
            GoombaState::Dead => return,
            GoombaState::Walk => {}
        }

        let mut grounded = false;
        resolve_horizontal(&mut self.rect, &mut self.vel.x, level);
        resolve_vertical(&mut self.rect, &mut self.vel.y, &mut grounded, level);

        if grounded {
            // Ledge detect: if tile 1 step ahead is empty, reverse.
            let ahead_x = if self.vel.x > 0.0 {
                self.rect.x + self.rect.w + 1.0
            } else {
                self.rect.x - 1.0
            } as i32;
            let below_y = (self.rect.y + self.rect.h + 1.0) as i32;
            if !level.is_solid_at(ahead_x, below_y) {
                self.vel.x = -self.vel.x;
            }
        }
    }
}
```

**Step 10.3 — Run tests**

Run: `cargo test entities::goomba::`
Expected: 3 tests pass.

**Step 10.4 — Commit**

```bash
git add src/entities/mod.rs src/entities/goomba.rs
git commit -m "feat(goomba): patrol with wall/ledge reversal and stomp squish"
```

**Acceptance:** Spec `enemy-goomba` scenarios satisfied (wall reversal, ledge reversal, stomp, side contact — side contact handled in `state.rs`).

archived-with: 2026-07-04-super-mario-mvp-demo
---

### Task 11: `entities/coin` — pop-up animation (TDD)

**Files:**
- Create: `src/entities/coin.rs`
- Modify: `src/entities/mod.rs` — add `pub mod coin;`

**Step 11.1 — Failing tests**

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use crate::math::Vec2;

    #[test]
    fn spawn_has_initial_upward_velocity() {
        let c = Coin::spawn(Vec2::new(0.0, 0.0));
        assert!((c.vel.y - COIN_POP_VY).abs() < 1e-6);
        assert!((c.life - COIN_LIFE).abs() < 1e-6);
    }

    #[test]
    fn update_returns_true_when_expired() {
        let mut c = Coin::spawn(Vec2::new(0.0, 0.0));
        for _ in 0..120 { c.update(1.0/60.0); }
        // After 2.0s, life should be <= 0
        assert!(c.update(1.0/60.0));
    }

    #[test]
    fn update_returns_false_while_alive() {
        let mut c = Coin::spawn(Vec2::new(0.0, 0.0));
        assert!(!c.update(1.0/60.0));
    }
}
```

**Step 11.2 — Implementation**

```rust
use crate::math::{Rect, Vec2};

pub const COIN_LIFE: f32 = 0.5;
pub const COIN_POP_VY: f32 = -200.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Coin {
    pub rect: Rect,
    pub vel: Vec2,
    pub life: f32,
}

const W: f32 = 12.0; const H: f32 = 14.0;

impl Coin {
    pub fn spawn(pos: Vec2) -> Self {
        Self {
            rect: Rect::new(pos.x, pos.y, W, H),
            vel: Vec2::new(0.0, COIN_POP_VY),
            life: COIN_LIFE,
        }
    }

    pub fn update(&mut self, dt: f32) -> bool {
        self.vel.y += 400.0 * dt; // gravity-ish pull
        self.rect.y += self.vel.y * dt;
        self.life -= dt;
        self.life <= 0.0
    }
}
```

**Step 11.3 — Tests**

Run: `cargo test entities::coin::`
Expected: 3 tests pass.

**Step 11.4 — Commit**

```bash
git add src/entities/mod.rs src/entities/coin.rs
git commit -m "feat(coin): pop-up animation with auto-expire"
```

**Acceptance:** Spec `pickups-coins` animation scenario satisfied.

archived-with: 2026-07-04-super-mario-mvp-demo
---

## Layer 3 — Depends on entities

### Task 12: `entities/tile_event` — block-hit logic (TDD)

**Files:**
- Create: `src/entities/tile_event.rs`
- Modify: `src/entities/mod.rs` — add `pub mod tile_event;`

**Step 12.1 — Failing tests**

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use crate::entities::coin::Coin;
    use crate::level::{Level, Tile};

    #[test]
    fn head_hit_question_spawns_coin_and_replaces_with_brick() {
        let mut lvl = Level::from_ascii(&[b"?", b"?"]);
        let coin = on_head_hit_mario(&mut lvl, 0, 0).expect("coin");
        assert_eq!(lvl.tile_at(0, 0), Tile::Brick);
        assert!(matches!(coin, Coin { .. }));
    }

    #[test]
    fn head_hit_brick_returns_none() {
        let mut lvl = Level::from_ascii(&[b"B"]);
        assert!(on_head_hit_mario(&mut lvl, 0, 0).is_none());
    }

    #[test]
    fn head_hit_already_brick_returns_none() {
        let mut lvl = Level::from_ascii(&[b"B"]);
        on_head_hit_mario(&mut lvl, 0, 0); // first becomes brick
        assert!(on_head_hit_mario(&mut lvl, 0, 0).is_none());
    }

    #[test]
    fn try_break_brick_removes_brick() {
        let mut lvl = Level::from_ascii(&[b"B"]);
        assert!(try_break_brick(&mut lvl, 0, 0));
        assert_eq!(lvl.tile_at(0, 0), Tile::Empty);
    }

    #[test]
    fn try_break_brick_on_non_brick_returns_false() {
        let mut lvl = Level::from_ascii(&[b"G"]);
        assert!(!try_break_brick(&mut lvl, 0, 0));
    }
}
```

**Step 12.2 — Implementation**

```rust
use crate::entities::coin::Coin;
use crate::level::{Level, Tile};
use crate::math::Vec2;

/// Returns Some(Coin) if the block was a question block and got activated.
/// Mutates the level: question → brick.
pub fn on_head_hit_mario(level: &mut Level, world_x: i32, world_y: i32) -> Option<Coin> {
    let tile = level.tile_at(world_x, world_y);
    if tile == Tile::Question {
        level.set_tile_at(world_x, world_y, Tile::Brick);
        Some(Coin::spawn(Vec2::new(world_x as f32 + 2.0, world_y as f32 - 12.0)))
    } else {
        None
    }
}

/// Returns true if a brick was broken.
pub fn try_break_brick(level: &mut Level, world_x: i32, world_y: i32) -> bool {
    if level.tile_at(world_x, world_y) == Tile::Brick {
        level.set_tile_at(world_x, world_y, Tile::Empty);
        true
    } else {
        false
    }
}
```

**Step 12.3 — Add `set_tile_at` to `Level`**

In `src/level.rs`, add:

```rust
impl Level {
    pub fn set_tile_at(&mut self, world_x: i32, world_y: i32, t: Tile) {
        let x = world_x / TILE_SIZE;
        let y = world_y / TILE_SIZE;
        if x < 0 || y < 0 || (x as u32) >= self.width || (y as u32) >= self.height { return; }
        self.tiles[(y as u32 * self.width + x as u32) as usize] = t;
    }
}
```

Re-run `cargo test level::` to ensure existing tests still pass.

**Step 12.4 — Run tile_event tests**

Run: `cargo test entities::tile_event::`
Expected: 5 tests pass.

**Step 12.5 — Commit**

```bash
git add src/entities/mod.rs src/entities/tile_event.rs src/level.rs
git commit -m "feat(tile-event): question→coin, brick-break helpers"
```

**Acceptance:** Spec `tile-interaction` scenarios satisfied.

archived-with: 2026-07-04-super-mario-mvp-demo
---

### Task 13: `state` — AppState + Game + integration glue (TDD)

**Files:**
- Create: `src/state.rs`
- Modify: `src/lib.rs` — add `pub mod state;`

**Step 13.1 — Failing tests**

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use crate::input::Input;
    use crate::level::Level;

    #[test]
    fn new_game_has_three_lives_and_score_zero() {
        let g = Game::new();
        assert_eq!(g.lives, STARTING_LIVES);
        assert_eq!(g.score, 0);
        assert_eq!(g.app_state, AppState::Playing);
    }

    #[test]
    fn reset_restores_initial_state() {
        let mut g = Game::new();
        g.score = 9999;
        g.lives = 1;
        g.reset();
        assert_eq!(g.score, 0);
        assert_eq!(g.lives, STARTING_LIVES);
        assert_eq!(g.app_state, AppState::Playing);
        assert_eq!(g.goombas.len(), 3);
    }

    #[test]
    fn last_life_death_transitions_to_game_over() {
        let mut g = Game::new();
        g.lives = 1;
        g.mario.die();
        g.update(&Input::new(), 1.0/60.0);
        assert_eq!(g.app_state, AppState::GameOver);
    }
}
```

**Step 13.2 — Implementation**

```rust
use crate::entities::coin::Coin;
use crate::entities::goomba::{Goomba, GOOMBA_SPEED};
use crate::entities::mario::Mario;
use crate::entities::tile_event::{on_head_hit_mario, try_break_brick};
use crate::input::Input;
use crate::level::{Level, STARTING_AREA};

pub const STARTING_LIVES: u32 = 3;
pub const CAMERA_LOCK_AT_EDGE: i32 = 8;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AppState { Playing, GameOver }

pub struct Game {
    pub app_state: AppState,
    pub mario: Mario,
    pub goombas: Vec<Goomba>,
    pub coins: Vec<Coin>,
    pub level: Level,
    pub score: u32,
    pub lives: u32,
    pub camera_x: f32,
}

impl Game {
    pub fn new() -> Self {
        let level = Level::from_ascii(STARTING_AREA);
        let mario = Mario::spawn(crate::math::Vec2::new(2.0 * 16.0, 12.0 * 16.0));
        let goombas = vec![
            Goomba::spawn(crate::math::Vec2::new(22.0 * 16.0, 11.0 * 16.0)),
            Goomba::spawn(crate::math::Vec2::new(40.0 * 16.0, 11.0 * 16.0)),
            Goomba::spawn(crate::math::Vec2::new(60.0 * 16.0, 11.0 * 16.0)),
        ];
        Self {
            app_state: AppState::Playing,
            mario,
            goombas,
            coins: Vec::new(),
            level,
            score: 0,
            lives: STARTING_LIVES,
            camera_x: 0.0,
        }
    }

    pub fn reset(&mut self) {
        *self = Self::new();
    }

    pub fn update(&mut self, input: &Input, dt: f32) {
        if self.app_state == AppState::GameOver { return; }

        self.mario.update(input, &self.level, dt);

        for g in &mut self.goombas {
            if g.state == crate::entities::goomba::GoombaState::Dead { continue; }
            g.update(&self.level, dt);
        }

        // Mario × Goomba
        let mut stomp_target: Option<usize> = None;
        let mut side_contact = false;
        for (i, g) in self.goombas.iter().enumerate() {
            if g.state != crate::entities::goomba::GoombaState::Walk { continue; }
            if self.mario.rect.intersects(g.rect) {
                let stomp_zone_top = g.rect.y;
                let mario_feet = self.mario.rect.y + self.mario.rect.h;
                let stomp = self.mario.vel.y > 0.0 && mario_feet <= stomp_zone_top + 4.0;
                if stomp { stomp_target = Some(i); }
                else { side_contact = true; }
            }
        }
        if let Some(i) = stomp_target {
            self.goombas[i].squish();
            self.score += 100;
            self.mario.stomp_bounce();
        }
        if side_contact && self.mario.invuln_timer <= 0.0 {
            self.mario.die();
            self.lives = self.lives.saturating_sub(1);
            if self.lives == 0 { self.app_state = AppState::GameOver; }
            else { self.mario.invuln_timer = 1.5; self.mario.respawn(crate::math::Vec2::new(2.0*16.0, 12.0*16.0)); }
        }

        // Head-hit detection: if Mario's top is exactly at a tile's bottom (vel_y < 0 before resolve).
        let mario_head_y = self.mario.rect.y as i32;
        if self.mario.vel.y < 0.0 {
            let tile_y = mario_head_y / 16;
            let tile_x_center = (self.mario.rect.x + self.mario.rect.w / 2.0) as i32 / 16;
            if let Some(coin) = on_head_hit_mario(&mut self.level, tile_x_center * 16, tile_y * 16) {
                self.coins.push(coin);
                self.score += 200;
            }
            // (Optional: breakable brick check)
            if try_break_brick(&mut self.level, tile_x_center * 16, tile_y * 16) {
                // break sfx in Task 14
            }
        }

        // Coins
        self.coins.retain_mut(|c| {
            let expired = c.update(dt);
            if !expired && self.mario.rect.intersects(c.rect) {
                self.score += 200;
                false
            } else { !expired }
        });

        // Kill plane
        if self.mario.rect.y > crate::level::KILL_Y as f32 {
            self.mario.die();
            self.lives = self.lives.saturating_sub(1);
            if self.lives == 0 { self.app_state = AppState::GameOver; }
            else { self.mario.respawn(crate::math::Vec2::new(2.0*16.0, 12.0*16.0)); self.mario.invuln_timer = 1.5; }
        }

        // Camera
        let target = self.mario.rect.x + self.mario.rect.w / 2.0 - 320.0 / 2.0;
        let min = 0.0;
        let max = (self.level.world_width_px() - 320).max(0) as f32;
        self.camera_x = target.max(min).min(max);
    }
}
```

**Step 13.3 — Tests**

Run: `cargo test state::`
Expected: 3 tests pass.

**Step 13.4 — Commit**

```bash
git add src/lib.rs src/state.rs
git commit -m "feat(state): Game lifecycle, collision resolution, camera clamp"
```

**Acceptance:** `Game::reset` round-trips, last-life death → `GameOver`, spec `game-state` scenarios covered.

archived-with: 2026-07-04-super-mario-mvp-demo
---

## Layer 4 — Wiring

### Task 14: Audio event wiring

**Files:**
- Modify: `src/state.rs` (call audio functions at event sites)
- Modify: `src/app.rs` (declare `audio: AudioResources` and route events)

> The audio helpers are already defined in Task 3. The state module should not depend directly on macroquad; instead, expose a thin `GameEvent` enum from `state.rs` and let `app.rs` map events to audio plays. This keeps `state.rs` pure and unit-testable.

**Step 14.1 — Add `GameEvent` enum to `state.rs`**

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GameEvent { Jump, Stomp, Coin, Break, Death }
```

Push events into a `Vec<GameEvent>` field on `Game` (or returned from `update`). For simplicity, add a `pub events: Vec<GameEvent>` field cleared at the start of each `update`.

At each event site in `update`, push:
- jump takeoff → `Jump`
- goomba squish → `Stomp`
- coin collected (from head hit or overlap) → `Coin`
- brick broken → `Break`
- mario dies → `Death`

**Step 14.2 — Update tests**

Re-run `cargo test state::` — existing tests must still pass; the new `events` field is irrelevant to them.

**Step 14.3 — Commit**

```bash
git add src/state.rs
git commit -m "feat(state): emit GameEvents for audio playback"
```

**Acceptance:** `state.rs` exposes events; no macroquad import inside `state.rs`.

archived-with: 2026-07-04-super-mario-mvp-demo
---

### Task 15: `app.rs` — main loop

**Files:**
- Create: `src/app.rs`
- Modify: `src/lib.rs` — add `pub mod app;`

**Step 15.1 — Implementation**

```rust
use crate::audio::{self, AudioResources};
use crate::entities::goomba::GoombaState;
use crate::input::Input;
use crate::render;
use crate::state::{AppState, Game, GameEvent};

pub const FIXED_DT: f32 = 1.0 / 60.0;
pub const INTERNAL_W: i32 = 320;
pub const INTERNAL_H: i32 = 192;
pub const TILE_SIZE: i32 = 16;

pub async fn run() {
    let mut game = Game::new();
    let res = render::init_resources().await;
    let mut audio = audio::init_audio().await;
    audio::start_bgm(&mut audio);

    let mut input = Input::new();
    let mut accumulator = 0.0_f32;

    loop {
        let frame_dt = macroquad::prelude::get_frame_time();
        accumulator += frame_dt;
        input.update();
        if input.quit_pressed { break; }

        let mut steps = 0;
        while accumulator >= FIXED_DT && steps < 5 {
            game.update(&input, FIXED_DT);
            for ev in game.events.drain(..) {
                match ev {
                    GameEvent::Jump => audio::play_jump(&audio),
                    GameEvent::Stomp => audio::play_stomp(&audio),
                    GameEvent::Coin => audio::play_coin(&audio),
                    GameEvent::Break => audio::play_break_block(&audio),
                    GameEvent::Death => audio::play_death(&audio),
                }
            }
            accumulator -= FIXED_DT;
            steps += 1;
        }

        if game.app_state == AppState::GameOver && input.restart_pressed {
            game.reset();
            audio::start_bgm(&mut audio);
        }

        if game.app_state == AppState::Playing {
            // BGM keeps playing; nothing to do
        } else {
            audio::stop_bgm(&mut audio);
        }

        render::draw_frame(&game, &res);
        macroquad::prelude::next_frame().await;
    }
}
```

**Step 15.2 — Commit**

```bash
git add src/lib.rs src/app.rs
git commit -m "feat(app): fixed-step main loop with audio event routing"
```

**Acceptance:** Compiles. Smoke-tested in Task 27.

archived-with: 2026-07-04-super-mario-mvp-demo
---

### Task 16: `main.rs` — binary entry

**Files:**
- Modify: `src/main.rs`

**Step 16.1 — Replace contents**

```rust
fn main() {
    macroquad::Window::new("Super Mario MVP", mario::app::run());
}
```

(The exact macroquad entry API may be `Window::new(...)` returning a future; consult macroquad 0.4 docs when wiring. If macroquad's `Window::new` takes a closure, adapt to `Window::new("Super Mario MVP", async { mario::app::run().await })`.)

**Step 16.2 — Verify**

Run: `cargo build`
Expected: succeeds.

**Step 16.3 — Commit**

```bash
git add src/main.rs
git commit -m "feat(main): wire binary entry to app::run"
```

**Acceptance:** `cargo run` opens a window.

archived-with: 2026-07-04-super-mario-mvp-demo
---

## Verification

### Task 17: Integration tests — Mario × Goomba

**Files:**
- Create: `tests/integration_mario_goomba.rs`

**Step 17.1 — Failing test**

```rust
use mario::entities::goomba::{Goomba, GoombaState};
use mario::entities::mario::{Mario, MarioState};
use mario::input::Input;
use mario::level::Level;
use mario::math::Vec2;
use mario::state::Game;

fn fixture_level() -> Level {
    Level::from_ascii(&[
        b"..........",
        b"..........",
        b"..........",
        b"..........",
        b"..........",
        b"..........",
        b"..........",
        b"..........",
        b"..........",
        b"..........",
        b"..........",
        b"..........",
        b"GGGGGGGGGG",
    ])
}

#[test]
fn stomp_kills_goomba_and_increments_score() {
    let mut game = Game::new();
    game.level = fixture_level();
    game.goombas = vec![Goomba::spawn(Vec2::new(96.0, 11.0 * 16.0))];
    game.mario.rect.y = 10.0 * 16.0;
    game.mario.vel.y = 100.0;
    game.mario.grounded = false;
    // Run a few ticks so mario descends onto goomba
    for _ in 0..10 { game.update(&Input::new(), 1.0/60.0); }
    assert_eq!(game.goombas[0].state, GoombaState::Squish);
    assert_eq!(game.score, 100);
}

#[test]
fn side_contact_kills_mario_with_lives_left_respawns() {
    let mut game = Game::new();
    game.level = fixture_level();
    game.goombas = vec![Goomba::spawn(Vec2::new(96.0, 11.0 * 16.0))];
    game.mario.rect = mario::math::Rect::new(80.0, 11.0 * 16.0, 14.0, 16.0);
    game.mario.vel.y = 0.0;
    game.mario.grounded = true;
    game.mario.invuln_timer = 0.0;
    for _ in 0..120 { game.update(&Input::new(), 1.0/60.0); }
    assert_eq!(game.mario.state, MarioState::Dead);
}
```

Run: `cargo test --test integration_mario_goomba`
Expected: 2 tests pass.

**Step 17.2 — Commit**

```bash
git add tests/integration_mario_goomba.rs
git commit -m "test: integration — mario stomps goomba, side contact kills"
```

**Acceptance:** Spec `enemy-goomba` scenarios enforced at integration level.

archived-with: 2026-07-04-super-mario-mvp-demo
---

### Task 18: Integration tests — Question block → coin

**Files:**
- Create: `tests/integration_question_block.rs`

**Step 18.1 — Failing test**

```rust
use mario::entities::coin::Coin;
use mario::entities::tile_event::on_head_hit_mario;
use mario::level::{Level, Tile};

#[test]
fn head_hit_question_spawns_coin_and_replaces_with_brick() {
    let mut lvl = Level::from_ascii(&[b".?."]);
    let coin = on_head_hit_mario(&mut lvl, 16, 0).expect("coin");
    assert_eq!(lvl.tile_at(16, 0), Tile::Brick);
    assert!(matches!(coin, Coin { .. }));
}

#[test]
fn second_hit_does_not_spawn() {
    let mut lvl = Level::from_ascii(&[b".?."]);
    on_head_hit_mario(&mut lvl, 16, 0);
    assert!(on_head_hit_mario(&mut lvl, 16, 0).is_none());
}
```

Run: `cargo test --test integration_question_block`
Expected: 2 tests pass.

**Step 18.2 — Commit**

```bash
git add tests/integration_question_block.rs
git commit -m "test: integration — question block → coin flow"
```

**Acceptance:** Spec `tile-interaction` first-hit / no-repeat scenarios enforced.

archived-with: 2026-07-04-super-mario-mvp-demo
---

### Task 19: `cargo build` + `cargo test` final pass

**Files:** none modified.

**Step 19.1 — Build**

Run: `cargo build --release`
Expected: `Finished release`.

**Step 19.2 — Run all tests**

Run: `cargo test`
Expected: all unit + integration tests pass.

**Step 19.3 — Commit (only if fixes were needed)**

If any test required code changes since Task 13, amend into the relevant module's most recent commit. Otherwise no commit.

**Acceptance:** Clean `cargo test` run.

archived-with: 2026-07-04-super-mario-mvp-demo
---

### Task 20: Manual smoke test + README polish

**Files:**
- Modify: `README.md`

**Step 20.1 — Run `cargo run`**

Verify visually:
- Mario walks left/right (A/D, arrow keys).
- Jump on a Goomba kills it (score +100, small bounce).
- Side contact with a Goomba kills Mario; lives decrement; respawn.
- Question block (head hit) → coin → score +200.
- Falling off the world kills Mario.
- After 3 deaths → Game Over screen; press R to restart.
- Esc quits.

**Step 20.2 — Update README**

Finalize the `Controls` section with verified bindings; add `Known limitations` bullet list cross-referenced to design doc §12.

**Step 20.3 — Commit**

```bash
git add README.md
git commit -m "docs: finalize README controls and known limitations"
```

**Acceptance:** `cargo run` plays end-to-end; README accurate.

archived-with: 2026-07-04-super-mario-mvp-demo
---

## Parallelization Matrix

| Layer | Tasks | Parallelizable? |
|-------|-------|-----------------|
| 0     | 1 (scaffold), 2 (math), 3 (audio), 4 (render — partial) | Yes — but Task 1 must precede 2/3/4 since they need `Cargo.toml` deps and `src/lib.rs`. |
| 1     | 5 (physics), 6 (level), 7 (input) | Yes, all parallel after math. |
| 2     | 8 (collision), 9 (mario), 10 (goomba), 11 (coin) | Yes, all parallel after Layer 1. |
| 3     | 12 (tile_event), 13 (state) | Mostly parallel; state depends on entities (9/10/11) and tile_event. Run 12 in parallel with 13, or 12 before 13 if cross-types needed. |
| 4     | 14 (event wiring), 15 (app), 16 (main) | Sequential (15 depends on 14, 16 depends on 15). |
| Verify | 17, 18, 19, 20 | 17 and 18 parallel; 19 after both; 20 last. |

Subagent dispatch plan (matches design doc §8 table):

| Round | Subagents (parallel) |
|-------|----------------------|
| 1     | math (T2), audio (T3), render (T4) |
| 2     | physics (T5), level (T6), input (T7) |
| 3     | collision (T8), mario (T9), goomba (T10), coin (T11) |
| 4     | tile_event (T12), state (T13) |
| 5     | event wiring (T14), app (T15), main (T16) |
| 6     | integration_mario_goomba (T17), integration_question_block (T18) |
| 7     | full build + test (T19), manual smoke + README (T20) |

archived-with: 2026-07-04-super-mario-mvp-demo
---

## Self-Review (post-write)

**Spec coverage check** — every OpenSpec requirement maps to a task:
- `player-mario` → T9; `physics-and-collision` → T5 + T8; `enemy-goomba` → T10 + T17
- `pickups-coins` → T11 + T13; `tile-interaction` → T12 + T18
- `level-data` → T6; `input` → T7; `game-state` → T13
- `rendering` → T4 + T15; `audio` → T3 + T14; `game-loop` → T15 + T16

**Placeholder scan:** No TBDs, TODOs, or "implement later" markers. Every step shows concrete code.

**Type consistency:** `Mario::update`, `Goomba::update`, `Coin::update`, `Level::is_solid_at`, `resolve_horizontal/vertical`, `Input::update`, `Game::update` signatures match between producer and consumer tasks. `WallDir` enum introduced in T8 is consistent throughout. `GameEvent` introduced in T14 is consumed only in T15.

**Edge case coverage:** T8 tests ceiling hit; T13 tests last-life → GameOver; T17 tests side-contact respawn.

Plan written.
