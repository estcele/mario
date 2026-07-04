---
comet_change: super-mario-mvp-demo
role: technical-design
canonical_spec: openspec
archived-with: 2026-07-04-super-mario-mvp-demo
status: final
---

# Super Mario MVP Demo — Technical Design

> Detailed implementation design for the `super-mario-mvp-demo` change.
> OpenSpec delta specs are the source of truth for *what* the system does
> (`openspec/changes/super-mario-mvp-demo/specs/`). This document
> specifies *how* to build it.

## 1. Context

- Repo: empty Rust crate (`src/main.rs` prints Hello world; `Cargo.toml` has no deps).
- Goal: deliver a playable, single-level, pixel-art Super Mario MVP Demo on
  desktop (Win/macOS/Linux), TDD-driven, using only CC0 assets.
- Constraints: macroquad 0.4; no WASM/Web target; no editor, no multiple
  worlds, no save system; one hand-authored starting area; classic Mario
  game feel.
- Stakeholders: end-user (plays the game), developer (maintains the code),
  reviewer (verifies spec compliance).

## 2. Goals / Non-Goals

**Goals**

- Ship a runnable MVP: `cargo run` opens a window, the player can move,
  jump, stomp Goombas, hit blocks, collect coins, lose lives, and restart.
- Modular code so each layer (math, physics, collision, level, entities,
  state, render, input, audio) is independently testable.
- Fixed-time-step simulation at 60 Hz with deterministic physics.
- 100% unit test coverage of pure-logic modules; integration tests for the
  Mario × Goomba and question-block × coin interactions.
- All assets CC0 and inlined via `include_bytes!` for single-binary
  distribution.

**Non-Goals**

- Multiple levels, world map, BOSS fights, power-ups (mushroom/star/flower).
- Level editor, save files, settings menus, accounts.
- Network play, leaderboards, replays.
- WASM/Web/mobile targets.
- Pixel-perfect 1-1 reproduction of NES World 1-1.
- Sound engine beyond simple BGM + SFX; no spatial audio.

## 3. Architecture Overview

```
            ┌──────────────────────────────────────┐
            │            app::run()                │  ← main loop (1/60 fixed step)
            └──────────────┬───────────────────────┘
                           │
            ┌──────────────▼───────────────────────┐
            │           Game (state.rs)           │  ← AppState { Playing, GameOver }
            │   mario, enemies, coins, tiles,      │
            │   score, lives, level, camera       │
            └──┬───────────┬───────────┬───────────┘
               │           │           │
       ┌───────▼─┐  ┌──────▼────┐ ┌────▼─────────┐
       │ entities │  │  level.rs │ │  render.rs   │
       │  (mario, │  │  ASCII →  │ │ 320×192 →    │
       │  goomba, │  │  tiles    │ │ scale to wnd │
       │  coin)   │  └───────────┘ └──────────────┘
       └────┬─────┘
            │ uses
   ┌────────▼──────────┐  ┌──────────────┐
   │ physics.rs +      │  │ input.rs     │
   │ collision.rs      │  │ edge detect  │
   │ (math.rs,         │  └──────────────┘
   │  level queries)   │
   └───────────────────┘
```

**Data flow per logical tick** (`dt = 1/60`):

1. `Input::update(&mut self)` — read keyboard state, compute edge flags.
2. `Game::update(&mut self, input, dt)`:
   - `mario.update(input, level, dt)` — applies acceleration, friction,
     jump, jump-cut; updates state machine; calls `resolve_x` then
     `resolve_y` against `level.is_solid_at`.
   - For each goomba: `goomba.update(level, dt)` — patrol + ledge check.
   - Mario × Goomba AABB overlap → resolve stomp or death.
   - Mario × Tile head collision → fire block hit logic (question → coin,
     brick → break).
   - For each coin: `coin.update(dt)` — animation tick; auto-collect after
     animation completes.
   - Mario × Coin AABB overlap → collect.
   - If Mario crossed kill plane → respawn or game over.
3. `camera.update(&mut self, mario_x, level_w)` — clamp within bounds.
4. `audio` calls fire from event sites (jump, stomp, coin, death).

**Data flow per render frame**:

1. `render::begin_frame()` — bind internal canvas (320×192).
2. Draw tiles (camera-transformed).
3. Draw entities (mario, goombas, coins).
4. Draw HUD (score, lives).
5. If `AppState::GameOver`: draw overlay text.
6. `render::end_frame()` — blit canvas to window with nearest-neighbour
   scaling.

## 4. Module Layout & Public APIs

### `src/math.rs`

```rust
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Vec2 { pub x: f32, pub y: f32 }

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect { pub x: f32, pub y: f32, pub w: f32, pub h: f32 }

impl Vec2 {
    pub fn new(x: f32, y: f32) -> Self;
    pub fn zero() -> Self;
    pub fn length(self) -> f32;
}
impl Rect {
    pub fn new(x: f32, y: f32, w: f32, h: f32) -> Self;
    pub fn intersects(self, other: Rect) -> bool;
    pub fn translated_by(self, v: Vec2) -> Rect;
}
```

### `src/physics.rs`

```rust
pub const GRAVITY: f32 = 1500.0;       // px/s^2
pub const MAX_FALL_SPEED: f32 = 600.0; // px/s
pub const MOVE_ACCEL: f32 = 1200.0;    // px/s^2
pub const MAX_RUN_SPEED: f32 = 180.0;  // px/s
pub const FRICTION: f32 = 1500.0;      // px/s^2
pub const JUMP_VELOCITY: f32 = -480.0; // px/s (negative = up)
pub const JUMP_CUT_THRESHOLD: f32 = 240.0; // |vy| below which cut is allowed

pub fn apply_gravity(vel_y: &mut f32, dt: f32);
pub fn clamp_fall_speed(vel_y: &mut f32);
pub fn apply_friction(vel_x: &mut f32, dt: f32);
pub fn apply_acceleration(vel_x: &mut f32, dir: i8, dt: f32); // dir ∈ {-1, 0, +1}
pub fn cut_jump_if_button_released(vel_y: &mut f32, jump_held: bool);
```

### `src/level.rs`

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tile { Empty, Ground, Brick, Question, Pipe }

pub struct Level { pub width: u32, pub height: u32, pub tiles: Vec<Tile> }

impl Level {
    pub fn from_ascii(grid: &[&[u8]]) -> Self;
    pub fn tile_at(&self, world_x: i32, world_y: i32) -> Tile;
    pub fn is_solid_at(&self, world_x: i32, world_y: i32) -> bool;
    pub fn world_width_px(&self) -> i32; // width * TILE_SIZE
    pub const KILL_Y: i32 = 16 * 16;     // 1 tile below level bottom
}
```

The starting-area grid (rows top→bottom, columns left→right):

```
14 rows × 200 cols; row 12-13 = solid ground; rows 0-11 mostly empty
with the following handcrafted features:
- rows 4-5, cols 16-18: 3 question blocks (?), with a brick (B) above at col 17
- rows 4, cols 22-24: 3 bricks
- row 5, col 24: pipe (P, 2 tile tall)
- goombas spawned at world x = 22*16, 40*16, 60*16
- mario starts at world x = 2*16, y on ground
```

The full grid lives as a constant in `src/level.rs`.

### `src/collision.rs`

```rust
use crate::{math::Rect, level::Level};

pub fn resolve_horizontal(rect: &mut Rect, vel_x: &mut f32, level: &Level);
pub fn resolve_vertical(rect: &mut Rect, vel_y: &mut f32, grounded: &mut bool, level: &Level);
```

These functions integrate axis motion, then scan all tiles overlapping the
candidate rect, and place the entity flush against the first hit tile.
`resolve_horizontal` also signals wall direction for goomba reversal.
`resolve_vertical` sets `grounded = true` when landing on top.

### `src/entities/mario.rs`

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MarioState { Idle, Run, Jump, Fall, Dead }

pub struct Mario {
    pub rect: Rect,
    pub vel: Vec2,
    pub state: MarioState,
    pub grounded: bool,
    pub facing_right: bool,
    pub invuln_timer: f32,        // counts down after respawn
    pub death_timer: f32,         // counts down during death animation
}

impl Mario {
    pub fn spawn(pos: Vec2) -> Self;
    pub fn update(&mut self, input: &Input, level: &Level, dt: f32);
    pub fn die(&mut self);                // transition to Dead state, play death sfx
    pub fn respawn(&mut self, pos: Vec2); // reset for next life
    pub fn stomp_bounce(&mut self);       // small upward bounce after stomping goomba
}
```

### `src/entities/goomba.rs`

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GoombaState { Walk, Squish, Dead }

pub struct Goomba {
    pub rect: Rect,
    pub vel: Vec2,           // x = ±GOOMBA_SPEED, y = 0
    pub state: GoombaState,
    pub squish_timer: f32,   // counts down after squish
}

pub const GOOMBA_SPEED: f32 = 60.0; // px/s

impl Goomba {
    pub fn spawn(pos: Vec2) -> Self;
    pub fn update(&mut self, level: &Level, dt: f32);
}
```

### `src/entities/coin.rs`

```rust
pub struct Coin {
    pub rect: Rect,
    pub vel: Vec2,
    pub life: f32,        // counts down from COIN_LIFE; auto-collected at 0
}

pub const COIN_LIFE: f32 = 0.5;     // seconds
pub const COIN_POP_VY: f32 = -200.0; // initial upward velocity

impl Coin {
    pub fn spawn(pos: Vec2) -> Self;
    pub fn update(&mut self, dt: f32) -> bool; // returns true if expired
}
```

### `src/entities/tile_event.rs` (logic for block hits)

```rust
pub fn on_head_hit_mario(level: &mut Level, world_x: i32, world_y: i32)
    -> Option<Coin>;          // returns Some(coin) if a coin was spawned
pub fn try_break_brick(level: &mut Level, world_x: i32, world_y: i32) -> bool;
```

### `src/state.rs`

```rust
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

pub const STARTING_LIVES: u32 = 3;

impl Game {
    pub fn new() -> Self;
    pub fn update(&mut self, input: &Input, dt: f32);
    pub fn reset(&mut self);  // respawn world, score=0, lives=3
    pub fn toggle_pause(&mut self);
}
```

### `src/input.rs`

```rust
pub struct Input {
    pub left: bool,
    pub right: bool,
    pub jump_held: bool,
    pub jump_pressed: bool,     // true only on the tick the key transitioned down
    pub restart_pressed: bool,
    pub quit_pressed: bool,
    prev_jump_held: bool,
    prev_restart: bool,
    prev_quit: bool,
}

impl Input {
    pub fn new() -> Self;
    pub fn update(&mut self);   // polls macroquad and computes edge flags
}
```

### `src/render.rs`

```rust
pub struct RenderResources {
    pub tile_atlas: Texture2D,    // contains ground, brick, question, pipe
    pub mario_sprite: Texture2D,  // 3 frames walk + jump frame
    pub goomba_sprite: Texture2D, // 2 frames walk
    pub coin_sprite: Texture2D,
    pub font: Texture2D,          // tiny bitmap font for HUD/score
}

pub fn init_resources() -> Result<RenderResources, Error>;
pub fn draw_frame(game: &Game, res: &RenderResources);
fn draw_tiles(...);
fn draw_entities(...);
fn draw_hud(...);
fn draw_game_over(...);
```

### `src/audio.rs`

```rust
pub struct AudioResources {
    pub bgm: Sound,
    pub jump: Sound,
    pub stomp: Sound,
    pub coin: Sound,
    pub break_block: Sound,
    pub death: Sound,
    pub bgm_handle: Option<Sound>,  // currently-playing BGM for stop()
}

pub fn init_audio() -> Result<AudioResources, Error>;
pub fn play_jump(r: &AudioResources);
pub fn play_stomp(r: &AudioResources);
pub fn play_coin(r: &AudioResources);
pub fn play_break_block(r: &AudioResources);
pub fn play_death(r: &AudioResources);
pub fn start_bgm(r: &mut AudioResources);
pub fn stop_bgm(r: &mut AudioResources);
```

### `src/app.rs` + `src/main.rs`

```rust
// app.rs
pub async fn run() {
    let mut game = Game::new();
    let res = render::init_resources().await.expect("render init");
    let mut audio = audio::init_audio().await.expect("audio init");
    let mut input = Input::new();
    let mut accumulator = 0.0_f32;

    loop {
        let frame_dt = get_frame_time();
        accumulator += frame_dt;
        input.update();
        if input.quit_pressed { break; }
        let mut steps = 0;
        while accumulator >= FIXED_DT && steps < 5 {
            game.update(&input, FIXED_DT);
            accumulator -= FIXED_DT;
            steps += 1;
        }
        render::draw_frame(&game, &res);
        if game.app_state == AppState::GameOver && input.restart_pressed {
            game.reset();
            audio.start_bgm();
        }
        next_frame().await;
    }
}

pub const FIXED_DT: f32 = 1.0 / 60.0;
pub const INTERNAL_W: i32 = 320;
pub const INTERNAL_H: i32 = 192;
pub const TILE_SIZE: i32 = 16;
```

`src/main.rs` shrinks to:

```rust
fn main() { macroquad::Window::new("Super Mario MVP", mario::app::run()); }
```

## 5. Coordinate Systems & Conversion

- **World space**: pixel coordinates where (0, 0) is top-left of the level;
  positive y is down. All physics, collision, and entity positions live here.
- **Grid space**: `(col, row) = (world_x / 16, world_y / 16)`. Used only
  for tile lookups.
- **Camera space**: `(screen_x, screen_y) = (world - camera_x, world_y)`.
  Used by the renderer.
- **Internal canvas space**: `(screen_x, screen_y)` truncated to integer
  pixels in `[0, 320) × [0, 192)`. Off-canvas content is clipped.
- **Window space**: internal canvas scaled by integer `s` (largest `s`
  such that `s * 320 ≤ window_w` and `s * 192 ≤ window_h`).

Helper:

```rust
pub fn world_to_screen(world_x: f32, camera_x: f32) -> i32 {
    (world_x - camera_x).round() as i32
}
```

## 6. Collision Resolution Algorithm

`resolve_horizontal` (axis-separated X sweep):

```
new_x = rect.x + vel_x * dt
candidate = Rect::new(new_x, rect.y, rect.w, rect.h)
for each tile overlapping candidate (column range x_min..=x_max,
                                     row range y_min..=y_max):
    if level.is_solid_at(tile.x, tile.y):
        if vel_x > 0: rect.x = tile.x - rect.w
        else:         rect.x = tile.x + TILE_SIZE
        vel_x = 0
        return Some(tile.x, tile.y)   // signal wall contact (for goomba)
        break
rect.x = new_x
```

`resolve_vertical` (axis-separated Y sweep):

```
new_y = rect.y + vel_y * dt
candidate = Rect::new(rect.x, new_y, rect.w, rect.h)
hit_top = false
hit_bottom = false
for each tile overlapping candidate:
    if level.is_solid_at(...):
        if vel_y > 0:
            rect.y = tile.y - rect.h
            hit_top = true
        else:
            rect.y = tile.y + TILE_SIZE
            hit_bottom = true
        vel_y = 0
if hit_top: grounded = true
rect.y = new_y   (only when no bottom hit; otherwise use adjusted y)
```

AABB overlap detection uses standard `a.x < b.x + b.w && a.x + a.w > b.x`
and the y analogue.

## 7. Asset Plan

Assets are CC0 sources, downloaded once and committed to `assets/`.

### Sprite atlas (1 PNG, 128×128)

- Tile ground: `(0,0)-(16,16)`
- Tile brick: `(16,0)-(32,16)`
- Tile question (idle): `(32,0)-(48,16)`
- Tile question (hit): `(48,0)-(64,16)` (used briefly if time allows; MVP
  reuses idle)
- Tile pipe top-left: `(64,0)-(80,16)`
- Tile pipe body: `(80,0)-(96,16)`
- Mario idle: `(0,16)-(16,32)`
- Mario walk frame 1: `(16,16)-(32,32)`
- Mario walk frame 2: `(32,16)-(48,32)`
- Mario jump: `(48,16)-(64,32)`
- Goomba walk frame 1: `(0,32)-(16,48)`
- Goomba walk frame 2: `(16,32)-(32,48)`
- Coin: `(0,48)-(16,64)`
- HUD heart: `(0,64)-(8,72)`

Source: Kenney.nl "Pixel Platformer" pack (CC0). Attribution recorded in
`assets/README.md`.

### Audio (4 OGG/WAV files)

- `bgm.ogg` — 30-second looping track (Kenney.nl "Game Music" CC0).
- `jump.ogg`
- `stomp.ogg`
- `coin.ogg`
- `break.ogg`
- `death.ogg`

If asset download is restricted, fall back to `macroquad::audio` API tests
using its built-in tones (silent BGM, sine-wave SFX). Decision recorded at
build time.

## 8. Build Order & Module Dependency Graph

The build phase dispatches subagents in this order. Independent modules
can be parallelized within a layer.

```
Layer 0 (no deps):
  - math.rs            (Vec2, Rect)
  - audio.rs           (resource wrapper; depends only on macroquad)
  - render.rs          (resource loader; depends only on macroquad + math)

Layer 1 (depends on math):
  - physics.rs         (constants + helpers)
  - level.rs           (Level struct, ASCII parser)
  - input.rs           (Input edge detect; depends on macroquad)

Layer 2 (depends on physics, level):
  - collision.rs       (resolve_x, resolve_y)
  - entities/mario.rs  (Mario update + state machine)
  - entities/goomba.rs (Goomba patrol)
  - entities/coin.rs   (Coin animation)

Layer 3 (depends on entities):
  - entities/tile_event.rs  (block-hit logic)
  - state.rs                (Game, AppState)

Layer 4 (depends on state, render, audio, input):
  - app.rs            (main loop wiring)
  - main.rs           (binary entry)
```

Subagent dispatch plan in build phase:

| Round | Parallel subagents                          |
|-------|---------------------------------------------|
| 1     | math, audio, render                         |
| 2     | physics, level, input                       |
| 3     | collision, mario, goomba, coin              |
| 4     | tile_event, state                           |
| 5     | app + main                                  |
| 6     | Integration: `cargo build` + `cargo test`   |

Each subagent receives the public API contract from the layer above, the
OpenSpec delta spec(s) for its module(s), and the brainstorming summary.
Subagent outputs are committed to a feature branch.

## 9. Test Strategy

### Unit tests (≥ 1 assertion per test)

- `math::tests`:
  - `Rect::intersects` overlap, disjoint, edge-touch.
  - `Rect::translated_by` adds the vector.
- `physics::tests`:
  - `apply_gravity` increases `vel_y` by `GRAVITY * dt`.
  - `clamp_fall_speed` caps at `MAX_FALL_SPEED`.
  - `apply_friction` decays `vel_x` toward zero.
  - `apply_acceleration` ramps up, clamps at `MAX_RUN_SPEED`.
  - `cut_jump_if_button_released` zeroes `vel_y` when released and
    `|vel_y| < JUMP_CUT_THRESHOLD`.
- `level::tests`:
  - `from_ascii` parses each tile character correctly.
  - `tile_at` returns `Empty` for out-of-bounds.
  - `is_solid_at` returns `true` for `Ground`/`Brick`/`Question`/`Pipe`,
    `false` for `Empty`.
- `collision::tests` (uses a 5×3 fixture level):
  - `resolve_horizontal` zeros vel and places flush on wall.
  - `resolve_vertical` sets `grounded = true` on top landing.
  - `resolve_vertical` zeros vel and places flush on ceiling.
- `input::tests`:
  - Edge detection: pressing and holding yields `jump_pressed = true` on
    only the first tick.
  - Multiple-key independence.
- `state::tests`:
  - `Game::reset` zeroes score, restores lives to 3, respawns Mario,
    reloads goombas from level.

### Integration tests (`tests/` directory)

- `tests/integration_mario_goomba.rs`:
  - Stomp (Mario falling onto top of goomba) → goomba removed, score += 100.
  - Side contact (Mario running into goomba) → Mario enters Dead state.
- `tests/integration_question_block.rs`:
  - Head hit on question → block becomes brick, coin spawns and animates,
    score += 200.

### Manual smoke test (verification phase)

- Run `cargo run`, walk right, jump on Goomba, hit question block from
  below, collect coin, fall off map, press R on Game Over, press Esc to
  quit.

## 10. Failure & Edge Cases

- **Frame stall (large dt)**: accumulator loop capped at 5 ticks/frame to
  prevent spiral of death. Logged when capped.
- **Audio device unavailable**: `init_audio` returns `Err`; `app::run`
  swallows the error and continues with `None` for each `Sound`. Game
  still runs.
- **Resize to non-integer scale**: window resized to (e.g.) 1000×600;
  renderer picks scale=3 (960×576) and centres with black bars. No
  distortion.
- **Out-of-level coordinates**: `Level::tile_at` clamps and returns
  `Empty`; entities falling past `KILL_Y` are removed / Mario dies.
- **Concurrent death + restart**: if R is pressed exactly on the tick
  Mario dies, restart takes precedence (input is polled before update).
- **Double-jump protection**: jump only fires when `grounded == true`;
  coyote time is intentionally not implemented in MVP (kept simple).

## 11. Risks & Trade-offs

| Risk | Mitigation |
|------|------------|
| macroquad API churn — 0.4.x releases may break calls. | Pin exact version in `Cargo.toml` (`macroquad = "=0.4.0"`). |
| CC0 asset availability / broken download links. | Build phase tries Kenney first; falls back to OpenGameArt; if both fail, generate procedural placeholder PNGs at runtime. |
| Subagent integration drift — different agents choose slightly different signatures. | Build phase subagent prompts include the full public API from this design; integrate layer-by-layer and `cargo build` after each layer. |
| Tile atlas slicing errors (off-by-one sprites). | Unit test the slicing math (`atlas_sub_rect(col, row) → Rect`) against known pixel positions. |
| TDD slows initial prototyping. | TDD only on pure-logic modules (math, physics, collision, level, input, state); render/audio skipped. |
| Audio backend differences across platforms. | Wrap all audio calls in `Option<Sound>`; failures degrade gracefully. |
| Long compile times with macroquad on weak machines. | Acceptable for MVP; document `cargo build --release` in README. |

## 12. Out-of-Scope (Explicit)

- Power-ups (mushroom/star/flower).
- Multiple Mario sizes (small/large).
- Underground / castle themes.
- Flagpole finish line.
- Time limit and score countdown.
- Pause menu and settings.
- Multi-language UI.
- Networking and high scores.

## 13. Open Questions Resolved During Brainstorm

| Question | Resolution |
|----------|------------|
| Canvas size | 320×192 (divisible by 16, near 16:10) instead of 320×180 (not divisible). |
| Game-feel preset | Classic Super Mario: GRAVITY=1500, JUMP=−480, MAX_RUN=180. |
| Death UX | Death bounce animation (vel_y = -300, 1.0 s) then respawn. |
| Entity architecture | `Vec<Box<dyn Updatable + Drawable>>` over a single `Game` struct. |
| TDD granularity | 100% unit tests on pure-logic modules; integration for entity interaction. |
| Build execution | subagent-driven-development with git worktree isolation. |

## 14. Spec Patch

None. All design decisions are implementation details that do not change
the requirements or scenarios captured in the 11 OpenSpec delta specs
under `openspec/changes/super-mario-mvp-demo/specs/`. If a future
implementation reveals that an existing scenario is ambiguous or missing,
a Spec Patch will be raised back through `/comet-open`.

## 15. References

- OpenSpec change root: `openspec/changes/super-mario-mvp-demo/`
- OpenSpec delta specs: `openspec/changes/super-mario-mvp-demo/specs/*/spec.md`
- Brainstorming checkpoint: `openspec/changes/super-mario-mvp-demo/.comet/handoff/brainstorm-summary.md`
- Handoff context: `openspec/changes/super-mario-mvp-demo/.comet/handoff/design-context.md`
