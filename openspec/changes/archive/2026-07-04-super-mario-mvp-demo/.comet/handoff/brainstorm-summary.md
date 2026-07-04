# Brainstorm Summary

- Change: super-mario-mvp-demo
- Date: 2026-07-04

## 确认的技术方案

### 实现方法
- **栈**：Rust + macroquad 0.4（最新稳定版）+ rand 0.8（仅占位预留）
- **画布**：内部 320×180 像素绘制，但瓦片大小选 16×16 不能整除 → **设计决定**改用 320×192（12 行瓦片）以让瓦片完美对齐，画面比例 5:3 接近 16:10
- **物理**：固定 dt=1/60、AABB 单轴扫描、轴分离 X→Y、可变跳跃（释放跳键削减上升速度）
- **实体**：`Game { mario, enemies: Vec<Goomba>, coins: Vec<Coin>, tiles: Vec<Tile>, score, lives, app_state }`，每帧顺序 update 各自 `update` + `draw`
- **状态机**：Mario 5 态 (Idle/Run/Jump/Fall/Dead)；App 2 态 (Playing/GameOver)
- **关卡**：常量 `&[&[u8]]`，200 列 × 14 行（行 0-1 天空，2-12 地面+方块，13 最底层）
- **资源**：`include_bytes!` 内嵌 PNG 纹理集与 OGG 音频；纹理图集按子区域切割（Mario 3 帧 walk + jump / Goomba 2 帧 / 4 类瓦片 / 金币 1 帧）
- **音频**：macroquad::audio 模块，跳/踩/金币/死亡各一个 SFX，BGM 用 OGG 循环
- **输入**：在 `Input::update()` 内读取上一帧键位状态做边沿检测

### 手感参数（传统超级玛丽）
- GRAVITY = 1500 px/s²
- JUMP_VELOCITY = -480 px/s
- MAX_FALL_SPEED = 600 px/s
- MOVE_ACCEL = 1200 px/s²
- MAX_RUN_SPEED = 180 px/s
- FRICTION = 1500 px/s²
- JUMP_CUT_THRESHOLD = 0.5 * |JUMP_VELOCITY|
- TILE_SIZE = 16 px
- INTERNAL_W = 320, INTERNAL_H = 192
- CAMERA_LOCK_AT_EDGE = 8 (px 留白)

### 死亡动画
- 进入 Dead 状态后：y_vel = -300（弹起），1.0s 后下落到 KILL_Y，触发 respawn（lives-=1）或 Game Over（lives=0）

### TDD 粒度
- **逻辑模块 100% 单测**：`math::Vec2/Rect`、`physics::{apply_gravity, apply_friction, clamp_fall_speed, cut_jump}`、`collision::{is_solid_at, resolve_x, resolve_y}`、`level::from_ascii`、`input::update` 边沿检测、`state::Game::reset`、状态机转移表
- **集成测试**：`mario vs goomba`（stomp / side contact）、`question block → coin spawn`
- **不测**：render、audio、main loop（手动 smoke）

### Build 阶段执行
- **subagent-driven-development**：在 build 阶段按依赖图（math → physics → collision → level → input → entities → state → render → audio → main）派发子 agent 并行实现独立模块
- subagent 各自带独立 task 上下文，完成后回主 session 集成

### Build 隔离
- 隔离方式：使用 git worktree（默认推荐），避免污染当前 master 分支

## 关键取舍与风险

- **画布 320×180 vs 瓦片 16 对齐**：原选项 320×180/16=11.25 不整除 → 改 320×192，12 行瓦片
- **macroquad 音频后端差异**：macOS/Linux/Windows 默认音频后端可能不同 → 接受默认行为；如某平台无音频，graceful degrade（`Option<Sound>`）
- **资源版权**：仅使用 Kenney.nl / OpenGameArt CC0 资源，README 注明；MVP 内嵌二进制，资源不会因路径丢失
- **TDD 全部覆盖会让 build 慢**：仅逻辑模块，渲染/音频跳过
- **subagent 集成**：每个 subagent 任务必须给出明确的「输入契约」（如 collision 接口签名）和「输出契约」（编译通过 + 测试通过），否则集成期会出问题
- **帧率抖动**：固定 dt + 累加器最多迭代 5 次/tick 防止 spiral of death

## 测试策略

- 全部 `#[cfg(test)] mod tests` 内嵌单测，无需外部 crate
- 关键 fixture：`tests/fixtures/level_minimal.txt`（3×3 测试关卡）
- 集成测试放在 `tests/integration_mario_goomba.rs` 和 `tests/integration_question_block.rs`
- `cargo test --workspace` 必须全绿才能进入 verify

## Spec Patch

无 — 当前 11 份 capability spec 已覆盖所有验收场景，无需回写。已识别的设计决定（如 320×192 画布、传统超级玛丽调参、Mario 死亡弹起动画）均不冲突现有 spec，仅是实现细节。

如 Build 阶段发现验收场景不足，会通过「设计发现」回到 brainstorming。