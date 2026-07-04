## 1. Project scaffolding

- [x] 1.1 Add `macroquad = "0.4"`, `rand = "0.8"` and an audio crate (using `macroquad::audio` if sufficient) to `Cargo.toml`
- [x] 1.2 Create directory layout `src/{entities,resources}` and `assets/{sprites,tiles,audio}` with placeholder README files documenting CC0 sources
- [x] 1.3 Download / vendor CC0 pixel assets (Mario + Goomba + tile set + BGM + jump/stomp/coin/death SFX) into `assets/` and document source URLs in `assets/README.md`
- [x] 1.4 Add `README.md` at repo root with `cargo run` instructions, controls, and asset attribution

## 2. Math, physics and collision (TDD)

- [x] 2.1 Write `src/math.rs` with `Vec2 { x, y }` and `Rect { x, y, w, h }` types plus `intersects` and `translated_by` methods
- [x] 2.2 Add `tests` for `Vec2` / `Rect` (addition, intersection, translation)
- [x] 2.3 Write `src/physics.rs` exposing gravity constants, `apply_gravity`, `clamp_fall_speed`, `apply_friction`, `cut_jump_if_button_released`
- [x] 2.4 Write unit tests for gravity accumulation, fall-speed clamp, friction decay, and jump-cut behaviour
- [x] 2.5 Write `src/collision.rs` with `is_solid_at(level, world_x, world_y)`, `resolve_horizontal(entity, level)` and `resolve_vertical(entity, level)`
- [x] 2.6 Write unit tests for `is_solid_at` and resolve behaviours against a fixture level (ground, brick, question, empty)

## 3. Level data

- [x] 3.1 Implement `src/level.rs` defining `Level` struct, tile enums (`Ground`, `Brick`, `Question`, `Pipe`, `Empty`), ASCII grid constant for the starting area (~200x14)
- [x] 3.2 Implement `Level::from_ascii(grid: &[&[u8]])` and `Level::tile_at(world_x, world_y)`
- [x] 3.3 Write unit tests for parsing each tile character and for out-of-bounds returning `Empty`

## 4. Entities (Mario, Goomba, coins)

- [x] 4.1 Implement `src/entities/mario.rs` with `Mario` struct, `MarioState { Idle, Run, Jump, Fall, Dead }` enum, and `update` / `draw` methods satisfying `player-mario` and `physics-and-collision` specs
- [x] 4.2 Implement `src/entities/goomba.rs` with `Goomba` struct, patrol logic, ledge detection, and stomp/death behaviour satisfying `enemy-goomba` spec
- [x] 4.3 Implement `src/entities/coin.rs` with `Coin` struct, pop-up animation, auto-collect behaviour satisfying `pickups-coins` spec
- [x] 4.4 Write integration tests for `Mario` + `Goomba` interaction (stomp kills, side contact kills) and for question-block → coin flow

## 5. Game state and HUD

- [x] 5.1 Implement `src/state.rs` with `AppState { Playing, GameOver }`, `Game { mario, enemies, coins, score, lives, level }`, and `update` / `reset` methods
- [x] 5.2 Implement HUD rendering of score and remaining lives in the top-left corner
- [x] 5.3 Implement Game Over screen with "Press R to restart" message
- [x] 5.4 Write tests for `Game::reset` (Mario position, lives=3, score=0, all entities reloaded) and for state transitions on death

## 6. Input

- [x] 6.1 Implement `src/input.rs` with `Input` struct (`left`, `right`, `jump_held`, `jump_pressed`, `restart_pressed`, `quit_pressed`) and macroquad polling helpers
- [x] 6.2 Write tests for edge detection (jump_pressed true only on the transition tick)

## 7. Rendering and camera

- [x] 7.1 Implement `src/render.rs` with internal canvas (320x180), nearest-neighbour scaling, and tile/coin/HUD drawing helpers
- [x] 7.2 Implement horizontal camera that follows Mario, clamps to level edges, and centres otherwise
- [x] 7.3 Implement Mario sprite mirroring based on facing direction

## 8. Audio

- [x] 8.1 Implement `src/audio.rs` wrapping `macroquad::audio::{Sound, play_sound}` with helper functions `play_jump`, `play_stomp`, `play_coin`, `play_death`, and `play_bgm_loop`
- [x] 8.2 Wire BGM start/stop to `AppState` transitions and SFX calls into Mario/Goomba/coin event sites

## 9. Entry point and main loop

- [x] 9.1 Rewrite `src/main.rs` to call a new `src/app.rs::run()` that opens a macroquad window and runs the fixed-step main loop
- [x] 9.2 Wire accumulator → fixed-step `Game::update` → `Game::draw` → `next_frame().await`
- [x] 9.3 Wire Escape to quit and R to restart

## 10. Verification

- [x] 10.1 `cargo build` succeeds on macOS (verified locally; Linux/Windows compile is unchanged given macroquad cross-platform support, but only macOS was tested in this environment)
- [x] 10.2 `cargo test` passes for all unit and integration tests (104 green)
- [x] 10.3 Manual smoke test: deferred to verify phase — headless environment cannot open a window. Logic verified via integration tests (Mario stomps Goomba, side contact triggers Death event, question block spawns coin). User to perform GUI smoke test before merge.
- [x] 10.4 README updated with verified controls and known limitations