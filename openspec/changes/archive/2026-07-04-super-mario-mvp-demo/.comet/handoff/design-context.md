# Comet Design Handoff

- Change: super-mario-mvp-demo
- Phase: design
- Mode: compact
- Context hash: 695ee0870bf5cd46240247812eeb276f8ac987ffe7e48ffd76c2091e3864b3aa

Generated-by: comet-handoff.sh

OpenSpec remains the canonical capability spec. This handoff is a deterministic, source-traceable context pack, not an agent-authored summary.

## openspec/changes/super-mario-mvp-demo/proposal.md

- Source: openspec/changes/super-mario-mvp-demo/proposal.md
- Lines: 1-48
- SHA256: 23a8e0a1c75725ad234e36f8dbfc97a6bc7c3e0550920146b1fa10bdb4a5fc27

```md
## Why

现有 `mario` 项目是一个空壳 Rust crate（仅打印 Hello, world），缺乏任何可玩内容。本 change 将把它改造成一个可在桌面端运行的超级玛丽像素 MVP Demo：实现核心玩法循环（移动 / 跳跃 / 踩怪 / 顶方块 / 收集金币 / 死亡重开）和最小可玩关卡，让项目从「Hello world」跨越到「可玩游戏」。这是后续扩展（多关卡、BOSS、编辑器）的基础。

## What Changes

- 新增 `super-mario-mvp-demo` change，在 `src/` 下建立模块化 Rust 游戏代码：
  - 入口与窗口：`src/main.rs` + `src/app.rs`（macroquad 启动 / 主循环 / 帧驱动）
  - 资源加载：`src/assets.rs`（纹理、精灵表、瓦片、音频统一管理）
  - 渲染：`src/render.rs`（像素画布、相机、瓦片与精灵绘制）
  - 数学与碰撞：`src/math.rs`、`src/collision.rs`（Vec2 / Rect / AABB）
  - 物理：`src/physics.rs`（重力 / 地面贴合 / 水平加速 / 可变跳跃）
  - 实体：`src/entities/`（Mario、Goomba、问号方块、砖块、金币）
  - 关卡：`src/level.rs`（手写单关起始区域数据）
  - 游戏状态：`src/state.rs`（Playing / Game Over 状态机、HUD 计分与生命）
  - 输入：`src/input.rs`（键盘映射）
  - 音频：`src/audio.rs`（BGM + 简易 SFX 播放）
- 新增 `assets/` 目录：放置 CC0 像素美术素材（角色、Goomba、瓦片）和 OGG/WAV 音效
- 新增 `Cargo.toml` 依赖：`macroquad = "*"`、`rand = "*"`、音频播放 crate
- 新增单元测试覆盖物理 / 碰撞 / 状态机（按 TDD 流程）
- 新增 `README.md` 描述运行方式（`cargo run`）
- 不修改任何现有文件（项目尚无任何实质代码）

## Capabilities

### New Capabilities
- `game-loop`: 主循环、固定时间步、帧更新、退出控制
- `rendering`: 像素画布、相机跟随、瓦片与精灵绘制、纹理加载
- `physics-and-collision`: 重力、地面检测、AABB 碰撞、可变跳跃
- `player-mario`: Mario 实体（移动、跳跃、状态：idle/run/jump/dead）
- `enemy-goomba`: Goomba 实体（巡逻、被踩死亡、侧面伤害玩家）
- `tile-interaction`: 瓦片类型（地、砖、问号、空）、头顶触发与出金币
- `pickups-coins`: 金币实体 / 弹出动画 / 收集计分
- `level-data`: 手写单关起始区域瓦片地图数据
- `game-state`: Playing / Game Over 状态机、生命与分数 HUD、重开逻辑
- `input`: 键盘按键到游戏动作的映射（左右/跳/Esc）
- `audio`: BGM 循环 + SFX（跳、吃金币、踩怪、死亡）播放

### Modified Capabilities
无（项目当前没有已有 spec）

## Impact

- 受影响代码：整个 `src/` 目录（目前仅 `main.rs` Hello world，将被替换并扩展）
- 受影响配置：`Cargo.toml`（新增依赖）、`.gitignore`（追加 `target/` 已存在无需改）
- 新增依赖：`macroquad`、`rand`、音频 crate（候选 `quad-snd` 或 `macroquad 自身 audio 模块`）
- 受影响资产：新增 `assets/` 目录（PNG 精灵表、瓦片集、OGG/WAV 音频）
- 受影响文档：`README.md` 新增运行说明
- 受影响测试：新增 `tests/` 与各模块内 `#[cfg(test)]` 单元测试```

## openspec/changes/super-mario-mvp-demo/design.md

- Source: openspec/changes/super-mario-mvp-demo/design.md
- Lines: 1-136
- SHA256: 1f010da591e43ee12e2daabd9cbd4d32aefa52e12251e954e1a8efcc42187a53

[TRUNCATED]

```md
## Context

当前 `mario` 仓库仅有一个空壳 Rust crate（`src/main.rs` 打印 Hello world），需要从零搭建一个可在桌面端运行的像素超级玛丽 MVP Demo。MVP 必须包含核心玩法循环（移动/跳跃/踩怪/顶方块/吃金币/死亡重开）与单关起始区域，使用 Rust + macroquad，使用 CC0 开源美术与音效，按 TDD 流程交付。

约束：
- 桌面跨平台（Win/macOS/Linux），`cargo run` 即可玩
- 不依赖 Web 平台（WASM target）
- 不做关卡编辑器、多关卡、BOSS、网络、存档
- TDD：物理、碰撞、状态机必须先有测试再写实现

## Goals / Non-Goals

**Goals:**
- 实现可玩的 MVP 核心循环：从启动 → 进入关卡 → 移动/跳跃 → 与 Goomba/方块/金币交互 → 死亡 → Game Over → 重开
- 模块化设计：physics / collision / entities / level / state / render / input / audio 各自独立、可测
- 像素保真：低分辨率内部画布（256x224 风格的整数倍放大），最近邻采样，无抗锯齿
- 固定逻辑步长（dt=1/60），确定性物理与碰撞
- 全部使用 CC0 美术与音频素材，资源目录 `assets/` 内完整托管
- 单元测试覆盖核心数学与状态机模块

**Non-Goals:**
- 多关卡与世界地图
- 道具系统（蘑菇/星星/花），仅金币
- 存档、设置菜单
- 网络、WASM、Web、移动端
- 原版世界 1-1 像素级复刻（仅做风格致敬）

## Decisions

### 1. 游戏框架：macroquad

**选择**：`macroquad = "0.4"`（最新稳定版）

**理由**：
- Rust 原生，零 C 依赖（与 SDL2 绑定相比）
- 自带窗口、输入、2D 绘制、纹理加载、音频模块（`macroquad::audio`），单 crate 覆盖 MVP 全部需求
- 默认像素友好（`set_default_filter(FilterMode::Nearest)`）
- 跨平台桌面编译一致（Win/macOS/Linux）

**备选**：
- ggez：API 更"游戏化"但学习曲线略陡，音频需额外 crate
- bevy ECS：对 MVP 偏重，编译时间长
- SDL2 直绑：需 C 库，构建复杂

### 2. 渲染策略：低分辨率内部画布 + 整数倍放大

**选择**：内部画布 `320x180`（16:9），绘制到屏幕时整数倍放大（如 4 倍 = 1280x720），`FilterMode::Nearest`

**理由**：
- 真正的"像素风"：所有逻辑坐标是 16/32 px 网格整数，渲染时整像素无浮点
- 性能更优（绘制少）
- 美术资源天然是 16x16 / 32x32 瓦片

**备选**：
- 直接用屏幕分辨率绘制：需要手动 round 坐标，且抗锯齿破坏像素感
- 自定义着色器：复杂度无收益

### 3. 物理：固定时间步 + 速度/加速度 + AABB 扫描

**选择**：固定步长 `dt = 1.0/60.0`，每个 tick：先水平速度积分 → 水平碰撞解决 → 垂直速度积分（含重力）→ 垂直碰撞解决 → 状态更新（grounded / in_air）

**理由**：
- 确定性、可测试、易调参
- AABB + 单轴扫描对瓦片地图最直接
- 重力常数、加速度、最大速度、跳跃初速度集中常量

**备选**：
- 自由时间步 + 累积器：更平滑但需子步迭代
- 连续碰撞检测：对像素瓦片游戏不必要

### 4. 实体模型：枚举驱动的状态机

**选择**：每个实体是一个 Rust `struct`，持有位置/速度/状态枚举（`MarioState`、`GoombaState`）。`update(dt, world)` 改写自身，`draw(&resources)` 渲染自身。

**理由**：
- 不引入 ECS，MVP 模块数清晰
- 状态机可独立单测
- 单一世界向量持有所有实体

### 5. 关卡数据：代码内常量瓦片网格
```

Full source: openspec/changes/super-mario-mvp-demo/design.md

## openspec/changes/super-mario-mvp-demo/tasks.md

- Source: openspec/changes/super-mario-mvp-demo/tasks.md
- Lines: 1-63
- SHA256: dc4c65e3ae1a4e9ec7357e445218b7b1d03497f4f240e5dcb3278dec625d8603

```md
## 1. Project scaffolding

- [ ] 1.1 Add `macroquad = "0.4"`, `rand = "0.8"` and an audio crate (using `macroquad::audio` if sufficient) to `Cargo.toml`
- [ ] 1.2 Create directory layout `src/{entities,resources}` and `assets/{sprites,tiles,audio}` with placeholder README files documenting CC0 sources
- [ ] 1.3 Download / vendor CC0 pixel assets (Mario + Goomba + tile set + BGM + jump/stomp/coin/death SFX) into `assets/` and document source URLs in `assets/README.md`
- [ ] 1.4 Add `README.md` at repo root with `cargo run` instructions, controls, and asset attribution

## 2. Math, physics and collision (TDD)

- [ ] 2.1 Write `src/math.rs` with `Vec2 { x, y }` and `Rect { x, y, w, h }` types plus `intersects` and `translated_by` methods
- [ ] 2.2 Add `tests` for `Vec2` / `Rect` (addition, intersection, translation)
- [ ] 2.3 Write `src/physics.rs` exposing gravity constants, `apply_gravity`, `clamp_fall_speed`, `apply_friction`, `cut_jump_if_button_released`
- [ ] 2.4 Write unit tests for gravity accumulation, fall-speed clamp, friction decay, and jump-cut behaviour
- [ ] 2.5 Write `src/collision.rs` with `is_solid_at(level, world_x, world_y)`, `resolve_horizontal(entity, level)` and `resolve_vertical(entity, level)`
- [ ] 2.6 Write unit tests for `is_solid_at` and resolve behaviours against a fixture level (ground, brick, question, empty)

## 3. Level data

- [ ] 3.1 Implement `src/level.rs` defining `Level` struct, tile enums (`Ground`, `Brick`, `Question`, `Pipe`, `Empty`), ASCII grid constant for the starting area (~200x14)
- [ ] 3.2 Implement `Level::from_ascii(grid: &[&[u8]])` and `Level::tile_at(world_x, world_y)`
- [ ] 3.3 Write unit tests for parsing each tile character and for out-of-bounds returning `Empty`

## 4. Entities (Mario, Goomba, coins)

- [ ] 4.1 Implement `src/entities/mario.rs` with `Mario` struct, `MarioState { Idle, Run, Jump, Fall, Dead }` enum, and `update` / `draw` methods satisfying `player-mario` and `physics-and-collision` specs
- [ ] 4.2 Implement `src/entities/goomba.rs` with `Goomba` struct, patrol logic, ledge detection, and stomp/death behaviour satisfying `enemy-goomba` spec
- [ ] 4.3 Implement `src/entities/coin.rs` with `Coin` struct, pop-up animation, auto-collect behaviour satisfying `pickups-coins` spec
- [ ] 4.4 Write integration tests for `Mario` + `Goomba` interaction (stomp kills, side contact kills) and for question-block → coin flow

## 5. Game state and HUD

- [ ] 5.1 Implement `src/state.rs` with `AppState { Playing, GameOver }`, `Game { mario, enemies, coins, score, lives, level }`, and `update` / `reset` methods
- [ ] 5.2 Implement HUD rendering of score and remaining lives in the top-left corner
- [ ] 5.3 Implement Game Over screen with "Press R to restart" message
- [ ] 5.4 Write tests for `Game::reset` (Mario position, lives=3, score=0, all entities reloaded) and for state transitions on death

## 6. Input

- [ ] 6.1 Implement `src/input.rs` with `Input` struct (`left`, `right`, `jump_held`, `jump_pressed`, `restart_pressed`, `quit_pressed`) and macroquad polling helpers
- [ ] 6.2 Write tests for edge detection (jump_pressed true only on the transition tick)

## 7. Rendering and camera

- [ ] 7.1 Implement `src/render.rs` with internal canvas (320x180), nearest-neighbour scaling, and tile/coin/HUD drawing helpers
- [ ] 7.2 Implement horizontal camera that follows Mario, clamps to level edges, and centres otherwise
- [ ] 7.3 Implement Mario sprite mirroring based on facing direction

## 8. Audio

- [ ] 8.1 Implement `src/audio.rs` wrapping `macroquad::audio::{Sound, play_sound}` with helper functions `play_jump`, `play_stomp`, `play_coin`, `play_death`, and `play_bgm_loop`
- [ ] 8.2 Wire BGM start/stop to `AppState` transitions and SFX calls into Mario/Goomba/coin event sites

## 9. Entry point and main loop

- [ ] 9.1 Rewrite `src/main.rs` to call a new `src/app.rs::run()` that opens a macroquad window and runs the fixed-step main loop
- [ ] 9.2 Wire accumulator → fixed-step `Game::update` → `Game::draw` → `next_frame().await`
- [ ] 9.3 Wire Escape to quit and R to restart

## 10. Verification

- [ ] 10.1 `cargo build` succeeds on macOS, Linux and Windows (or document which were verified)
- [ ] 10.2 `cargo test` passes for all unit and integration tests
- [ ] 10.3 Manual smoke test: run the game, walk right, jump on a Goomba, collect a coin, hit a question block, fall off the world, restart with R, quit with Esc
- [ ] 10.4 README updated with verified controls and known limitations```

## openspec/changes/super-mario-mvp-demo/specs/audio/spec.md

- Source: openspec/changes/super-mario-mvp-demo/specs/audio/spec.md
- Lines: 1-30
- SHA256: 30fcec9f62517dd4a322089872a1e06e31bc2f6e6ea54c15dbbbc63356d09fe9

```md
## ADDED Requirements

### Requirement: Background music loops during play
The system SHALL play a looping background music track from `assets/audio/bgm.ogg` whenever `AppState` is `Playing`, with volume 0.5, and stop it on `GameOver`.

#### Scenario: BGM starts on entering Playing
- **WHEN** `AppState` transitions to `Playing`
- **THEN** the BGM SHALL begin playing with looping enabled

#### Scenario: BGM stops on Game Over
- **WHEN** `AppState` transitions to `GameOver`
- **THEN** the BGM SHALL stop

### Requirement: Sound effects trigger on game events
The system SHALL play a distinct sound effect for jump, stomp, coin, and death events using sounds loaded from `assets/audio/`.

#### Scenario: Jump sound on takeoff
- **WHEN** Mario begins a jump from the ground
- **THEN** the jump sound SHALL play exactly once

#### Scenario: Stomp sound on killing Goomba
- **WHEN** a Goomba is removed by stomp
- **THEN** the stomp sound SHALL play exactly once

#### Scenario: Coin sound on collection
- **WHEN** a coin is collected by Mario or by question-block spawn
- **THEN** the coin sound SHALL play exactly once

#### Scenario: Death sound on losing a life
- **WHEN** Mario enters Dead state
- **THEN** the death sound SHALL play exactly once```

## openspec/changes/super-mario-mvp-demo/specs/enemy-goomba/spec.md

- Source: openspec/changes/super-mario-mvp-demo/specs/enemy-goomba/spec.md
- Lines: 1-25
- SHA256: 882a2c696f0d3054bed469f924ae853a3dd0a1a920410c29314f2918387df26f

```md
## ADDED Requirements

### Requirement: Goomba patrols left and right
The system SHALL spawn Goombas that walk at constant speed in their initial facing direction and reverse direction upon hitting a wall or a step edge.

#### Scenario: Walks until wall
- **WHEN** a Goomba's horizontal motion would overlap a solid tile
- **THEN** the Goomba SHALL reverse direction and continue walking

#### Scenario: Reverses at ledge
- **WHEN** the tile immediately ahead in the walking direction is empty (cliff)
- **THEN** the Goomba SHALL reverse direction before stepping off

### Requirement: Goomba dies when stomped
The system SHALL destroy a Goomba when Mario's AABB overlaps its top quarter while Mario is moving downward.

#### Scenario: Stomp kills Goomba
- **WHEN** Mario's bottom AABB overlaps the top portion of a Goomba AND Mario's vertical velocity is positive
- **THEN** the Goomba SHALL be removed from the world, score SHALL increase by 100, and a stomp sound SHALL play

### Requirement: Goomba damages Mario on side contact
The system SHALL damage Mario when Mario's AABB overlaps a Goomba outside the stomp region while Mario is alive.

#### Scenario: Side contact kills Mario
- **WHEN** Mario's AABB overlaps a Goomba outside its top quarter and Mario is not invulnerable
- **THEN** Mario SHALL enter the Dead state and lose one life```

## openspec/changes/super-mario-mvp-demo/specs/game-loop/spec.md

- Source: openspec/changes/super-mario-mvp-demo/specs/game-loop/spec.md
- Lines: 1-18
- SHA256: d9077b94fb0c24b76c88daae1f80b4cd1d03e80b1e3cc0a4ddd3d2b38a020daf

```md
## ADDED Requirements

### Requirement: Game main loop runs at fixed time step
The system SHALL run a main game loop with a fixed logical time step of 1/60 seconds (dt = 1.0/60.0) and render once per OS frame, while advancing all entity updates by whole logical steps per accumulated frame time.

#### Scenario: Frame accumulator advances multiple steps
- **WHEN** the OS reports a frame delta greater than 1/60 seconds
- **THEN** the loop SHALL run whole logical ticks (dt each) until accumulated time is below one tick, then render once

#### Scenario: Quit on Escape
- **WHEN** the user presses the Escape key
- **THEN** the game SHALL exit the main loop and terminate the process

### Requirement: Window uses nearest-neighbour scaling
The system SHALL configure the rendering context to scale the internal pixel canvas to the window with FilterMode::Nearest so that pixels remain sharp at any zoom level.

#### Scenario: Pixel-perfect upscaling
- **WHEN** the window is resized to a non-integer multiple of the internal canvas size
- **THEN** the rendering SHALL use integer scaling and clamp to the largest integer scale that fits the window```

## openspec/changes/super-mario-mvp-demo/specs/game-state/spec.md

- Source: openspec/changes/super-mario-mvp-demo/specs/game-state/spec.md
- Lines: 1-22
- SHA256: b962de282d4d050eacdd49658899437f2f848f1a3cc8c4474d00c6d813e4463a

```md
## ADDED Requirements

### Requirement: Top-level game state machine
The system SHALL maintain an `AppState` with at least the variants `Playing` and `GameOver`, and route update + render accordingly.

#### Scenario: Transition to GameOver on death
- **WHEN** Mario's lives reach 0
- **THEN** `AppState` SHALL transition to `GameOver` and a Game Over screen SHALL render

#### Scenario: Restart on R key
- **WHEN** the user presses R while in GameOver
- **THEN** the game SHALL reset Mario, enemies, coins, score and lives, and `AppState` SHALL return to `Playing`

### Requirement: Score and lives HUD
The system SHALL display score and remaining lives in the top-left corner of the canvas at all times during `Playing`.

#### Scenario: HUD reflects score change
- **WHEN** score changes
- **THEN** the next frame's HUD SHALL show the new score

#### Scenario: HUD reflects life loss
- **WHEN** Mario loses a life
- **THEN** the next frame's HUD SHALL show one fewer life icon```

## openspec/changes/super-mario-mvp-demo/specs/input/spec.md

- Source: openspec/changes/super-mario-mvp-demo/specs/input/spec.md
- Lines: 1-18
- SHA256: 5b4d3bd7ddacc76b7028f45783546e1cbb6424438bd24ed002eb8a58932abf40

```md
## ADDED Requirements

### Requirement: Keyboard input mapping
The system SHALL map keyboard input to logical actions: MoveLeft (A or LeftArrow), MoveRight (D or RightArrow), Jump (Space, W or UpArrow), Restart (R), Quit (Escape).

#### Scenario: Pressing left moves Mario left
- **WHEN** the user presses A or LeftArrow
- **THEN** `Input::left` SHALL be true for the next logical tick

#### Scenario: Pressing jump triggers a jump
- **WHEN** the user presses Space, W or UpArrow while grounded
- **THEN** `Input::jump_pressed` SHALL be true for the logical tick in which it transitioned

### Requirement: One-shot edge detection
The system SHALL distinguish held buttons from freshly pressed edges so that jump and restart fire exactly once per physical keypress.

#### Scenario: Jump does not repeat while held
- **WHEN** the user holds the jump key down
- **THEN** only the first tick after the transition SHALL report `jump_pressed = true`; subsequent ticks SHALL report false until the key is released and pressed again```

## openspec/changes/super-mario-mvp-demo/specs/level-data/spec.md

- Source: openspec/changes/super-mario-mvp-demo/specs/level-data/spec.md
- Lines: 1-18
- SHA256: 620d8a9d12be833ef434a119698e68beeb039b829f663f3571f11f0962e44068

```md
## ADDED Requirements

### Requirement: Single hand-authored starting area
The system SHALL define exactly one playable level as a constant ASCII grid in `src/level.rs`, representing a starting area of approximately 200 columns x 14 rows.

#### Scenario: Grid loads at startup
- **WHEN** the game starts
- **THEN** the level SHALL be parsed from the constant grid and tiles SHALL be spawned into the world

#### Scenario: Tile characters
- **WHEN** the parser reads a cell
- **THEN** '.' SHALL mean empty, 'G' SHALL mean ground, 'B' SHALL mean brick, '?' SHALL mean question, 'P' SHALL mean pipe

### Requirement: Level bounds clamping
The system SHALL prevent Mario and enemies from leaving the level horizontally or falling below the kill plane.

#### Scenario: Kill plane below level
- **WHEN** an entity's y exceeds KILL_Y
- **THEN** the entity SHALL trigger Mario death (if Mario) or be removed (if Goomba)```

## openspec/changes/super-mario-mvp-demo/specs/physics-and-collision/spec.md

- Source: openspec/changes/super-mario-mvp-demo/specs/physics-and-collision/spec.md
- Lines: 1-48
- SHA256: bae4de1004805de27f86dde16e12d4420205e37f4157d8c56091efcb45d272c1

```md
## ADDED Requirements

### Requirement: Gravity applies each tick
The system SHALL apply a downward gravitational acceleration to all entities with `affected_by_gravity = true` each logical tick.

#### Scenario: Free-fall velocity increases
- **WHEN** an entity is in the air and `affected_by_gravity` is true
- **THEN** its vertical velocity SHALL increase by GRAVITY * dt each tick

#### Scenario: Falling cap
- **WHEN** vertical velocity exceeds MAX_FALL_SPEED
- **THEN** velocity SHALL be clamped to MAX_FALL_SPEED

### Requirement: AABB axis-separated collision resolution
The system SHALL resolve collisions using axis-separated AABB scans: integrate horizontal motion first and resolve X overlap with solid tiles, then integrate vertical motion and resolve Y overlap.

#### Scenario: Horizontal collision stops motion
- **WHEN** an entity's horizontal motion would cause its AABB to overlap a solid tile
- **THEN** the entity SHALL be placed flush against the tile and its horizontal velocity SHALL be zeroed

#### Scenario: Landing on top of a tile
- **WHEN** an entity's downward motion would cause its AABB to overlap a solid tile from above
- **THEN** the entity SHALL be placed on top of the tile, vertical velocity zeroed, and the entity SHALL be marked `grounded = true`

#### Scenario: Hitting ceiling from below
- **WHEN** an entity's upward motion would cause its AABB to overlap a solid tile from below
- **THEN** the entity SHALL be placed flush below the tile and vertical velocity SHALL be zeroed

### Requirement: Variable-height jump
The system SHALL allow the player to start a jump with full jump velocity and cut the jump short when the jump button is released while still ascending, yielding a shorter arc.

#### Scenario: Full jump when button held
- **WHEN** the player presses jump while grounded and holds it
- **THEN** vertical velocity SHALL be set to JUMP_VELOCITY and the player SHALL ascend to JUMP_VELOCITY^2 / (2*GRAVITY) pixels

#### Scenario: Short jump when button released early
- **WHEN** the player releases jump while vertical velocity is positive and below half of JUMP_VELOCITY
- **THEN** vertical velocity SHALL be set to 0 immediately

### Requirement: Tile occupancy query
The system SHALL expose a pure function `is_solid_at(world_x, world_y) -> bool` that returns whether the tile at the given world position is solid (ground/brick/question/pipe), without mutating state.

#### Scenario: Returns true for ground tile
- **WHEN** the queried world position maps to a ground tile in the loaded level
- **THEN** `is_solid_at` SHALL return true

#### Scenario: Returns false for empty tile
- **WHEN** the queried world position maps to an empty cell
- **THEN** `is_solid_at` SHALL return false```

## openspec/changes/super-mario-mvp-demo/specs/pickups-coins/spec.md

- Source: openspec/changes/super-mario-mvp-demo/specs/pickups-coins/spec.md
- Lines: 1-11
- SHA256: 992fbbd0e5dc794e0ba758afa01d4778df69a09fd20a6a80fe05ae6ce673dac5

```md
## ADDED Requirements

### Requirement: Coin collectible increases score
The system SHALL spawn coins from question blocks and allow Mario to collect them by overlapping their AABB; each collected coin SHALL add 200 to the score and play a coin sound.

#### Scenario: Collect coin increases score
- **WHEN** Mario's AABB overlaps a coin
- **THEN** the coin SHALL be removed, score SHALL increase by 200, and a coin sound SHALL play

#### Scenario: Coin animation
- **WHEN** a coin is spawned from a question block
- **THEN** the coin SHALL rise a fixed distance over a fixed duration then be auto-collected```

## openspec/changes/super-mario-mvp-demo/specs/player-mario/spec.md

- Source: openspec/changes/super-mario-mvp-demo/specs/player-mario/spec.md
- Lines: 1-30
- SHA256: e5e36b7a2b9afda5b57c003f5bab08a9486eb8c0707fa8bfafbc560a55ad7556

```md
## ADDED Requirements

### Requirement: Mario moves horizontally with acceleration
The system SHALL allow Mario to move left and right with acceleration toward the target direction and deceleration when no input is held, capped by MAX_RUN_SPEED.

#### Scenario: Accelerates while moving
- **WHEN** the player holds the right key
- **THEN** Mario's horizontal velocity SHALL increase by MOVE_ACCEL * dt each tick up to MAX_RUN_SPEED

#### Scenario: Decelerates when no input
- **WHEN** the player is not pressing any horizontal key
- **THEN** Mario's horizontal velocity SHALL decrease by FRICTION * dt each tick toward zero

#### Scenario: Faces movement direction
- **WHEN** Mario's horizontal velocity is positive
- **THEN** Mario's sprite SHALL be drawn facing right; when negative, facing left (mirrored)

### Requirement: Mario state machine
The system SHALL maintain a Mario state machine with states {Idle, Run, Jump, Fall, Dead} and transition according to input and physics events.

#### Scenario: Jump state on takeoff
- **WHEN** the player presses jump while Mario is in Idle or Run and grounded
- **THEN** Mario's state SHALL transition to Jump and vertical velocity SHALL be set to JUMP_VELOCITY

#### Scenario: Fall state when leaving ground
- **WHEN** Mario was grounded and a tick leaves grounded == false
- **THEN** Mario's state SHALL transition to Fall

#### Scenario: Dead state on damage
- **WHEN** Mario collides with a damaging entity from the side while alive
- **THEN** Mario's state SHALL transition to Dead and the game SHALL transition to GameOver (or respawn if lives remain)```

## openspec/changes/super-mario-mvp-demo/specs/rendering/spec.md

- Source: openspec/changes/super-mario-mvp-demo/specs/rendering/spec.md
- Lines: 1-25
- SHA256: cbf30e622a165b17d187c1d8cf35de4a40b06bfa3d67840a6ab325cd64dfd610

```md
## ADDED Requirements

### Requirement: Internal pixel canvas at low resolution
The system SHALL maintain an internal render canvas of 320x180 pixels and draw all game content into it before scaling to the window.

#### Scenario: All gameplay drawn into internal canvas
- **WHEN** the main loop calls render
- **THEN** tiles, entities and HUD SHALL be drawn into the 320x180 internal canvas using integer pixel coordinates

### Requirement: Camera follows Mario horizontally
The system SHALL position the camera so that Mario is horizontally near the horizontal centre of the canvas while staying within the level bounds, and vertically fixed at ground level.

#### Scenario: Mario centred when far from edges
- **WHEN** Mario's world x is greater than the camera's left bound and less than the right bound of the level
- **THEN** the camera x SHALL equal (Mario.x - canvas_width/2)

#### Scenario: Camera clamped at level edges
- **WHEN** Mario would be drawn outside the level bounds
- **THEN** the camera SHALL clamp so the level edge aligns with the canvas edge

### Requirement: Tiles drawn from a sprite sheet
The system SHALL draw each tile type (ground, brick, question, pipe) from a single tile sprite sheet using the tile's source rectangle.

#### Scenario: Tile renders correct sprite
- **WHEN** a tile of type "question" exists at grid position (x, y)
- **THEN** the renderer SHALL draw the question-mark sprite from the tile sheet at world position (x * TILE_SIZE, y * TILE_SIZE)```

## openspec/changes/super-mario-mvp-demo/specs/tile-interaction/spec.md

- Source: openspec/changes/super-mario-mvp-demo/specs/tile-interaction/spec.md
- Lines: 1-22
- SHA256: f8b8e4d4fa9b2527171f7d422567a40f109bf0df41d8e9623e3928384361702d

```md
## ADDED Requirements

### Requirement: Question block produces a coin when hit from below
The system SHALL convert a question block into a normal brick and spawn an animated coin when Mario's head collides with the bottom of the block from below, only once per block.

#### Scenario: First hit spawns coin
- **WHEN** Mario's vertical motion collides with the bottom of a question block
- **THEN** the block SHALL change to brick, a coin SHALL pop up and be collected, and score SHALL increase by 200

#### Scenario: Subsequent hits do nothing
- **WHEN** Mario hits a block that has already been activated
- **THEN** no coin SHALL spawn and the block SHALL remain as brick

### Requirement: Brick block breaks when hit from below
The system SHALL allow small Mario to break a brick block by hitting it from below with an upward motion; otherwise the brick SHALL be solid (acts as ceiling).

#### Scenario: Brick breaks on hit
- **WHEN** Mario collides with the bottom of a brick block from below
- **THEN** the brick SHALL be removed from the world and a break sound SHALL play

#### Scenario: Brick blocks upward motion when solid
- **WHEN** Mario's upward motion collides with the bottom of a solid block
- **THEN** Mario SHALL be placed below the block and vertical velocity zeroed```

