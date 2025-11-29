# 武器栏位计算算法和逻辑

## 1. 问题背景

在mk48游戏中，每艘舰船的武器装备数量受到`ReloadsStorage`类型的限制，该类型定义为`u32`，即32位无符号整数。这意味着每艘舰船最多只能有32个武器装备栏位。

当舰船的武器装备数量超过32个时，会导致以下问题：
1. 编译错误：`proc-macro derive panicked`和`called Option::unwrap() on a None value`
2. 运行时错误：无法正确处理超过32个武器装备的舰船

## 2. 武器装备数量计算规则

在计算舰船的武器装备数量时，需要考虑以下因素：

### 2.1 基本计算
每个`#[armament(...)]`属性定义一个武器装备栏位。

### 2.2 symmetrical参数的影响
当武器装备定义中包含`symmetrical`参数时，该武器装备会在舰船的左右两侧各配置一个，因此数量需要乘以2。

例如：
```rust
#[armament(Mark18, forward = -7, side = 2.3, angle = 7.5, symmetrical, external)]
```
这行定义了2个武器装备（左侧1个，右侧1个）。

### 2.3 count参数的影响
当武器装备定义中包含`count`参数时，表示该位置配置的武器装备数量。

例如：
```rust
#[armament(Essm, forward = 60, side = 14, count = 4, symmetrical, vertical)]
```
这行定义了8个武器装备（count=4，symmetrical使数量翻倍）。

### 2.4 turret参数的影响
当武器装备定义中包含`turret`参数时，该武器装备属于某个炮塔的子武器。炮塔本身不计入武器装备数量，但炮塔上的武器装备需要计算在内。

### 2.5 hidden参数的影响
当武器装备定义中包含`hidden`参数时，该武器装备仍然计入总数，只是在视觉上不可见。

## 3. 计算示例

### 3.1 Ford级航母武器装备计算

```rust
#[armament(F35C, forward = 100, side = 10, angle = 0, count = 3, symmetrical, external)]
// count=3, symmetrical → 3×2=6个

#[armament(E2D, forward = 50, side = 15, angle = 0, symmetrical, external)]
// count=1(默认), symmetrical → 1×2=2个

#[armament(Essm, forward = 60, side = 14, count = 4, symmetrical, vertical)]
// count=4, symmetrical → 4×2=8个

#[armament(Tomahawk, forward = -40, side = 16, angle = 30, count = 2, symmetrical, vertical)]
// count=2, symmetrical → 2×2=4个

#[turret(_5InchMk45, forward = 90, side = 16, medium, azimuth_b = 30)]
// 炮塔本身不计入，但炮塔上的武器装备需要计算

#[turret(_5InchMk45, forward = -90, side = 16, angle = 180, medium, azimuth_b = 30)]
// 炮塔本身不计入，但炮塔上的武器装备需要计算

#[turret(Phalanx, forward = 70, side = -18, fast)]
// 炮塔本身不计入，但炮塔上的武器装备需要计算

#[exhaust(forward = 0, side = -20, symmetrical)]
// 排气口不计入武器装备数量

#[exhaust(forward = -30, side = -20, symmetrical)]
// 排气口不计入武器装备数量
```

舰载机携带的武器也需要计算：
- 每架F35C携带：4个AMRAAM导弹（2个位置，每个位置count=2，symmetrical）
- 每架E2D携带：4个AMRAAM导弹（2个位置，每个位置count=2，symmetrical）

总计：
- 舰船直接装备：6+2+8+4 = 20个
- F35C携带：6架×4个 = 24个
- E2D携带：2架×4个 = 8个
- 总计：20+24+8 = 52个（超过32个限制）

### 3.2 修改后的Ford级航母武器装备计算

为了满足32个限制，需要减少武器装备数量：

```rust
#[armament(F35C, forward = 100, side = 10, angle = 0, count = 1, symmetrical, external)]
// count=1, symmetrical → 1×2=2个

#[armament(E2D, forward = 50, side = 15, angle = 0, symmetrical, external)]
// count=1(默认), symmetrical → 1×2=2个

#[armament(Essm, forward = 60, side = 14, count = 2, symmetrical, vertical)]
// count=2, symmetrical → 2×2=4个

#[armament(Tomahawk, forward = -40, side = 16, angle = 30, count = 1, symmetrical, vertical)]
// count=1, symmetrical → 1×2=2个
```

舰载机携带的武器也减少：
- 每架F35C携带：2个AMRAAM导弹（2个位置，每个位置count=1，symmetrical）
- 每架E2D携带：2个AMRAAM导弹（2个位置，每个位置count=1，symmetrical）

总计：
- 舰船直接装备：2+2+4+2 = 10个
- F35C携带：2架×2个 = 4个
- E2D携带：2架×2个 = 4个
- 炮塔装备：需要查看炮塔定义
- 总计：10+4+4+炮塔装备数量 < 32个

## 4. 解决方案

### 4.1 计算算法

在设计舰船时，应按照以下步骤计算武器装备数量：

1. 遍历所有`#[armament(...)]`定义
2. 对于每个定义，计算基础数量：
   - 如果有`count`参数，使用该值
   - 否则，默认为1
3. 如果有`symmetrical`参数，将数量乘以2
4. 累加所有武器装备数量
5. 计算舰载机携带的武器数量
6. 确保总数不超过32个

### 4.2 代码实现示例

```rust
fn calculate_weapon_slots(armament_definitions: &[ArmamentDefinition]) -> u32 {
    let mut total_slots = 0;
    
    for armament in armament_definitions {
        let mut count = armament.count.unwrap_or(1);
        
        // symmetrical参数使数量翻倍
        if armament.symmetrical {
            count *= 2;
        }
        
        total_slots += count;
    }
    
    total_slots
}
```

### 4.3 验证方法

在编译前，可以通过以下方式验证武器装备数量：

1. 手动计算所有武器装备定义
2. 使用脚本自动计算（如Python脚本）
3. 在EntityTypeData宏中添加验证逻辑

```rust
// 在EntityTypeData宏中添加验证
if total_armaments > 32 {
    panic!("Entity {} has {} armaments, which exceeds the 32-bit limit", 
           entity_name, total_armaments);
}
```

## 5. 最佳实践

### 5.1 设计原则

1. **平衡性**：在不超过32个限制的前提下，合理分配武器装备
2. **功能性**：确保舰船具有足够的火力和防御能力
3. **真实性**：参考现实中的舰船武器配置

### 5.2 优化策略

1. **共享武器系统**：多个位置使用相同的武器类型
2. **模块化设计**：使用炮塔来承载多个武器装备
3. **优先级排序**：优先配置最重要的武器装备

### 5.3 调试技巧

1. **添加日志**：在EntityTypeData宏中添加武器装备数量的日志输出
2. **单元测试**：为武器装备计算函数编写单元测试
3. **静态分析**：使用工具静态分析武器装备定义

## 6. 常见问题和解决方案

### 6.1 超过限制的错误信息

当武器装备数量超过32个时，可能会出现以下错误：
- `proc-macro derive panicked`
- `called Option::unwrap() on a None value`
- `ReloadsStorage`相关错误

### 6.2 解决步骤

1. 计算舰船的武器装备总数
2. 识别数量最多的武器装备类型
3. 逐步减少武器装备数量，直到满足限制
4. 验证修改后的配置是否合理

### 6.3 预防措施

1. **建立检查机制**：在EntityTypeData宏中添加数量检查
2. **文档化限制**：在代码注释中说明32个限制
3. **工具化验证**：开发专门的工具来验证武器装备数量