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

**选择**：`const LEVEL: &[&[u8]] = &[ ... ];`（'G' 地、'B' 砖、'?' 问号、'C' 管道、'.' 空），启动时构造瓦片实体集合

**理由**：
- MVP 单关零工具链依赖
- 直观可读、git diff 友好
- 后续可替换为 Tiled `.tmx`（独立 change）

### 6. 状态机顶层：Playing / GameOver 二态

**选择**：`enum AppState { Playing, GameOver }`，Game Over 时显示大字 + 提示"Press R to restart"

**理由**：MVP 范围内最简，足够演示

### 7. 资源加载：macroquad 内置 `Texture2D::from_file` + `Sound::new`

**选择**：在 `src/assets.rs` 用 `include_bytes!` 嵌入小资源；运行时 `load_texture_from_memory` 加载；音效类似。背景音乐用 OGG。

**理由**：
- 单二进制分发，资源不丢失
- macroquad 提供完整 API

### 8. 输入：直接 `is_key_down` / `is_key_pressed`

**选择**：在 `src/input.rs` 集中映射键位：A/D 或 ←/→ 移动，Space/W/↑ 跳，Esc 退出，R 重开

**理由**：MVP 简单，不需要输入缓冲/连按检测

### 9. 音频：macroquad::audio::Sound + 循环 BGM

**选择**：跳、踩怪、吃金币、死亡各一个 `Sound`；BGM 用 `play_sound(..., PlaySoundParams { looped: true, volume: 0.5 })`

### 10. 测试策略：cargo test 覆盖纯逻辑模块

**选择**：物理、碰撞、状态机、关卡解析用 `#[cfg(test)]` 内单元测试；无头运行，无窗口依赖。GUI 相关（渲染/输入）不测，靠手动试玩。

## Risks / Trade-offs

- [Risk] macroquad API 升级频繁，crate 版本绑定需锁定 → Mitigation: `Cargo.toml` 锁定到 0.4 精确版本
- [Risk] include_bytes! 增大二进制体积 → Mitigation: 资产保持 < 5 MB 总和；接受
- [Risk] 像素瓦片地图手写在代码中可读性下降（关卡大时）→ Mitigation: MVP 单关 ~10x200 字符，可接受；后续独立 change 引入 Tiled
- [Risk] 无 ECS，实体数量增加后难维护 → Mitigation: MVP 实体 < 50 个，结构体直持足够；超 100 再评估
- [Risk] 美术资源版权：必须确认所有素材为 CC0/PD → Mitigation: 资源仅取自 Kenney.nl、OpenGameArt CC0 库，README 注明来源
- [Risk] 跨平台音频路径差异 → Mitigation: 资源打包到二进制中，无路径依赖
- [Risk] 测试时无法渲染验证 → Mitigation: 渲染层不依赖测试覆盖，由手动 smoke test 兜底

## Migration Plan

- 单阶段部署：开发分支提交 → `cargo run` 验证 → 合并到 master
- 无回滚策略（MVP 不存在线上版本）

## Open Questions

- 问号方块出金币动画方式：MVP 简化为方块变砖 + 金币向上弹起再消失（不出道具）
- Mario 生命数：MVP 起始 3 条生命，死亡一次扣 1，归零进入 Game Over
- Goomba 死亡动画：MVP 简化为直接从世界中移除（无压扁帧动画）
- 玩家是否可掉出地图底部：MVP 行为是掉到 y > 某阈值则死亡