# 激光武器设计草案

## 1. 概述
激光武器定位为高命中率、瞬时命中的定点打击手段。玩家点击开火即触发一次激光射击，无需蓄力；通过较高的能量（冷却）消耗来平衡其精准输出。

## 2. 数据定义
- 在 `common/src/entity/sub_kind.rs` 新增 `Laser` 枚举值。
- 在 `common/src/entity/_type.rs` 定义 `EntityType::LaserBeam`（命名可调整），关键属性：
  - `kind = EntityKind::Weapon`
  - `limited = false`
  - `damage`：按单次光束持续时间折算（例如每 0.1 秒造成 2 点伤害）。
  - `speed = Velocity::ZERO`
  - `lifespan = Ticks::from_secs(0.3)` 用于客户端渲染。
  - `sensors` 关闭，避免被视为追踪弹。
- 在需要装备激光的舰船 `armaments` 数组里新增条目，指定 `entity_type = EntityType::LaserBeam`，`reload_override` 控制射速（例如 0.6 秒）。

## 3. 服务器开火逻辑
- 入口：`server/src/world_inbound.rs` 的 `Fire::apply`。
- 当 `armament_entity_data.sub_kind == EntitySubKind::Laser` 时：
  1. 计算射线：原点来自炮口偏移（`entity.transform + armament_transform`），方向取瞄准点或舰艏朝向。
  2. 使用新工具函数（可放于 `server/src/world.rs` 或独立模块）在射程内寻找首个非友军实体，命中规则：
     - 排除同队、同主体实体。
     - 可选：允许穿透，命中后按衰减继续搜索。
  3. 找到目标后立即触发 `Mutation::HitBy`，伤害等于 `laser.damage * beam_duration_factor`；记录命中的 `EntityId` 以便客户端播放火花。
  4. 无论命中与否，创建一个 `LaserBeam` 实体（仅用于可视化），`guidance.direction_target` 与 `transform.direction` 均设为射向方向，`ticks = Ticks::ZERO`。
  5. `world.spawn_here_or_nearby` 失败时返回错误，并不消耗弹药。
- 追加开火限制：
  - 若舰船处于水下且武器未声明 `override_can_fire_underwater`，保持现有限制。
  - 可在 `EntityExtension` 增加 `laser_heat`，在此阶段判断热量是否超限；否则只按 `reload` 控制节奏。

## 4. 激光实体生命周期
- `server/src/world_physics.rs` 中处理 `LaserBeam`：
  - `speed = 0`，仅需在每帧递增 `ticks`，超过 `lifespan` 后触发 `Fate::Remove`。
  - 若要实现持续光束，可改为在 `EntityExtension` 记录 `active_laser`，由 `physics` 每帧迭代命中与能量消耗；本期先按单次射击实现。

## 5. 客户端渲染与交互
- `client/src/interpolated_contact.rs`：为 `EntitySubKind::Laser` 添加粒子和音效触发，命中目标时渲染火花。
- `client/src/sprites_webgl.json` 与 `sprites_audio.json`：添加激光束贴图和射击音效。
- `client/src/game.rs`：HUD 中显示冷却计时；若后续实现热量，显示热量条。
- `client/src/armament.rs`：确保激光被归类为“即发武器”，与现有需要瞄准的武器一致。

## 6. 平衡与扩展点
- 数值建议：
  - `reload_override ≈ 0.6s`，基础伤害乘以 0.2 秒寿命，折合 DPS 与巡航导弹接近但更依赖瞄准。
  - 可对厚装甲目标应用伤害衰减，或引入热量系统限制持续火力。
- 扩展特性：穿透薄装甲、对障碍和地形少量烧蚀、在命中时提供短暂视野。

## 7. 测试计划
1. `cargo test --manifest-path server/Cargo.toml laser`：新增模块测试 `first_hit_in_ray`、伤害衰减与友军过滤。
2. `make run_debug`：手动验证客户端渲染与射击体验。
3. 对战测试：检查高延迟情况下命中同步，以及光束实体的网络带宽占用。

## 8. 后续步骤
- 若未来需要持续按压或能量槽，实现 `Control` 指令扩展（例如 `fire_hold`）。
- 在 `README.md` 或游戏内 `phrases` 增加激光武器说明与使用建议。
