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
- 受影响测试：新增 `tests/` 与各模块内 `#[cfg(test)]` 单元测试