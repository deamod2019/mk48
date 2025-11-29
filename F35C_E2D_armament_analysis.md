# F35C和E2D武器装备数量分析

## F35C Lightning II 战斗机

### 武器装备定义
```rust
#[armament(Amv, forward = -1, side = 0.5, angle = 0, count = 2, symmetrical)]
#[armament(Amv, forward = -1, side = -0.5, angle = 0, count = 2, symmetrical)]
```

### 分析
1. 第一个armament定义：
   - 基础数量：count = 2
   - 对称分布：symmetrical（意味着在两侧各2个）
   - 实际数量：2 × 2 = 4个

2. 第二个armament定义：
   - 基础数量：count = 2
   - 对称分布：symmetrical（意味着在两侧各2个）
   - 实际数量：2 × 2 = 4个

### 总计
F35C总武器装备数量：4 + 4 = 8个

## E-2D Hawkeye 预警机

### 武器装备定义
```rust
#[armament(Amv, forward = -1, side = 1, angle = 0, count = 2, symmetrical)]
#[armament(Amv, forward = -1, side = -1, angle = 0, count = 2, symmetrical)]
```

### 分析
1. 第一个armament定义：
   - 基础数量：count = 2
   - 对称分布：symmetrical（意味着在两侧各2个）
   - 实际数量：2 × 2 = 4个

2. 第二个armament定义：
   - 基础数量：count = 2
   - 对称分布：symmetrical（意味着在两侧各2个）
   - 实际数量：2 × 2 = 4个

### 总计
E2D总武器装备数量：4 + 4 = 8个

## 结论
- F35C Lightning II战斗机：8个武器装备
- E-2D Hawkeye预警机：8个武器装备