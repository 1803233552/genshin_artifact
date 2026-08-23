---
name: create-buff
description: 'Create new buffs in the mona_core Rust backend buff system. Use when: adding new character/weapon/artifact/common buffs, registering buff effects in the UI, implementing buffs that add ATK/bonus/EM/crit/resistance reduction/independent multiplier. Keywords: 新建buff, 武器buff, 角色buff, BuffName, BuffConfig, BuffMeta, 加成, 伤害提升, set_value_by.'
argument-hint: 'Buff source and effect, e.g. "weapon StarcallersWatch damage bonus 28% at R1 scaling to 56% at R5"'
---

# 在 mona_core 中创建新 Buff

为角色/武器/圣遗物/通用效果添加新的 buff，使其出现在 UI 的「加成」面板中并正确影响伤害计算。

## 文件位置

```
mona_core/src/buffs/
├── buff_name.rs         ← 1. 枚举注册
├── buff_config.rs       ← 2. 配置枚举注册
└── buffs/
    ├── common/          ← 通用 buff（如自定义数值）
    ├── character/{name}.rs  ← 角色 buff
    ├── weapon/
    │   ├── catalyst/    ← 法器武器 buff
    │   ├── sword/
    │   ├── claymore/
    │   ├── bow/
    │   ├── polearm/
    │   └── mod.rs       ← 武器 buff 的 pub use
    ├── artifact/{name}.rs   ← 圣遗物套装 buff
    └── mod.rs
```

---

## 步骤 1：在 `BuffName` 枚举中注册名称

文件：`mona_core/src/buffs/buff_name.rs`

**重要命名规则**：枚举变体名称必须和 buff 实现 struct 名称挂钩。  
derive 宏 `BuffData` 会自动从变体名生成 `Buff{VariantName}`，因此：

- `BuffName::StarcallersWatch` → 对应 struct **`BuffStarcallersWatch`**
- `BuffName::BennettQ` → 对应 struct **`BuffBennettQ`**
- `BuffName::VentiSongOfTime` → 对应 struct **`BuffVentiSongOfTime`**

在对应类别区域中添加（注意分区注释）：

```rust
// weapon
FreedomSworn,
SomeExistingWeapon,
StarcallersWatch,   // ← 新增（名称与 struct 名 Buff{XX} 对应）
```

⚠️ **关键提醒**：添加枚举变体后，**必须先完成步骤3和步骤4**（创建实现文件并导出到 mod.rs），否则编译会报错 `could not find BuffXXX in buffs`。

---

## 步骤 2：在 `BuffConfig` 枚举中注册配置

文件：`mona_core/src/buffs/buff_config.rs`

添加带参数的枚举变体（若无配置参数写 `NoConfig` 不需要新增，但建议都加）：

```rust
// 武器示例（精炼+比例）
StarcallersWatch { refine: usize, rate: f64 },

// 角色示例（带等级/命座/属性参数）
BennettQ { base_atk: f64, c1: bool, skill3: usize },

// 无参数示例
MavuikaC6,
```

---

## 步骤 3：创建 Buff 实现文件

### 3a. 文件位置

| Buff 来源 | 文件路径 |
|-----------|---------|
| 角色 | `mona_core/src/buffs/buffs/character/{character_snake_case}.rs` |
| 武器-法器 | `mona_core/src/buffs/buffs/weapon/catalyst/{weapon_snake_case}.rs` |
| 武器-单手剑 | `mona_core/src/buffs/buffs/weapon/sword/{weapon_snake_case}.rs` |
| 圣遗物 | `mona_core/src/buffs/buffs/artifact/{set_snake_case}.rs` |
| 通用 | `mona_core/src/buffs/buffs/common/{effect_name}.rs` |

### 3b. 标准模板

```rust
use crate::attribute::{Attribute, AttributeCommon, AttributeName};
use crate::buffs::{Buff, BuffConfig};
use crate::buffs::buff::BuffMeta;
use crate::buffs::buff_meta::{BuffFrom, BuffGenre, BuffImage, BuffMetaData};
use crate::buffs::buff_name::BuffName;
use crate::common::i18n::locale;
use crate::common::item_config_type::{ItemConfig, ItemConfigType};
use crate::weapon::WeaponName; // 武器buff需要；角色buff改为 CharacterName；圣遗物buff改为 ArtifactSetName

// --- 1. 存储运行时参数的 struct ---
pub struct BuffStarcallersWatch {
    pub refine: usize,
    pub rate: f64,
}

// --- 2. 实现 Buff trait：修改属性 ---
impl<A: Attribute> Buff<A> for BuffStarcallersWatch {
    fn change_attribute(&self, attribute: &mut A) {
        let refine = self.refine as f64;
        let bonus = 0.07 * refine + 0.21; // R1=28%, R2=35%, ... R5=56%
        attribute.set_value_by(AttributeName::BonusBase, "buff「祭星者之望」", bonus * self.rate);
    }
}

// --- 3. 实现 BuffMeta trait：元数据 + 配置 + 工厂方法 ---
impl BuffMeta for BuffStarcallersWatch {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::StarcallersWatch,
        name_locale: locale!(
            zh_cn: "祭星者之望-「照夜之镜」",
            en: "Starcaller's Watch - Mirror of Night",
        ),
        image: BuffImage::Weapon(WeaponName::StarcallersWatch),  // 武器图标
        genre: BuffGenre::Weapon,
        description: Some(locale!(
            zh_cn: "效果描述...",
            en: "Effect description...",
        )),
        from: BuffFrom::Weapon(WeaponName::StarcallersWatch),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig::REFINE,   // 精炼等级（常量快捷方式，见下方）
        ItemConfig {
            name: "rate",
            title: locale!(zh_cn: "效果比例", en: "Effect Rate"),
            config: ItemConfigType::Float { min: 0.0, max: 1.0, default: 1.0 }
        }
    ]);

    fn create<A: Attribute>(b: &BuffConfig) -> Box<dyn Buff<A>> {
        let (refine, rate) = match *b {
            BuffConfig::StarcallersWatch { refine, rate } => (refine, rate),
            _ => (1, 1.0)
        };
        Box::new(BuffStarcallersWatch { refine, rate })
    }
}
```

### 3c. `change_attribute` vs `change_enemy`

| 需要修改 | 使用的方法 |
|---------|-----------|
| 角色属性（攻击力/伤害%/暴击等） | `fn change_attribute(&self, attribute: &mut A)` |
| 敌人属性（抗性/防御等） | `fn change_enemy(&self, enemy: &mut Enemy)` |
| 两者都要 | 都实现 |

---

## 步骤 4：注册到模块 ⚠️ **必须完成此步骤才能编译通过**

**4a. 将新文件加入 `mod.rs`（所在目录）**

例如 `mona_core/src/buffs/buffs/weapon/catalyst/mod.rs`：

```rust
pub mod thrilling_tales_of_dragon_slayers;
pub mod hakushin_ring;
pub mod nightweavers_looking_glass;
pub mod starcallers_watch;   // ← 新增
```

**4b. 在上级 mod.rs 中 `pub use` 导出结构体**

这是**最容易遗漏的关键步骤**！必须将 `BuffXXX` 结构体导出到公共作用域。

| Buff 类型 | 导出位置 | 示例 |
|----------|---------|------|
| 角色 buff | `mona_core/src/buffs/buffs/character/mod.rs` | `pub use venti::{BuffVentiC2, BuffVentiC6, BuffVentiSongOfTime};` |
| 武器 buff | `mona_core/src/buffs/buffs/weapon/mod.rs` | `pub use catalyst::starcallers_watch::BuffStarcallersWatch;` |
| 圣遗物 buff | `mona_core/src/buffs/buffs/artifact/mod.rs` | `pub use gladiators_finale::BuffGladiatorsFinale2;` |

**角色 buff 完整示例**（`character/mod.rs`）：

```rust
// 在文件顶部的 pub use 区域添加
pub use venti::{BuffVentiC2, BuffVentiC6, BuffVentiSongOfTime};  // ← 新增 BuffVentiSongOfTime

// 在文件底部的 pub mod 区域（通常已存在，无需修改）
pub mod venti;
```

---

## 步骤 5：验证编译并更新元数据

```bash
# 先编译 WASM（会触发完整的 Rust 编译检查）
npm run build:wasm

# 编译成功后生成元数据
npm run gen_meta
```

成功输出示例：
```
Finished `release` profile [optimized] target(s) in 38s
✓ Character metadata extracted successfully
```

---

## 常见错误排查

### 错误 1：`could not find BuffXXX in buffs`

```
error[E0433]: failed to resolve: could not find `BuffVentiSongOfTime` in `buffs`
 --> mona_core/src/buffs/buff_name.rs:9:10
```

**原因**：在 `BuffName` 枚举中添加了变体，但忘记在 `mod.rs` 中导出对应的结构体。

**解决方案**：
1. 检查是否创建了实现文件（如 `venti.rs`）
2. 检查是否在 `character/mod.rs` 中添加了 `pub use venti::BuffVentiSongOfTime;`
3. 确保结构体名称与枚举变体名称匹配（`BuffName::VentiSongOfTime` → `BuffVentiSongOfTime`）

### 错误 2：`no variant named XXX`

```
error: no variant named `VentiSongOfTime` found for enum `BuffConfig`
```

**原因**：在 `create` 方法中使用了 `BuffConfig::VentiSongOfTime`，但忘记在 `buff_config.rs` 中添加对应变体。

**解决方案**：在 `mona_core/src/buffs/buff_config.rs` 中添加配置枚举变体。

### 错误 3：参数不匹配

```
error: this pattern has 1 field, but the corresponding variant has 0 fields
```

**原因**：`BuffConfig` 枚举定义的参数与 `create` 方法中的模式匹配不一致。

**解决方案**：确保三处一致：
1. `buff_config.rs` 中的枚举定义：`VentiSongOfTime { rate: f64 }`
2. `create` 方法的匹配：`BuffConfig::VentiSongOfTime { rate } => rate`
3. 结构体字段：`pub struct BuffVentiSongOfTime { pub rate: f64 }`

---

## 标准化检查清单

创建新 buff 时，按顺序检查以下项目：

- [ ] 步骤 1：在 `buff_name.rs` 中添加枚举变体
- [ ] 步骤 2：在 `buff_config.rs` 中添加配置枚举（参数要匹配）
- [ ] 步骤 3：创建实现文件（struct + Buff trait + BuffMeta trait）
- [ ] 步骤 4a：在所在目录的 `mod.rs` 中添加 `pub mod xxx;`
- [ ] 步骤 4b：在上级 `mod.rs` 中添加 `pub use xxx::Xxx;` ⚠️ **最容易遗漏**
- [ ] 步骤 5：运行 `npm run build:wasm` 验证编译
- [ ] 步骤 6：运行 `npm run gen_meta` 生成元数据

---

## 常用 `AttributeName` 速查

| AttributeName | 含义 |
|--------------|------|
| `BonusBase` | 全伤害加成% |
| `BonusNormalAttack` | 普通攻击伤害% |
| `BonusChargedAttack` | 重击伤害% |
| `BonusElementalSkill` | 元素战技伤害% |
| `BonusElementalBurst` | 元素爆发伤害% |
| `BonusElectro` / `BonusPyro` / ... | 对应元素伤害% |
| `BonusPhysical` | 物理伤害% |
| `ATKFixed` | 攻击力固定值 |
| `ATKPercentage` | 由攻击力%换算后的绝对攻击力贡献节点；不要直接写入原始比例 |
| `HPFixed` / `HPPercentage` | 固定生命值 / 由生命值%换算后的绝对贡献节点 |
| `DEFFixed` / `DEFPercentage` | 固定防御力 / 由防御力%换算后的绝对贡献节点 |
| `ElementalMastery` | 元素精通 |
| `CriticalBase` | 暴击率 |
| `CriticalDamageBase` | 暴击伤害 |
| `IndependentDamageMultiplier` | 造成原本伤害%（独立乘区，见注意） |
| `MoonReactionDamageMultiplier` | 月曜反应-造成原本伤害% |
| `DefMinus` | 减防 |
| `ResMinusBase` | 全抗减 |
| `ResMinusElectro` / `ResMinusPyro` / ... | 对应元素抗性减 |

---

## 常用 `ItemConfig` 常量快捷方式

```rust
ItemConfig::REFINE     // 精炼等级 1~5，IntInput
ItemConfig::RATE01     // 触发概率 0.0~1.0，Float（name="rate"）
ItemConfig::STACK03    // 叠层 0~3，Float（name="stack"）
ItemConfig::STACK05    // 叠层 0~5，Float
ItemConfig::BUFFV1P    // 百分比数值输入（name="p"），FloatPercentageInput
ItemConfig::BUFFV1     // 固定数值输入（name="value"），FloatInput
```

---

## 常用 `ItemConfigType` 配置类型

```rust
// 浮点数滑条（有界）
ItemConfigType::Float { min: 0.0, max: 1.0, default: 1.0 }

// 浮点数自由输入（无界，适合攻击力、精通等面板值）
ItemConfigType::FloatInput { default: 800.0 }

// 百分比输入（显示为%，如输入 150 表示 150%）
ItemConfigType::FloatPercentageInput { default: 0.0 }

// 整数输入（适合精炼等级、技能等级、命座）
ItemConfigType::IntInput { min: 1, max: 5, default: 1 }

// 整数下拉选择
ItemConfigType::Int { min: 1, max: 5, default: 1 }

// 布尔开关
ItemConfigType::Bool { default: true }
```

---

## `BuffImage` 图标来源

```rust
BuffImage::Avatar(CharacterName::Bennett)   // 角色头像
BuffImage::Weapon(WeaponName::StarcallersWatch)  // 武器图片
BuffImage::Artifact(ArtifactSetName::NoblesseOblige)  // 圣遗物套装
BuffImage::Misc("sword")   // 通用图标字符串
```

---

## `BuffGenre` / `BuffFrom` 来源类型

```rust
// genre（决定 UI 分类显示）
BuffGenre::Common
BuffGenre::Character
BuffGenre::Weapon
BuffGenre::Artifact
BuffGenre::Resonance

// from（决定图标和关联来源）
BuffFrom::Character(CharacterName::Bennett)
BuffFrom::Weapon(WeaponName::StarcallersWatch)
BuffFrom::Artifact(ArtifactSetName::NoblesseOblige)
BuffFrom::Common
BuffFrom::Resonance
```

---

## 精炼公式参考

游戏中武器精炼公式通常是线性的，精炼1到5对应：

| 效果 | 公式 | R1 | R2 | R3 | R4 | R5 |
|------|------|----|----|----|----|-----|
| 28%~56% | `0.07 * r + 0.21` | 28% | 35% | 42% | 49% | 56% |
| 24%~48% | `0.06 * r + 0.18` | 24% | 30% | 36% | 42% | 48% |
| 20%~40% | `0.05 * r + 0.15` | 20% | 25% | 30% | 35% | 40% |
| 16%~32% | `0.04 * r + 0.12` | 16% | 20% | 24% | 28% | 32% |
| 12%~24% | `0.03 * r + 0.09` | 12% | 15% | 18% | 21% | 24% |

其中 `r = refine as f64`（1~5）。

---

## 注意事项

- **struct 命名必须以 `Buff` 开头**：`BuffXxx`，否则 `BuffData` derive 宏找不到对应实现，会在 `buff_name.rs` 编译时报 `could not find BuffXxx in buffs`。
- **基础属性百分比必须使用辅助方法**：`+20% ATK` 应调用 `attribute.add_atk_percentage("来源", 0.2)`，并导入 `AttributeCommon`。直接 `set_value_by(AttributeName::ATKPercentage, ..., 0.2)` 只会增加约 0.2 点攻击力。HP%/DEF% 同理使用 `add_hp_percentage` / `add_def_percentage`；固定攻击力才使用 `ATKFixed`。
- **命座限制层数必须先裁剪再计算**：若第二层仅六命可获得，使用 `let max = if c6 { 2 } else { 1 }; let stacks = stacks.clamp(0, max);`，攻击力和额外效果都使用裁剪后的 `stacks`。不能只在额外精通处判断 C6，却让未六命的第二层攻击力生效。
- **`IndependentDamageMultiplier`** 是独立乘区，作用于「属性×倍率」部分，不叠加到增伤区。输入值需要做转换：`(p - 100.0) / 100.0`（例如用户输入150 → 加 0.5）。
- **武器被动本身的效果**（装备武器时自动生效）写在 `mona_core/src/weapon/weapons/` 对应武器文件的 `WeaponEffect::apply()` 中；**buff 系统**是独立的手动加成面板，两者相互独立。
- 敌方抗性减少使用 `change_enemy` 而非 `change_attribute`。
- 修改后必须运行 `npm run gen_meta` 更新元数据，否则前端不会显示新 buff。
