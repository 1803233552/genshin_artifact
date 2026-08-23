---
name: create-weapon
description: 'Create new weapon implementations and weapon buffs in the mona_core Rust backend. Use when: adding new weapons (self-effect), creating weapon team buffs (buff system), configuring weapon passive effects with refine scaling. Keywords: 新建武器, WeaponName, WeaponEffect, WeaponConfig, WeaponTrait, weapon buff, 精炼, refine, 武器被动, team buff, rate, rate2.'
argument-hint: 'Weapon name + type + effects, e.g. "Golden Frostbound Oath 5-star Bow DEF% + Geo DMG + MoonCrystallize bonus self+team"'
---

# 在 mona_core 中创建新武器

添加新武器的自身效果（WeaponEffect）和队伍 buff（buff 系统），使武器正确影响伤害计算。

## 概念区分：自身效果 vs 队伍 buff

| 类型 | 实现位置 | 生效对象 | 触发条件 |
|------|---------|---------|---------|
| **自身效果** | `weapon/weapons/{type}/{name}.rs` | 装备者自身 | 自动应用 |
| **队伍 buff** | `buffs/buffs/weapon/{type}/{name}.rs` | 队伍中其他角色 | 用户在 buff 面板手动添加 |

**何时需要队伍 buff**：武器被动说明中含有"队伍中""附近角色""队伍成员"等措辞。

---

## 文件位置

```
mona_core/src/weapon/
├── weapon_name.rs          ← 1. 武器名枚举
├── weapon_config.rs        ← 2. 武器配置枚举
├── weapon_sub_stat.rs      ← 武器副属性族
├── weapon_base_atk.rs      ← 武器基础攻击力族
└── weapons/
    ├── bows/
    │   ├── mod.rs           ← 3. 弓模块注册
    │   └── {name}.rs        ← 4. 武器实现
    ├── catalysts/
    ├── claymores/
    ├── polearms/
    └── swords/

mona_core/src/buffs/          （队伍 buff 部分）
├── buff_name.rs              ← 5. buff 名枚举
├── buff_config.rs            ← 6. buff 配置枚举
└── buffs/weapon/
    ├── mod.rs                ← 7. 武器 buff 总注册
    ├── bow/
    │   ├── mod.rs            ← 8. 弓 buff 模块
    │   └── {name}.rs         ← 9. 弓武器 buff 实现
    ├── catalyst/
    ├── claymore/
    ├── polearm/
    └── sword/
```

---

## Part A：创建武器自身效果

### 步骤 A1：注册武器名

文件：`mona_core/src/weapon/weapon_name.rs`

```rust
pub enum WeaponName {
    // ...
    GoldenFrostboundOath,  // ← 新增
}
```

同文件中需在多个 match 中添加分支（`get_static_data`、`get_effect`、`get_weapon_type` 等）。

### 步骤 A2：注册武器配置

文件：`mona_core/src/weapon/weapon_config.rs`

```rust
pub enum WeaponConfig {
    // ...
    GoldenFrostboundOath {
        #[serde(default)] rate: f64,     // 自身效果触发比例
        #[serde(default)] rate2: f64,    // 队伍效果触发比例（自用）
    },
}
```

**常用字段模式**：
- `rate: f64`：效果触发概率（0.0~1.0）
- `rate2: f64`：第二段效果触发概率
- 无配置：使用 `NoConfig`

### 步骤 A3：创建武器实现文件

文件：`mona_core/src/weapon/weapons/{type}/{snake_name}.rs`

```rust
use crate::attribute::{Attribute, AttributeName, AttributeCommon};
use crate::character::character_common_data::CharacterCommonData;
use crate::common::i18n::locale;
use crate::common::item_config_type::{ItemConfig, ItemConfigType};
use crate::common::WeaponType;
use crate::weapon::{WeaponConfig, WeaponName, WeaponStaticData, WeaponTrait};
use crate::weapon::weapon_base_atk::WeaponBaseATKFamily;
use crate::weapon::weapon_effect::WeaponEffect;
use crate::weapon::weapon_static_data::WeaponStaticData;
use crate::weapon::weapon_sub_stat::WeaponSubStatFamily;

// ---- 1. 效果结构体 ----
pub struct GoldenFrostboundOathEffect {
    pub rate: f64,
    pub rate2: f64,
}

impl<A: Attribute> WeaponEffect<A> for GoldenFrostboundOathEffect {
    fn apply(&self, data: &WeaponCommonData, attribute: &mut A) {
        let refine = data.refine as f64;

        // 始终生效的效果（如 DEF%）
        let def_bonus = 0.12 + 0.04 * refine;  // R1=16%, R2=20%, ..., R5=32%
        attribute.add_def_percentage("武器被动", def_bonus);

        // 条件效果（用 rate 控制）
        if self.rate > 0.0 {
            let geo_bonus = (0.30 + 0.10 * refine) * self.rate;
            attribute.set_value_by(AttributeName::BonusGeo, "武器被动", geo_bonus);
        }

        // 第二段条件效果（队伍增益自用部分）
        if self.rate2 > 0.0 {
            let team_geo = (0.15 + 0.05 * refine) * self.rate2;
            attribute.set_value_by(AttributeName::BonusGeo, "武器被动(队伍)", team_geo);
        }
    }
}

// ---- 2. 武器 Trait 实现 ----
pub struct GoldenFrostboundOath;

impl WeaponTrait for GoldenFrostboundOath {
    const META_DATA: WeaponStaticData = WeaponStaticData {
        name: WeaponName::GoldenFrostboundOath,
        internal_name: "GoldenFrostboundOath",
        weapon_type: WeaponType::Bow,
        weapon_sub_stat: Some(WeaponSubStatFamily::CriticalDamage192),
        weapon_base: WeaponBaseATKFamily::ATK542,
        star: 5,
        #[cfg(not(target_family = "wasm"))]
        name_locale: locale!(zh_cn: "霜结的誓金枝", en: "Golden Frostbound Oath"),
        #[cfg(not(target_family = "wasm"))]
        effect: Some(locale!(
            zh_cn: "防御力提升16%/20%/24%/28%/32%...",
            en: "DEF increased by 16%/20%/24%/28%/32%...",
        )),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG_DATA: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "rate",
            title: locale!(zh_cn: "被动效果应用比例", en: "Passive Effect Rate"),
            config: ItemConfigType::Float { min: 0.0, max: 1.0, default: 1.0 }
        },
        ItemConfig {
            name: "rate2",
            title: locale!(zh_cn: "被动2效果应用比例（队伍加成）", en: "Passive 2 Rate (Team Buff)"),
            config: ItemConfigType::Float { min: 0.0, max: 1.0, default: 0.0 }
        }
    ]);

    fn get_effect<A: Attribute>(_character: &CharacterCommonData, config: &WeaponConfig) -> Option<Box<dyn WeaponEffect<A>>> {
        let (rate, rate2) = match *config {
            WeaponConfig::GoldenFrostboundOath { rate, rate2 } => (rate, rate2),
            _ => (0.0, 0.0)
        };
        Some(Box::new(GoldenFrostboundOathEffect { rate, rate2 }))
    }
}
```

### 步骤 A4：注册到模块

文件：`mona_core/src/weapon/weapons/{type}/mod.rs`

```rust
pub mod golden_frostbound_oath;
pub use golden_frostbound_oath::GoldenFrostboundOath;
```

---

## Part B：创建武器队伍 Buff

当武器被动包含队伍加成时，需在 buff 系统中创建对应 buff，使用户可为其他角色手动添加效果。

### 步骤 B1：注册 BuffName

文件：`mona_core/src/buffs/buff_name.rs`

```rust
// weapon section
StarcallersWatch,
GoldenFrostboundOath,     // ← 新增
WanderingEvenstar,        // ← 新增
```

**命名规则**：`BuffName::Xxx` → 对应 struct **`BuffXxx`**（由 `BuffData` derive 宏自动生成映射）

### 步骤 B2：注册 BuffConfig

文件：`mona_core/src/buffs/buff_config.rs`

```rust
// 武器 buff 配置
GoldenFrostboundOath { refine: usize, rate: f64 },
WanderingEvenstar { refine: usize, em: f64 },
CranesEchoingCall { refine: usize, rate: f64 },
```

**常见配置模式**：
| 效果类型 | 配置字段 | 示例 |
|---------|---------|------|
| 固定数值按精炼 | `refine: usize, rate: f64` | 霜结的誓金枝 |
| 基于装备者属性 | `refine: usize, em: f64` | 玛海菈的水色 |
| 简单开关 | `refine: usize` | 千夜浮梦 |

### 步骤 B3：创建 Buff 实现文件

文件：`mona_core/src/buffs/buffs/weapon/{type}/{snake_name}.rs`

**模板 1：基于精炼的固定效果**

```rust
use crate::attribute::{Attribute, AttributeName};
use crate::buffs::{Buff, BuffConfig};
use crate::buffs::buff::BuffMeta;
use crate::buffs::buff_meta::{BuffFrom, BuffGenre, BuffImage, BuffMetaData};
use crate::buffs::buff_name::BuffName;
use crate::common::i18n::locale;
use crate::common::item_config_type::{ItemConfig, ItemConfigType};
use crate::enemies::Enemy;
use crate::weapon::WeaponName;

pub struct BuffGoldenFrostboundOath {
    pub refine: usize,
    pub rate: f64,
}

impl<A: Attribute> Buff<A> for BuffGoldenFrostboundOath {
    fn change_attribute(&self, attribute: &mut A) {
        let refine = self.refine as f64;
        // R1=20%, R2=25%, R3=30%, R4=35%, R5=40%
        let geo_bonus = (0.15 + 0.05 * refine) * self.rate;
        attribute.set_value_by(AttributeName::BonusGeo, "BUFF: 霜结的誓金枝", geo_bonus);

        let mooncrystallize_bonus = (0.15 + 0.05 * refine) * self.rate;
        attribute.set_value_by(AttributeName::EnhanceMoonCrystallize, "BUFF: 霜结的誓金枝", mooncrystallize_bonus);
    }
}

impl BuffMeta for BuffGoldenFrostboundOath {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::GoldenFrostboundOath,
        name_locale: locale!(
            zh_cn: "霜结的誓金枝-「月笼」",
            en: "Golden Frostbound Oath - Mooncage",
        ),
        image: BuffImage::Weapon(WeaponName::GoldenFrostboundOath),
        genre: BuffGenre::Weapon,
        description: Some(locale!(
            zh_cn: "附近存在月笼时，队伍附近角色岩元素伤害加成+20/25/30/35/40%...",
            en: "When Mooncage nearby, party members gain Geo DMG +20/25/30/35/40%...",
        )),
        from: BuffFrom::Weapon(WeaponName::GoldenFrostboundOath),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig::REFINE,
        ItemConfig {
            name: "rate",
            title: locale!(zh_cn: "效果比例", en: "Effect Rate"),
            config: ItemConfigType::Float { min: 0.0, max: 1.0, default: 1.0 }
        }
    ]);

    fn create<A: Attribute>(b: &BuffConfig) -> Box<dyn Buff<A>> {
        let (refine, rate) = match *b {
            BuffConfig::GoldenFrostboundOath { refine, rate } => (refine, rate),
            _ => (1, 0.0)
        };
        Box::new(BuffGoldenFrostboundOath { refine, rate })
    }
}
```

**模板 2：基于装备者属性的效果（如 EM→ATK）**

```rust
pub struct BuffWanderingEvenstar {
    pub refine: usize,
    pub em: f64,       // 装备者的元素精通
}

impl<A: Attribute> Buff<A> for BuffWanderingEvenstar {
    fn change_attribute(&self, attribute: &mut A) {
        // 队伍增益 = 自身增益的30%
        // 自身增益 = EM × (24%/30%/36%/42%/48%)
        let value = (0.06 * self.refine as f64 + 0.18) * self.em * 0.3;
        attribute.set_value_by(AttributeName::ATKFixed, "BUFF: 流浪的晚星", value);
    }
}
```

### 步骤 B4：注册到模块

**4a. 武器类型 mod.rs**

文件：`mona_core/src/buffs/buffs/weapon/{type}/mod.rs`

```rust
pub mod golden_frostbound_oath;  // ← 新增
```

**4b. 武器 buff 总 mod.rs**

文件：`mona_core/src/buffs/buffs/weapon/mod.rs`

```rust
pub use bow::golden_frostbound_oath::BuffGoldenFrostboundOath;  // ← 新增
```

⚠️ **关键**：必须在上级 mod.rs 中 `pub use` 导出，否则 `BuffData` 宏无法找到 struct 定义。

---

## 精炼缩放公式速查

| 精炼数值 | 公式模式 | R1→R5 | 例子 |
|---------|---------|--------|------|
| 16/20/24/28/32% | `0.12 + 0.04 * r` | r=1~5 | DEF% |
| 20/25/30/35/40% | `0.15 + 0.05 * r` | r=1~5 | 队伍增伤 |
| 40/50/60/70/80% | `0.30 + 0.10 * r` | r=1~5 | 自身增伤 |
| 24/30/36/42/48% | `0.18 + 0.06 * r` | r=1~5 | EM转ATK (MakhairaAquamarine) |
| 28/41/54/67/80% | `0.15 + 0.13 * r` | r=1~5 | 下落增伤 (CranesEchoingCall) |

**通用公式**：`base + increment * refine`，其中 R1 时 refine=1。

---

## 属性方法速查

| 方法 | 效果 | 来源 |
|------|------|------|
| `attribute.set_value_by(AttributeName::BonusGeo, "src", val)` | 设置岩元素增伤 | 增伤类 |
| `attribute.set_value_by(AttributeName::ATKFixed, "src", val)` | 固定攻击力 | 攻击力类 |
| `attribute.set_value_by(AttributeName::EnhanceMoonCrystallize, "src", val)` | 月结晶增伤 | 月结晶类 |
| `attribute.set_value_by(AttributeName::BonusPlungingAttack, "src", val)` | 下落攻击增伤 | 技能增伤类 |
| `attribute.add_def_percentage("src", val)` | DEF% 加成 | `AttributeCommon` trait |
| `attribute.add_atk_percentage("src", val)` | ATK% 加成 | `AttributeCommon` trait |

**注意**：`add_def_percentage` 等来自 `AttributeCommon` trait，需要 `use crate::attribute::AttributeCommon;`。

---

## 验证

```bash
npm run gen_meta    # 生成元数据
npm run build:wasm  # 完整编译
```

---

## 常见错误与排查

### 错误 1：`could not find BuffXxx in buffs`

**原因**：`BuffData` derive 宏在 `buffs/buffs/weapon/mod.rs`（或上级）中找不到对应 struct。

**解决**：确保在 `buffs/buffs/weapon/mod.rs` 中有 `pub use {type}::{name}::BuffXxx;`

### 错误 2：精炼公式 R1=0 而非期望值

**原因**：公式中用了 `(refine - 1)` 但 refine=1 时结果为 0。

**解决**：统一使用 `base + increment * refine` 模式（R1 时 refine=1 已包含在 base 中）。例如 R1=20%：`0.15 + 0.05 * 1 = 0.20`。

### 错误 3：武器效果与 buff 效果重复

**设计原则**：
- 武器文件中的效果作用于**装备者自身**
- 如果被动有"队伍加成"部分，装备者自用部分放在 `rate2` 控制的分支
- 队伍中其他角色通过 buff 面板添加同名 buff
- 这两个效果**不会自动叠加**，用户需要分别配置

### 错误 4：`WeaponConfig` 匹配失败

**原因**：`match *config` 中的字段列表与 `WeaponConfig` 枚举定义不匹配。

**解决**：确保 get_effect 中的 match 模式与 weapon_config.rs 中的定义完全一致（包括字段名和数量）。
