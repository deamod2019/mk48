# 9级以上舰船和武器代码分析

## 1. Gerald R. Ford级航母 (11级)

### 基本信息
```rust
#[info(
    label = "Gerald R. Ford",
    link = "https://en.wikipedia.org/wiki/Gerald_R._Ford-class_aircraft_carrier"
)]
#[entity(Boat, Carrier, level = 11)]
#[size(length = 333, width = 40.8, draft = 12, mast = 76)]
#[props(speed = 15.434, stealth = 0.1)]
#[sensors(radar, sonar, visual)]
```

### 武器装备
```rust
#[armament(F35C, forward = 100, side = 10, angle = 0, count = 3, symmetrical, external)]
#[armament(E2D, forward = 50, side = 15, angle = 0, symmetrical, external)]
// 注释掉Rim116导弹以减少武器装备数量，避免超过32位限制
// #[armament(Rim116, forward = 80, side = 12, count = 4, symmetrical, vertical)]
#[armament(Essm, forward = 60, side = 14, count = 4, symmetrical, vertical)]
#[armament(Tomahawk, forward = -40, side = 16, angle = 30, count = 2, symmetrical, vertical)]
#[turret(_5InchMk45, forward = 90, side = 16, medium, azimuth_b = 30)]
#[turret(_5InchMk45, forward = -90, side = 16, angle = 180, medium, azimuth_b = 30)]
#[turret(Phalanx, forward = 70, side = -18, fast)]
#[exhaust(forward = 0, side = -20, symmetrical)]
#[exhaust(forward = -30, side = -20, symmetrical)]
```

## 2. 新增武器装备类型

### F-35C Lightning II战斗机
```rust
// F-35C Lightning II战斗机
#[info(
    label = "F-35C Lightning II",
    link = "https://en.wikipedia.org/wiki/Lockheed_Martin_F-35_Lightning_II"
)]
#[entity(Aircraft, Plane, level = 9)]
#[size(length = 15.47, width = 12.34)]
#[props(speed = 450, range = 2200000)]
#[sensors(radar, visual)]
#[armament(Amv, forward = -1, side = 0.5, angle = 0, count = 2, symmetrical)]
#[armament(Amv, forward = -1, side = -0.5, angle = 0, count = 2, symmetrical)]
```

### E-2D Hawkeye预警机
```rust
// E-2D Hawkeye预警机
#[info(
    label = "E-2D Hawkeye",
    link = "https://en.wikipedia.org/wiki/Northrop_Grumman_E-2_Hawkeye"
)]
#[entity(Aircraft, Plane, level = 7)]
#[size(length = 17.59, width = 24.56)]
#[props(speed = 250, range = 2000000)]
#[sensors(radar, visual)]
#[armament(Amv, forward = -1, side = 1, angle = 0, count = 2, symmetrical)]
#[armament(Amv, forward = -1, side = -1, angle = 0, count = 2, symmetrical)]
```

### AMRAAM导弹（用于舰载机）
```rust
// AMRAAM导弹（用于舰载机）
#[info(
    label = "AMRAAM",
    link = "https://en.wikipedia.org/wiki/AIM-120_AMRAAM"
)]
#[entity(Weapon, Missile, level = 7)]
#[size(length = 3.65, width = 0.63)]
#[props(speed = 1000, range = 120000)]
#[sensors(radar)]
```

### 5英寸Mk45舰炮
```rust
// 5英寸Mk45舰炮
#[info(
    label = "5-inch Mk45",
    link = "https://en.wikipedia.org/wiki/5-inch/54_caliber_gun"
)]
#[entity(Turret, Gun)]
#[size(length = 8.2, width = 3.1)]
#[offset(forward = 1.5)]
#[armament(_127X54MmR, forward = 2, angle = 0)]
```

### 127x54mm炮弹
```rust
// 127x54mm炮弹
#[info(label = "127 x 54 mmR")]
#[entity(Weapon, Shell)]
#[size(length = 0.54, width = 0.127)]
#[props(speed = 900, range = 25000)]
```

### MK15密集阵近防系统
```rust
// MK15密集阵近防系统
#[info(
    label = "Phalanx CIWS",
    link = "https://en.wikipedia.org/wiki/Phalanx_CIWS"
)]
#[entity(Turret, Gun)]
#[size(length = 4.5, width = 2.5)]
#[offset(forward = 0.5)]
#[armament(_20X102MmR, forward = 0, angle = 0, count = 10, hidden)]
```

### 20x102mm炮弹
```rust
// 20x102mm炮弹
#[info(label = "20 x 102 mmR")]
#[entity(Weapon, Shell)]
#[size(length = 0.102, width = 0.02)]
#[props(speed = 1050, range = 2000)]
```

### J-15舰载机
```rust
#[info(
    label = "J-15 Flying Shark",
    link = "https://en.wikipedia.org/wiki/Shenyang_J-15"
)]
#[entity(Aircraft, Plane, level = 10)]
#[size(length = 21.9, width = 14.7)]
#[props(speed = 340, range = 1500000)]
#[sensors(radar, visual)]
#[armament(Pl12, forward = -1.5, side = 1.6, symmetrical)]
#[armament(Moskit, forward = -2.5, side = -1.6, angle = -2.5, symmetrical)]
```

### MQ-25无人加油机
```rust
#[info(
    label = "MQ-25 Stingray",
    link = "https://en.wikipedia.org/wiki/Boeing_MQ-25_Stingray"
)]
#[entity(Aircraft, Plane, level = 10)]
#[size(length = 15.5, width = 19.5)]
#[props(speed = 210, range = 2200000)]
#[sensors(radar, visual)]
#[armament(Jagm, forward = -0.5, side = 1.4, symmetrical)]
```

## 3. 其他高级舰船

### Iowa级战列舰 (10级)
```rust
#[info(
    label = "Iowa",
    link = "https://en.wikipedia.org/wiki/Iowa-class_battleship"
)]
#[entity(Boat, Battleship, level = 10)]
#[size(length = 270.4, width = 32.74, draft = 12, mast = 38.9)]
#[props(speed = 16.977)]
#[sensors(radar, visual)]
#[armament(Tomahawk, forward = -13.45, side = 10.748, angle = -90, count = 2, symmetrical, hidden)]
#[armament(Tomahawk, forward = -17.08, side = 10.748, angle = -90, count = 2, symmetrical, hidden)]
#[armament(Tomahawk, forward = -41.02, side = 4.45, angle = 30, count = 2, symmetrical, hidden)]
#[armament(Tomahawk, forward = -46.9846, side = 4.45086, angle = 30, count = 2, symmetrical, hidden)]
#[armament(Seahawk, forward = -121, external)]
#[armament(Seahawk, forward = -109, side = -8, angle = -15, symmetrical, external)]
#[turret(Mark7, forward = 59.62, slow, azimuth_b = 20)]
#[turret(Mark7, forward = 38.25, slow, azimuth_b = 30)]
#[turret(Mark7, forward = -65.56, angle = 180, slow, azimuth_b = 30)]
#[exhaust(forward = -4.41)]
#[exhaust(forward = -30.58)]
```

### Kaga级航母 (10级)
```rust
#[info(
    label = "Kaga",
    link = "https://en.wikipedia.org/wiki/Clemenceau-class_aircraft_carrier"
)]
#[entity(Boat, Carrier, level = 10)]
#[size(length = 247.65, width = 32.5, draft = 9.48, mast = 61.5)]
#[props(speed = 14.4044)]
#[sensors(radar, visual)]
#[armament(Type96, forward = 54, external)]
#[armament(Type96, forward = 36, external)]
#[armament(Type96, forward = 18, external)]
#[armament(Type96, forward = 0, external)]
#[armament(Type96, forward = -18, external)]
#[armament(Type96, forward = -36, external)]
#[armament(Type96, forward = -54, external)]
#[armament(Type96, forward = -72, external)]
#[armament(Type96, forward = 45, side = 10, symmetrical, external)]
#[armament(Type96, forward = 27, side = 10, symmetrical, external)]
#[armament(Type96, forward = 9, side = 10, symmetrical, external)]
#[armament(Type96, forward = -9, side = 10, symmetrical, external)]
#[armament(Type96, forward = -27, side = 10, symmetrical, external)]
#[armament(Type96, forward = -45, side = 10, symmetrical, external)]
#[armament(Type96, forward = -63, side = 10, symmetrical, external)]
#[armament(Type96, forward = -81, side = 10, symmetrical, external)]
#[turret(_200Mm, forward = -37, side = -20, medium)]
#[turret(_200Mm, forward = -19.5, side = -20, medium)]
#[turret(_200Mm, forward = -37, side = 19, medium)]
#[turret(_200Mm, forward = -19.5, side = 19, medium)]
#[turret(_200Mm, forward = -5, side = 19, medium)]
#[turret(_200Mm, forward = 69.7, side = 16, medium)]
#[turret(_200Mm, forward = 70, side = -16.5, medium)]
#[turret(_200Mm, forward = 84.6, side = -15, medium)]
#[exhaust(forward = 35, side = -16)]
```

### Liaoning级航母 (9级)
```rust
#[info(
    label = "Liaoning",
    link = "https://en.wikipedia.org/wiki/Chinese_aircraft_carrier_Liaoning"
)]
#[entity(Boat, Carrier, level = 9)]
#[size(length = 304.5, width = 67, draft = 11, mast = 80)]
#[props(speed = 14.918)]
#[sensors(radar, visual)]
#[armament(J15, forward = -30, side = -3, angle = 6.3, count = 2, external)]
#[armament(J15, forward = -10, side = 15, angle = -15, count = 2, external)]
#[armament(J15, forward = 25, count = 2, side = 3, external)]
#[armament(J15, forward = -65, count = 2, side = 3, external)]
#[armament(J15, forward = -125, count = 2, side = 3, external)]
#[armament(J15, forward = -110, count = 2, side = -15, angle = 60, external)]
#[armament(Z18, forward = -80, side = 20, angle = 0, external)]
#[armament(Z18, forward = 30, side = 22.5, angle = 0, external)]
#[armament(Z18, forward = 40, side = -18, angle = 0, external)]
#[turret(Hq10, forward = 70, side = 18, medium)]
#[turret(Hq10, forward = 68, side = -21, medium)]
#[turret(Hq10, forward = -126, side = -26, medium)]
#[turret(Hq10, forward = -114, side = 24, medium)]
#[turret(Type730, forward = -135, side = -23, slow)]
#[turret(Type730, forward = -125, side = 23, slow)]
#[exhaust(forward = -44, side = -25)]
#[exhaust(forward = -48, side = -25)]
```

### Fujian级航母 (12级)
```rust
#[info(
    label = "Type 004 Fujian",
    link = "https://en.wikipedia.org/wiki/Type_003_aircraft_carrier"
)]
#[entity(Boat, Carrier, level = 12)]
#[size(length = 400.0, width = 76.0, draft = 10.0, mast = 80.0)]
#[props(speed = 30.8667, stealth = 0.5, damage = 3.72)]
#[sensors(radar, sonar, visual)]
#[armament(J15, forward = 68.0, side = 24.0, symmetrical, external)]
#[armament(J15, forward = 24.0, side = 26.0, symmetrical, external)]
#[armament(E2D, forward = -12.0, side = 28.0, symmetrical, external)]
#[armament(Ka25, forward = -95.0, side = -18.0, angle = 0.0, external)]
#[armament(Pl12, forward = 36.0, side = 12.0, count = 1, symmetrical, vertical)]
#[armament(Moskit, forward = -56.0, side = 14.0, angle = 25.0, symmetrical, hidden)]
#[turret(_5InchMk45, forward = 92.0, side = 18.0, medium, azimuth_b = 30)]
#[turret(Phalanx, forward = 62.0, side = -22.0, fast)]
#[exhaust(forward = 8.0, side = -28.0, symmetrical)]
#[exhaust(forward = -42.0, side = -28.0, symmetrical)]
```

### Enterprise级航母 (13级)
```rust
#[info(
    label = "USS Enterprise (CVN-80)",
    link = "https://en.wikipedia.org/wiki/USS_Enterprise_(CVN-80)"
)]
#[entity(Boat, Carrier, level = 13)]
#[size(length = 332.0, width = 78.0, draft = 11.0, mast = 76.0)]
#[props(speed = 15.9, stealth = 0.12)]
#[sensors(radar, sonar, visual)]
#[armament(F35C, forward = 104.0, side = 12.0, symmetrical, external)]
#[armament(F35C, forward = 52.0, side = 15.0, symmetrical, external)]
#[armament(Mq25, forward = 18.0, side = -20.0, symmetrical, external)]
#[armament(E2D, forward = -22.0, side = 22.0, symmetrical, external)]
#[armament(Essm, forward = 58.0, side = 16.0, count = 2, symmetrical, vertical)]
#[armament(Tomahawk, forward = -42.0, side = 18.0, count = 2, symmetrical, vertical)]
#[turret(_5InchMk45, forward = 94.0, side = -18.0, medium, azimuth_b = 30)]
#[turret(Phalanx, forward = 74.0, side = 24.0, fast)]
#[exhaust(forward = 6.0, side = -24.0, symmetrical)]
#[exhaust(forward = -32.0, side = -24.0, symmetrical)]
```

### Project 23000E级航母 (14级)
```rust
#[info(
    label = "Project 23000E Shtorm",
    link = "https://en.wikipedia.org/wiki/Project_23000E_Shtorm"
)]
#[entity(Boat, Carrier, level = 14)]
#[size(length = 330.0, width = 77.0, draft = 11.5, mast = 78.0)]
#[props(speed = 15.2, stealth = 0.05, torpedo_resistance = 0.1)]
#[sensors(radar, sonar, visual)]
#[armament(J15, forward = 70.0, side = -24.0, symmetrical, external)]
#[armament(J15, forward = 20.0, side = -22.0, symmetrical, external)]
#[armament(Ka25, forward = -102.0, side = 16.0, angle = 0.0, external)]
#[armament(Pl12, forward = 44.0, side = 10.0, count = 2, symmetrical, vertical)]
#[armament(Moskit, forward = -60.0, side = 20.0, angle = 18.0, symmetrical, hidden)]
#[armament(S300, forward = 28.0, side = -14.0, count = 2, symmetrical, vertical)]
#[turret(Phalanx, forward = 78.0, side = 22.0, fast)]
#[turret(_5InchMk45, forward = -88.0, side = -20.0, angle = 180.0, medium, azimuth_b = 30)]
#[exhaust(forward = 12.0, side = 26.0, symmetrical)]
#[exhaust(forward = -34.0, side = 26.0, symmetrical)]
```

### Aquila无人航母 (15级)
```rust
#[info(
    label = "Aquila Autonomous Carrier",
    link = "https://en.wikipedia.org/wiki/Unmanned_combat_air_vehicle"
)]
#[entity(Boat, Carrier, level = 15)]
#[size(length = 345.0, width = 84.0, draft = 11.8, mast = 85.0)]
#[props(speed = 16.0, stealth = 0.18, torpedo_resistance = 0.12)]
#[sensors(radar, sonar, visual)]
#[armament(Mq25, forward = 96.0, side = 18.0, symmetrical, external)]
#[armament(Mq25, forward = 48.0, side = -18.0, symmetrical, external)]
#[armament(F35C, forward = 20.0, side = 24.0, symmetrical, external)]
#[armament(E2D, forward = -24.0, side = 26.0, symmetrical, external)]
#[armament(Essm, forward = 62.0, side = 20.0, count = 2, symmetrical, vertical)]
#[armament(Jagm, forward = -44.0, side = 14.0, count = 2, symmetrical, vertical)]
#[turret(Phalanx, forward = 82.0, side = -24.0, fast)]
#[turret(_5InchMk45, forward = -92.0, side = 22.0, angle = 180.0, medium, azimuth_b = 30)]
#[exhaust(forward = 14.0, side = -30.0, symmetrical)]
#[exhaust(forward = -38.0, side = -30.0, symmetrical)]
```

### Yamato级战列舰 (9级)
```rust
#[info(
    label = "Yamato",
    link = "https://en.wikipedia.org/wiki/Japanese_battleship_Yamato"
)]
#[entity(Boat, Battleship, level = 9)]
#[size(length = 263, width = 40.0664, draft = 11, mast = 43.46)]
#[props(speed = 13.89, torpedo_resistance = 0.2)]
#[sensors(radar, visual)]
#[armament(E4N, forward = -115.239, side = 9.9026, angle = 174, symmetrical, external)]
#[armament(E4N, forward = -100.891, side = 11.1675, angle = 186.81, symmetrical, external)]
#[turret(_45Type94, forward = 51.655, slow, azimuth_b = 30)]
#[turret(_45Type94, forward = 29.2646, slow, azimuth_b = 40)]
#[turret(_45Type94, forward = -64.996, angle = 180, slow, azimuth_b = 40)]
#[exhaust(forward = -24.7)]
```

### Kirov级巡洋舰 (9级)
```rust
#[info(
    label = "Kirov",
    link = "https://en.wikipedia.org/wiki/Kirov-class_battlecruiser"
)]
#[entity(Boat, Cruiser, level = 9)]
#[size(length = 252, width = 28.793, draft = 9.1, mast = 49.71)]
#[props(speed = 16.46223)]
#[sensors(radar, sonar, visual)]
#[armament(Set65, forward = -50.5471, side = 10, angle = 90, symmetrical)]
#[armament(Set65, forward = -51.0471, side = 10, angle = 90, symmetrical)]
#[armament(Set65, forward = -51.5471, side = 10, angle = 90, symmetrical)]
#[armament(Set65, forward = -52.0471, side = 10, angle = 90, symmetrical)]
#[armament(P700, forward = 41, side = 3.5, count = 4, symmetrical, hidden)]
#[armament(S300, forward = 61.2, side = 4.7, count = 3, symmetrical, vertical)]
#[armament(Ka25, forward = -112.4, external)]
#[turret(Ak130, forward = -66.6097, angle = 180, medium, azimuth_b = 30)]
#[turret(Ak130, forward = -79.1108, angle = 180, medium, azimuth_b = 20)]
#[exhaust(forward = -19)]
```

## 4. 高级武器系统

### PL-12空空导弹 (11级)
```rust
#[info(label = "PL-12", link = "https://en.wikipedia.org/wiki/PL-12")]
#[entity(Weapon, Sam, level = 11)]
#[size(length = 2.5, width = 0.5)]
#[props(speed = 1372, range = 50000)]
#[sensors(radar)]
```

### JAGM导弹 (15级)
```rust
#[info(label = "AGM-179 JAGM", link = "https://en.wikipedia.org/wiki/AGM-179_JAGM")]
#[entity(Weapon, Missile, level = 15)]
#[size(length = 1.8, width = 0.18)]
#[props(speed = 1000, range = 8000)]
#[sensors(radar)]
```

### Moskit反舰导弹 (9级)
```rust
#[info(label = "P-270 Moskit", link = "https://en.wikipedia.org/wiki/P-270_Moskit")]
#[entity(Weapon, Missile, level = 9)]
#[size(length = 9.745, width = 0.8)]
#[props(speed = 1027.778, range = 130000)]
#[sensors(radar)]
```
