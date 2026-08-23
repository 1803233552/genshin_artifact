---
name: create-character-skill
description: 'Add new damage skill entries to existing characters in the mona_core Rust backend. Use when: adding constellation passive damage, special/unique skill types that bypass skill-type bonuses, additive bonuses, independent multipliers, new skill variants. Keywords: 新建技能, DamageEnum, SkillType::NoneType, 命座技能, 独立乘区, 无类型伤害, add_extra_bonus, add_extra_independent_multiplier, damage_internal, SKILL_MAP.'
argument-hint: 'Character name and skill description, e.g. "Arlecchino C2 burst: 900% ATK Pyro AOE, no skill-type bonus"'
---

# 在 mona_core 中为现有角色新增技能/伤害条目

为已有角色添加新的伤害技能（如命座触发的额外伤害、被动技能伤害），使其在伤害面板中显示且正确计算。

## 文件位置

```
mona_core/src/character/characters/{element}/{character_snake_case}.rs  ← 主要改动
mona_core/src/character/character_config.rs   ← 若需全局配置（如命座层数）
mona_core/src/character/skill_config.rs       ← 若需每次计算配置（如特定状态）
mona_core/src/attribute/attribute_name.rs     ← 若需自定义属性传递参数
```

---

## 前置检查：必需的导入

在角色文件顶部确保导入以下内容（根据需要）：

```rust
use crate::attribute::{Attribute, AttributeName};  // ← 两者都需要（如使用自定义属性）
use crate::character::{CharacterConfig, CharacterName, CharacterStaticData};
use crate::common::{ChangeAttribute, Element, SkillType, WeaponType};
use crate::common::item_config_type::{ItemConfig, ItemConfigType};  // ← 如添加 CONFIG_DATA
use crate::damage::damage_builder::DamageBuilder;
```

⚠️ **常见错误**：只导入 `Attribute` 而忘记导入 `AttributeName`，导致编译失败。

---

## 步骤 1：在 `damage_enum!` 中添加新变体

文件：角色实现文件中的 `damage_enum!` 宏或手动 `#[derive]`。

```rust
// 使用宏（自动派生所有必需 trait）
damage_enum!(
    ArlecchinoDamageEnum
    // ... 现有变体 ...
    Q1
    QHeal1
    C2Burst   // ← 新增：二命触发的额外爆发伤害
);

// 或手动派生（需要比较时必须包含 PartialEq）
#[derive(Copy, Clone, FromPrimitive, EnumString, EnumCountMacro, PartialEq)]
pub enum VentiDamageEnum {
    Normal11,
    // ...
    Q1,  // ← 如需在 damage_internal 中用 s == Q1 比较，必须派生 PartialEq
}
```

⚠️ **关键提醒**：
- 如果需要在 `damage_internal` 中比较枚举值（如 `if s == Q1`），必须派生 `PartialEq`
- 或使用 `matches!(s, Q1)` 宏避免派生
- **变体顺序即 usize 编号**，只能在末尾添加（不能插入中间）

---

## 步骤 2：在 `get_element` 中映射元素

```rust
pub fn get_element(&self) -> Element {
    use XxxDamageEnum::*;
    match *self {
        E1 | E2 | Q1 | C2Burst => Element::Pyro, // ← 新增到对应元素分支
        _ => Element::Physical
    }
}
```

**注意**：部分角色的 `get_element` 接受额外参数（如阿蕾奇诺的 `is_pyro: bool`），新变体需加入对应分支。

---

## 步骤 3：在 `get_skill_type` 中映射技能类型

### 普通类型（参与对应增伤区）

```rust
match *self {
    Normal1 | Normal2 => SkillType::NormalAttack,
    E1 | E2 => SkillType::ElementalSkill,
    Q1 => SkillType::ElementalBurst,
    // ...
}
```

### `SkillType::NoneType`（不吃任何技能类型增伤）

**关键模式**：当技能不应受普攻/重击/下落/战技/爆发增伤影响时，使用 `NoneType`：

```rust
C2Burst => SkillType::NoneType,  // ← 仍受元素增伤（BonusPyro等）和BonusBase影响
```

`NoneType` 使 `bonus_name_by_skill_type()` 返回 `None`，跳过对应技能类型增伤查找，但**不影响**元素增伤（`BonusPyro` 等）和全局基础增伤（`BonusBase`）。

### 所有 `SkillType` 变体

| 变体 | 含义 |
|------|------|
| `NormalAttack` | 普通攻击增伤 |
| `ChargedAttack` | 重击增伤 |
| `PlungingAttackInAction` | 下落攻击（空中段） |
| `PlungingAttackOnGround` | 下落攻击（落地段） |
| `ElementalSkill` | 元素战技增伤 |
| `ElementalBurst` | 元素爆发增伤 |
| `NoneType` | 无技能类型增伤（特殊/被动）|

---

## 步骤 4：在 `damage_internal` 中添加倍率

```rust
fn damage_internal<D: DamageBuilder>(context: &DamageContext<'_, D::AttributeType>, s: usize, config: &CharacterSkillConfig, fumo: Option<Element>) -> D::Result {
    let s: XxxDamageEnum = num::FromPrimitive::from_usize(s).unwrap();
    // ...

    let ratio = match s {
        // 现有技能 ...
        Q1 => SKILL.q_dmg1[s3],
        C2Burst => 9.0,   // ← 固定900% ATK，不随技能等级变化
        _ => 0.0
    };

    let mut builder = D::new();
    builder.add_atk_ratio("技能倍率", ratio);

    // 条件加成（可选）
    if context.character_common_data.constellation >= 1 && some_condition {
        builder.add_extra_bonus(0.5);   // +50% 加法区（与元素/战技增伤同池）
    }
    if context.character_common_data.constellation >= 6 {
        builder.add_extra_independent_multiplier(1.0); // ×2.0 独立乘区
    }

    builder.damage(
        &context.attribute,
        &context.enemy,
        s.get_element(),   // 或 s.get_element(is_pyro)
        s.get_skill_type(),
        context.character_common_data.level,
        fumo
    )
}
```

### `builder` 常用方法速查

| 方法 | 作用 | 伤害公式位置 |
|------|------|-------------|
| `builder.add_atk_ratio("label", ratio)` | 基础倍率（×ATK） | 基础伤害 |
| `builder.add_def_ratio("label", ratio)` | 基础倍率（×DEF） | 基础伤害 |
| `builder.add_hp_ratio("label", ratio)` | 基础倍率（×HP） | 基础伤害 |
| `builder.add_extra_damage("label", flat)` | 额外固定伤害 | 基础伤害加法 |
| `builder.add_extra_bonus(v)` | 额外增伤%（加法区）| 与 `BonusPyro` 同池 |
| `builder.add_extra_critical(v)` | 额外暴击率 | 暴击区 |
| `builder.add_extra_critical_damage(v)` | 额外暴击伤害 | 暴击区 |
| `builder.add_extra_independent_multiplier(v)` | 独立乘区（×(1+v)） | 独立于所有增伤区 |
| `builder.heal(...)` | 治疗量（不走伤害公式） | — |

**多角色安全**：`builder` 在每次 `damage_internal` 调用时通过 `D::new()` 全新创建，不同角色之间不会互相污染。

---

## 步骤 5：在 `SKILL_MAP` 中注册显示名称

```rust
#[cfg(not(target_family = "wasm"))]
const SKILL_MAP: CharacterSkillMap = CharacterSkillMap {
    // skill1 = 普通攻击, skill2 = 战技, skill3 = 爆发
    skill3: skill_map!(
        ArlecchinoDamageEnum
        Q1 locale!(zh_cn: "技能伤害", en: "Skill DMG")
        QHeal1 locale!(zh_cn: "回复量", en: "Amount of HP Restored")
        C2Burst locale!(zh_cn: "厄月血火·二命", en: "Bloody Moon Fire C2 DMG")  // ← 新增
    ),
};
```

**注意**：`SKILL_MAP` 中的每个变体名称必须在对应 `damage_enum!` 中存在，且 `locale!` 两个语言均需填写。

---

## 步骤 6（可选）：添加角色配置参数

### 6a. 添加全局配置 `CharacterConfig`

若新技能依赖角色全局状态（如命座层数、被动触发次数、应用比例），需要完整实现配置传递链：

**① 在 `character_config.rs` 中添加配置枚举**：

```rust
// mona_core/src/character/character_config.rs
Venti { song_of_time_rate: f64 },  // ← 新增角色配置
```

**② 在 `attribute_name.rs` 中添加自定义属性**（如需在 damage_internal 中使用）：

```rust
// mona_core/src/attribute/attribute_name.rs
VentiSongOfTimeRate, // 温迪魔女的前夜礼·颂时风若比例
```

**命名规范**：`{CharacterName}{FeatureName}{Type}`（如 Rate/Ratio/Count/Active/Stack）

**③ 在角色文件中添加 `CONFIG_DATA`**：

```rust
#[cfg(not(target_family = "wasm"))]
const CONFIG_DATA: Option<&'static [ItemConfig]> = Some(&[
    ItemConfig {
        name: "song_of_time_rate",  // ← 必须与 CharacterConfig 字段名一致
        title: locale!(
            zh_cn: "魔女的前夜礼·颂时风若应用比例",
            en: "Song of Time Effect Rate"
        ),
        config: ItemConfigType::Float { min: 0.0, max: 1.0, default: 0.0 }
    }
]);
```

**④ 创建 Effect 结构体并实现 `ChangeAttribute`**：

```rust
pub struct VentiEffect {
    pub song_of_time_rate: f64,
}

impl<A: Attribute> ChangeAttribute<A> for VentiEffect {
    fn change_attribute(&self, attribute: &mut A) {
        // 写入属性供 damage_internal 读取
        attribute.set_value_by(AttributeName::VentiSongOfTimeRate, "配置", self.song_of_time_rate);
        // 也可以直接修改面板属性
        attribute.set_value_by(AttributeName::BonusBase, "颂时风若", 0.5 * self.song_of_time_rate);
    }
}
```

**⚠️ 关键**：必须将配置值写入自定义 `AttributeName`，才能在 `damage_internal` 中读取。

**⑤ 修改 `new_effect` 方法**：

```rust
fn new_effect<A: Attribute>(_common_data: &CharacterCommonData, config: &CharacterConfig) -> Option<Box<dyn ChangeAttribute<A>>> {
    let song_of_time_rate = match *config {
        CharacterConfig::Venti { song_of_time_rate } => song_of_time_rate,
        _ => 0.0
    };

    if song_of_time_rate > 0.0 {
        Some(Box::new(VentiEffect { song_of_time_rate }))
    } else {
        None
    }
}
```

**⑥ 在 `damage_internal` 中读取**：

```rust
fn damage_internal<D: DamageBuilder>(...) -> D::Result {
    // ...
    
    // ❌ 错误：不能直接访问 context.character_common_data.config（该字段不存在）
    // ✅ 正确：通过 attribute 系统读取
    let song_of_time_rate = context.attribute.get_value(AttributeName::VentiSongOfTimeRate);
    
    // 性能优化：添加零值检查，避免无意义的计算和函数调用
    if song_of_time_rate > 0.0 && s == Q1 {
        builder.add_extra_independent_multiplier("颂时风若", 0.35 * song_of_time_rate);
    }
    
    // ...
}
```

### 6b. 添加计算配置 `CharacterSkillConfig`

若新技能倍率依赖每次计算时的动态状态（如当前生命之契值），在 `skill_config.rs` 对应变体中追加字段：

```rust
// mona_core/src/character/skill_config.rs
CharacterArlecchino {
    #[serde(default)]
    bond_of_life: f64,
},
```

在 `damage_internal` 中用 `match *config` 读取：

```rust
let bond_of_life = match *config {
    CharacterSkillConfig::Arlecchino { bond_of_life } => bond_of_life,
    _ => 0.0
};
```

---

## 步骤 7：验证编译

```bash
# 完整编译验证
npm run build:wasm

# 生成元数据
npm run gen_meta
```

或检查 IDE 错误（无需完整构建）。若有 `non-exhaustive patterns` 错误，说明新 enum 变体未在某个 `match` 中处理。

---

## 常见错误排查

### 错误 1：`use of undeclared type AttributeName`

**原因**：只导入了 `Attribute`，未导入 `AttributeName`

**解决**：
```rust
use crate::attribute::{Attribute, AttributeName};  // ← 两者都需要
```

### 错误 2：`binary operation == cannot be applied to type XXXDamageEnum`

**原因**：DamageEnum 未派生 `PartialEq`

**解决方案 1**：添加派生
```rust
#[derive(Copy, Clone, FromPrimitive, EnumString, EnumCountMacro, PartialEq)]
pub enum VentiDamageEnum { ... }
```

**解决方案 2**：使用 `matches!` 宏
```rust
if matches!(s, Q1) {  // 不需要 PartialEq
    // ...
}
```

---

## 代码质量最佳实践

### 1. 零值检查优化

在应用效果前检查参数是否为零，避免无意义的计算：

```rust
// ✅ 推荐：添加零值检查
let rate = context.attribute.get_value(AttributeName::CustomRate);
if rate > 0.0 {
    builder.add_extra_independent_multiplier("效果名称", 0.35 * rate);
}

// ❌ 不推荐：直接计算（即使 rate=0 也会调用函数）
let rate = context.attribute.get_value(AttributeName::CustomRate);
builder.add_extra_independent_multiplier("效果名称", 0.35 * rate);
```

**适用场景**：
- 角色配置参数（如应用比例、层数）
- 可选效果的启用状态
- 条件触发的加成

**收益**：
- 避免在 builder 中添加无效的 0 值项
- 代码语义更清晰（明确表示"仅启用时生效"）
- 符合项目规范（参考闲云、玛薇卡等角色实现）

### 2. 倍率乘数 vs 独立乘区

根据游戏机制选择正确的伤害提升方式：

#### 倍率乘数（Ratio Multiplier）

**使用场景**：技能倍率直接提升（如"造成原本 135% 的伤害"）

```rust
// 示例 1：温迪魔女的前夜礼·颂时风若（暴风之眼造成原本 135% 的伤害）
// 方式 A：使用可变变量（适合多个条件）
let mut venti_multiplier = 1.0;
if s == Q1 {
    let song_of_time_rate = context.attribute.get_value(AttributeName::VentiSongOfTimeRate);
    if song_of_time_rate > 0.0 {
        venti_multiplier += 0.35 * song_of_time_rate;  // 135% = 100% + 35%
    }
}
builder.add_atk_ratio("技能倍率", ratio * venti_multiplier);

// 方式 B：使用表达式（更简洁，适合单一条件）
let ratio = if s == Q1 {
    let song_of_time_rate = context.attribute.get_value(AttributeName::VentiSongOfTimeRate);
    ratio * (1.0 + 0.35 * song_of_time_rate)
} else {
    ratio
};
builder.add_atk_ratio("技能倍率", ratio);

// 示例 2：法尔伽狂飙突进模式（多个技能共享乘数）
let mut varka_multiplier = 1.0;
match s {
    ModeNormal1 | ModeNormal2_1 | ModeCharged1 | SpecialE1 => {
        varka_multiplier += p2_extra;  // 140% = 100% + 40%
    },
    _ => {}
}
builder.add_atk_ratio("技能倍率", ratio * varka_multiplier);
```

**特点**：
- 直接乘在技能倍率上
- 作用于伤害计算的最早阶段
- 适用于"造成原本 X% 的伤害"类描述
- 参考实现：法尔伽（狂飙突进模式 140%）、温迪（暴风之眼 135%）

**实现建议**：
- 单一条件：使用表达式风格（方式 B），代码更简洁
- 多个条件：使用可变变量（方式 A），逻辑更清晰
- 零值优化：表达式风格自动处理零值，无需额外检查

#### 独立乘区（Independent Multiplier）

**使用场景**：独立的伤害提升乘区（不与其他加成叠加）

```rust
// 示例：某角色命座提供独立伤害提升
if constellation >= 2 {
    builder.add_extra_independent_multiplier("二命效果", 0.25);
}
```

**特点**：
- 作为单独的乘区计算
- 不与元素伤害加成、技能类型加成等叠加
- 适用于明确标注"独立乘区"的效果
- 参考实现：闲云（下落攻击加成）

**选择原则**：
- 游戏内描述为"造成原本 X% 的伤害" → 使用倍率乘数
- 游戏内描述为"伤害提升 X%" 且不与其他加成叠加 → 使用独立乘区
- 不确定时参考同类角色的实现方式

### 3. new_effect 返回逻辑

根据配置参数决定是否创建 Effect 实例：

```rust
// ✅ 推荐：简单场景直接返回
fn new_effect<A: Attribute>(_common_data: &CharacterCommonData, config: &CharacterConfig) -> Option<Box<dyn ChangeAttribute<A>>> {
    match *config {
        CharacterConfig::Venti { song_of_time_rate } => {
            Some(Box::new(VentiEffect { song_of_time_rate }))
        },
        _ => None
    }
}

// ✅ 推荐：添加零值检查避免创建无用对象
fn new_effect<A: Attribute>(_common_data: &CharacterCommonData, config: &CharacterConfig) -> Option<Box<dyn ChangeAttribute<A>>> {
    match *config {
        CharacterConfig::Venti { song_of_time_rate } => {
            if song_of_time_rate > 0.0 {
                Some(Box::new(VentiEffect { song_of_time_rate }))
            } else {
                None
            }
        },
        _ => None
    }
}

// ⚠️ 复杂场景：多参数时的零值检查
fn new_effect<A: Attribute>(_common_data: &CharacterCommonData, config: &CharacterConfig) -> Option<Box<dyn ChangeAttribute<A>>> {
    match *config {
        CharacterConfig::Xianyun { talent1_stack, talent2_rate, butianti_count } => {
            // 如果所有参数都为零，返回 None 避免创建无用对象
            if talent1_stack <= 0.0 && talent2_rate <= 0.0 && butianti_count == 0 {
                None
            } else {
                Some(Box::new(XianyunEffect { 
                    talent1_stack, 
                    talent2_rate, 
                    butianti_count, 
                    constellation: _common_data.constellation as usize 
                }))
            }
        },
        _ => None
    }
}
```

**选择原则**：
- Effect 在 `change_attribute` 中有零值检查 → 直接返回 Some
- Effect 完全依赖参数且无默认行为 → 添加零值检查返回 None
- 多参数场景 → 根据业务逻辑决定是否需要零值检查

### 4. 类型别名简化代码

使用类型别名减少重复代码：

```rust
// ✅ 推荐：定义类型别名
type SKILL = [f64; 15];

pub struct VentiSkillType {
    pub normal_dmg1: SKILL,
    pub normal_dmg2: SKILL,
    pub charged_dmg: SKILL,
    // ...
}

// ❌ 不推荐：重复写完整类型
pub struct VentiSkillType {
    pub normal_dmg1: [f64; 15],
    pub normal_dmg2: [f64; 15],
    pub charged_dmg: [f64; 15],
    // ...
}
```

**收益**：
- 代码更简洁，减少视觉噪音
- 修改类型时只需改一处
- 符合 Rust 最佳实践
- 参考实现：玛薇卡、法尔伽等新角色

### 5. 注释规范
                None
            } else {
                Some(Box::new(XianyunEffect { talent1_stack, talent2_rate, butianti_count, constellation: ... }))
            }
        },
        _ => None
    }
}
```

### 3. 注释规范

为复杂的计算逻辑添加清晰的注释：

```rust
// ✅ 好的注释：说明效果来源和计算逻辑
// 魔女的前夜礼·颂时风若：使暴风之眼造成原本135%的伤害(+35%独立乘区)
if s == Q1 {
    let rate = context.attribute.get_value(AttributeName::VentiSongOfTimeRate);
    if rate > 0.0 {
        builder.add_extra_independent_multiplier("魔女的前夜礼·颂时风若", 0.35 * rate);
    }
}

// ❌ 不必要的注释：重复代码内容
// 如果技能是 Q1
if s == Q1 {
    // 获取比例
    let rate = context.attribute.get_value(AttributeName::VentiSongOfTimeRate);
    // 添加乘区
    builder.add_extra_independent_multiplier("效果", 0.35 * rate);
}
```

### 错误 3：`no field 'config' on type &CharacterCommonData`

**原因**：尝试直接访问 `context.character_common_data.config`

**解决**：通过 attribute 系统传递
```rust
// ❌ 错误
let rate = context.character_common_data.config.song_of_time_rate;

// ✅ 正确
let rate = context.attribute.get_vAttributeName::VentiSongOfTimeRate);
```

### 错误 4：`no method named 'o' found`

**原因**：方法名拼写错误

**解决**：使用正确的 builder 方法名
```rust
builder.add_atk_ratio("技能倍率", ratio);  // ✅
builder.o("技能倍率", ratio);              // ❌
```

---

## 配置参数传递流程图

```
用户在 UI 设置参数
    ↓
CharacterConfig (character_config.rs)
    ↓ new_effect 读取
CharacterEffect 结构体
    ↓ change_attribute 写入
AttributeName (自定义属性)
    ↓ damage_internal 读取
context.attribute.get_value(AttributeName::XXX)
    ↓
用于伤害计算
```

---

## 常见模式速查

### 命座触发的额外伤害（固定倍率，不吃技能类型增伤）

```rust
// enum 末尾添加
C2Burst

// get_element
C2Burst => Element::Pyro,

// get_skill_type
C2Burst => SkillType::NoneType,

// damage_internal ratio match
C2Burst => 9.0,  // 900% ATK

// SKILL_MAP 的 skill3 (放在爆发技能的slot)
C2Burst locale!(zh_cn: "二命伤害", en: "C2 DMG")
```

### 被动技能伤害（天赋触发，不吃任何技能类型增伤）

```rust
// enum 末尾添加
Passive1

// get_element
Passive1 => Element::Electro,

// get_skill_type
Passive1 => SkillType::NoneType,

// damage_internal: 固定比例（不随技能等级变化）
Passive1 => 1.6,  // 160% ATK

// SKILL_MAP 的 skill1 或 skill3（选择合适的 slot）
Passive1 locale!(zh_cn: "显象超感", en: "Passive Resonance DMG")
```

### C1 条件加法增伤（+50% additive bonus）

```rust
// 在 damage_internal 中，ratio 匹配之后：
if context.character_common_data.has_talent2
    && context.character_common_data.constellation >= 1
    && skill_config_flag
{
    builder.add_extra_bonus(0.5);  // +50%，与元素增伤同池
}
```

### C6 独立乘区（×2.0，即"造成原本伤害的200%"）

```rust
if context.character_common_data.constellation >= 6 {
    builder.add_extra_independent_multiplier(1.0);  // ×(1 + 1.0) = ×2.0
}
```

---

## 注意事项

- **变体顺序不可插入中间**：`damage_enum!` 变体的 usize 编号对应已保存配置，只能在末尾添加。
- **`QHeal1` 不走 `builder.damage()`**：治疗技能调用 `builder.heal()`，ratio match 中不需要为其设置倍率（或设为 0.0 并用 `if s == QHeal1 { ... return }` 提前返回）。
- **`get_element` 有时带额外参数**：阿蕾奇诺的 `get_element(&self, is_pyro: bool)` 是特例，新变体需加入对应返回值——通常特殊技能直接返回元素而无需条件。
- **`SKILL_MAP` 只在 `#[cfg(not(target_family = "wasm"))]` 下编译**：无需担心 wasm 构建问题，但 `damage_internal` 的 `ratio` match 必须处理所有变体（否则 `_ => 0.0` 兜底）。
- **`CharacterConfig` vs `CharacterSkillConfig`**：前者影响 `new_effect`（写入 attribute 图，作用于所有伤害），后者影响 `damage_internal`（每次计算独立，多角色安全）。

---

## 月曜反应专属暴击参数

当角色需要为月曜反应（月感电、月绽放、月结晶）添加专属暴击率/暴击伤害时，系统提供了分层暴击架构。

### 暴击层级架构

| 层级 | 暴击率 AttributeName | 暴击伤害 AttributeName | 作用范围 |
|------|---------------------|----------------------|---------|
| 通用月曜 | `CriticalMoonReaction` | `CriticalDamageMoonReaction` | 月感电/月绽放/月结晶共用 |
| 月绽放专属 | `CriticalMoonbloom` | `CriticalDamageMoonbloom` | 仅月绽放 |
| 月结晶专属 | `CriticalMoonCrystallize` | `CriticalDamageMoonCrystallize` | 仅月结晶 |
| Builder 专属 | — | `extra_direct_mooncrystallize_critical_damage` | 仅直伤月结晶（角色技能专属） |

**总暴击率** = `CriticalBase` + `CriticalMoonReaction` + 对应反应专属暴击率（上限 1.0）
**总暴击伤害** = `CriticalDamageBase` + `CriticalDamageMoonReaction` + 对应反应专属暴击伤害 + Builder 额外暴击伤害

### 新增月曜暴击参数的完整流程

以莉奈娅二命"百万吨重锤专属暴击伤害"为例：

**① 在 `attribute_name.rs` 注册新属性**：
```rust
// mona_core/src/attribute/attribute_name.rs
LinneaC2MegaCriticalDamage,  // 莉奈娅二命：百万吨重锤专属暴击伤害
```

**② 在角色 Effect 中写入属性**：
```rust
// change_attribute 中
if common_data.constellation >= 2 {
    attribute.set_value_by(
        AttributeName::LinneaC2MegaCriticalDamage,
        "莉奈娅：二命百万吨重锤",
        1.5 * self.c2_mega_crit_damage_rate  // 150% 额外暴击伤害
    );
}
```

**③ 在 `damage_internal` 中注入到 builder**：
```rust
LinneaDamageEnum::EMega => {
    builder.add_def_ratio("百万吨重锤伤害", ratio);
    builder.add_direct_mooncrystallize_ratio("视为月结晶", ratio);
    
    let c2_mega_crit_dmg = context.attribute.get_value(AttributeName::LinneaC2MegaCriticalDamage);
    if c2_mega_crit_dmg > 0.0 {
        builder.add_extra_direct_mooncrystallize_critical_damage("二命：百万吨重锤", c2_mega_crit_dmg);
    }
}
```

### 已有的 builder 月曜暴击方法

| builder 方法 | 作用 |
|-------------|------|
| `add_extra_direct_mooncrystallize_critical_damage(key, v)` | 为直伤月结晶添加额外暴击伤害 |

若需要新增其他反应类型的额外暴击方法（如月绽放专属暴击伤害），需要：
1. 在 `DamageBuilder` trait (`damage_builder.rs`) 添加 trait 方法声明
2. 在 `SimpleDamageBuilder` 添加字段 + 实现
3. 在 `ComplicatedDamageBuilder` 添加 `EntryType` 字段 + 实现
4. 在对应的暴击计算逻辑中叠加该字段

### 通用月曜暴击 vs 反应专属暴击

- 如果效果应该对**所有月曜反应**生效，使用 `CriticalMoonReaction` / `CriticalDamageMoonReaction`
- 如果效果只对**特定反应**生效，使用对应的专属 AttributeName（如 `CriticalMoonCrystallize`）
- 如果效果只对**角色的某个技能**在特定反应下生效，通过 `builder.add_extra_xxx()` 在 `damage_internal` 中注入

### 前端适配（WX 小程序 DamageAnalysis）

在后端新增月曜暴击参数后，前端 `DamageAnalysis.vue` 需要对应适配：

1. **data 数组**：添加 `criticalMoonCrystallize`, `criticalDamageMoonCrystallize`, `directMoonCrystallizeCriticalDamage` 等数组
2. **映射 (mapping)**：将后端返回字段映射到 data 数组（如 `"critical_mooncrystallize" → this.criticalMoonCrystallize`）
3. **computed 属性**：添加 `criticalMoonCrystallize`, `criticalDamageMoonCrystallize` 等计算属性（检查数组中是否有非零值）
4. **template 展示**：在暴击信息区域添加对应的显示条件和格式化输出
