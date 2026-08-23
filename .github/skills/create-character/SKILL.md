---
name: create-character
description: 'Create a complete new character implementation in the mona_core Rust backend from scratch. Use when: adding entirely new characters, collecting character data, implementing skills/healing/passives/constellations, adding CharacterConfig, team buffs, optimizer target functions, metadata, avatars, splash art, i18n, and WASM/frontend integration. Keywords: 新建角色, CharacterName, CharacterStaticData, CharacterTrait, damage_enum, damage_internal, ChangeAttribute, new_effect, CONFIG_DATA, CONFIG_SKILL, SKILL_MAP, target function, TargetFunctionMetaTrait, CharacterConfig, 队伍Buff, 头像, 立绘, gen_meta.'
argument-hint: 'Character name + element + weapon type + key mechanics, e.g. "Alyosha Electro Polearm ER-scaling support with team ATK buff"'
---

# 在 mona_core 中创建完整的新角色

本流程覆盖从资料采集到 Rust 后端、队伍 Buff、优化目标、元数据、i18n、头像/立绘和前端接入的完整链路。仅给已有角色增加伤害条目时，改用 `create-character-skill`；只创建 Buff 时，改用 `create-buff`。

## 总原则

1. **先采集并核对资料，再写代码**：不要凭相似角色猜倍率、攻击次数或命座条件。
2. **先理解现有抽象，再新增字段**：优先复用 `AttributeName`、反应类型和 Builder 方法。
3. **角色自身效果与队伍 Buff 分开实现**：前者由 `CharacterConfig + ChangeAttribute` 驱动，后者由手动 Buff 系统驱动。
4. **以 Rust 运行时约束为最终防线**：UI 的 min/max 只提供交互提示，预设和手工 JSON 仍可能越界。
5. **最小验证优先**：先执行 `cargo check --lib`；生成元数据、WASM 和前端构建都属于后续步骤。
6. **不要主动执行 `npm run build`**：只有用户明确命令时才能执行；微信 WASM 构建与同步也由用户自行执行。

---

## 一、完整文件与注册点

```text
mona_core/src/character/
├── character_name.rs                       # CharacterName 枚举
├── character_config.rs                     # 角色面板状态（按需）
├── skill_config.rs                         # 单次技能计算状态（按需）
└── characters/{element}/
    ├── mod.rs                              # 角色模块声明和导出
    └── {snake_name}.rs                     # 角色完整实现

mona_core/src/target_functions/
├── target_function_name.rs                 # 目标函数名
├── target_function_config.rs               # 目标函数参数（按需）
└── target_functions/{element}/
    ├── mod.rs                              # 目标函数模块声明和导出
    └── {snake_name}_default.rs              # 默认优化目标

mona_core/src/buffs/
├── buff_name.rs                            # 队伍 Buff 名（按需）
├── buff_config.rs                          # 队伍 Buff 参数（按需）
└── buffs/character/
    ├── mod.rs                              # Buff 模块声明和导出
    └── {snake_name}.rs                     # 队伍 Buff 实现

mona_core/src/attribute/attribute_name.rs    # 新内部属性/新机制（仅按需）
mona_generate/src/utils/icon_hashmap.rs      # 头像 path/hash 映射
src/images/characters/{Name}_splash.webp     # 本地立绘

生成后：
src/assets/_gen_character.js
src/assets/_gen_damage_enums.js
src/assets/_gen_tf.js
src/assets/_gen_buff.js
src/i18n/generated/zh-cn.json
src/i18n/generated/en.json
```

角色元素模块和目标函数元素模块是**两条独立注册链**，不能只注册其中一个。

---

## 二、阶段 0：资料采集与机制建模

实现前建立核对表，并记录资料 URL、语言和抓取日期：

- 中英文名、内部英文 Key；
- 元素、武器类型、星级；
- 15 个基础 HP/ATK/DEF 节点；
- 突破属性族；
- 普攻、战技、爆发所有倍率（通常各 15 级）；
- 治疗、护盾、固定值、消耗和持续时间；
- 固有天赋的解锁条件、上限和乘区；
- 六个命座对倍率、层数、攻击次数、队伍效果的影响；
- 技能元素、技能类型、是否可附魔；
- 新反应/特殊直伤是否已有后端类型；
- 默认优化轮转、推荐主词条和圣遗物状态；
- 是否需要独立队伍 Buff；
- 官方头像 path/hash 和立绘来源。

仓库中的 `script/bot_skill_ratio.js`、`script/bot_skill_ratio2.js` 可辅助从网页表格提取倍率，但最终必须人工核对数组长度、百分比换算、技能对应关系和版本。

### 数值约定

- `11.66%` 在 Rust 中写为 `0.1166`。
- 技能倍率数组是 `[f64; 15]`，对应技能等级 1～15。
- 角色基础 `hp/atk/def` 也是 `[f64; 15]`，不是 14 项。
- 星座条件使用真实命座判断，不因 UI 配置越界而绕过。

---

## 三、阶段 1：创建角色主文件

文件：`mona_core/src/character/characters/{element}/{snake_name}.rs`

### 1. 常用导入

```rust
use crate::attribute::{Attribute, AttributeCommon, AttributeName};
use crate::character::character_common_data::CharacterCommonData;
use crate::character::character_sub_stat::CharacterSubStatFamily;
use crate::character::macros::{damage_enum, damage_ratio, skill_map};
use crate::character::skill_config::CharacterSkillConfig;
use crate::character::traits::{CharacterSkillMap, CharacterTrait};
use crate::character::{CharacterConfig, CharacterName, CharacterStaticData};
use crate::common::i18n::locale;
use crate::common::item_config_type::{ItemConfig, ItemConfigType};
use crate::common::{ChangeAttribute, Element, SkillType, WeaponType};
use crate::damage::damage_builder::DamageBuilder;
use crate::damage::DamageContext;
```

按实际使用删减导入。调用 `add_atk_percentage` / `add_hp_percentage` / `add_def_percentage` 时必须导入 `AttributeCommon`。

### 2. 技能数据结构与常量

```rust
pub struct XxxSkillType {
    pub normal_dmg1: [f64; 15],
    pub e_press_dmg: [f64; 15],
    pub e_atk_bonus: [f64; 15],
    pub q_dmg: [f64; 15],
    pub q_heal: [f64; 15],
}

pub const XXX_SKILL: XxxSkillType = XxxSkillType {
    normal_dmg1: [/* 15 项 */],
    e_press_dmg: [/* 15 项 */],
    e_atk_bonus: [/* 15 项，百分比写小数 */],
    q_dmg: [/* 15 项 */],
    q_heal: [/* 15 项 */],
};
```

攻击力提升、治疗倍率和伤害倍率应分别建字段，不要因名称相似混用。

### 3. DamageEnum 与映射

```rust
damage_enum!(
    XxxDamageEnum
    Normal1
    Charged1
    Plunging1
    EPress
    EHold
    QField
    QHeal
);

impl XxxDamageEnum {
    pub fn get_skill_type(&self) -> SkillType {
        use XxxDamageEnum::*;
        match *self {
            Normal1 => SkillType::NormalAttack,
            Charged1 => SkillType::ChargedAttack,
            Plunging1 => SkillType::PlungingAttackOnGround,
            EPress | EHold => SkillType::ElementalSkill,
            QField | QHeal => SkillType::ElementalBurst,
        }
    }

    pub fn get_element(&self) -> Element {
        use XxxDamageEnum::*;
        match *self {
            Normal1 | Charged1 | Plunging1 => Element::Physical,
            EPress | EHold | QField | QHeal => Element::Electro,
        }
    }
}
```

当前 `damage_enum!` 已派生 `Eq + PartialEq`，可以直接写 `s == QHeal`。枚举顺序会成为前端伤害条目索引；发布后应尽量只在末尾新增，避免旧预设索引错位。

### 4. CharacterTrait 与静态数据

```rust
pub struct Xxx;

impl CharacterTrait for Xxx {
    const STATIC_DATA: CharacterStaticData = CharacterStaticData {
        name: CharacterName::Xxx,
        internal_name: "Xxx",
        name_locale: locale!(zh_cn: "角色名", en: "Character Name"),
        element: Element::Electro,
        hp: [/* 15 项 */],
        atk: [/* 15 项 */],
        def: [/* 15 项 */],
        sub_stat: CharacterSubStatFamily::Recharge267,
        weapon_type: WeaponType::Polearm,
        star: 4,
        skill_name1: locale!(zh_cn: "普通攻击·……", en: "Normal Attack: ..."),
        skill_name2: locale!(zh_cn: "元素战技", en: "Elemental Skill"),
        skill_name3: locale!(zh_cn: "元素爆发", en: "Elemental Burst"),
    };

    type SkillType = XxxSkillType;
    const SKILL: Self::SkillType = XXX_SKILL;
    type DamageEnumType = XxxDamageEnum;
    type RoleEnum = ();
}
```

`skill_name1/2/3` 是必填字段，**不得**单独加 `#[cfg(not(target_family = "wasm"))]`，否则 WASM 构建会缺字段。

命名约定必须一致：

```text
CharacterName::Xxx
pub struct Xxx
internal_name: "Xxx"
图片映射 Key: "Xxx"
```

### 5. SKILL_MAP

```rust
#[cfg(not(target_family = "wasm"))]
const SKILL_MAP: CharacterSkillMap = CharacterSkillMap {
    skill1: skill_map!(
        XxxDamageEnum
        Normal1 locale!(zh_cn: "一段伤害", en: "1-Hit DMG")
        Charged1 locale!(zh_cn: "重击伤害", en: "Charged Attack DMG")
    ),
    skill2: skill_map!(
        XxxDamageEnum
        EPress locale!(zh_cn: "点按伤害", en: "Press DMG")
        EHold locale!(zh_cn: "长按伤害", en: "Hold DMG")
    ),
    skill3: skill_map!(
        XxxDamageEnum
        QField locale!(zh_cn: "领域伤害", en: "Field DMG")
        QHeal locale!(zh_cn: "治疗量", en: "Healing")
    ),
};
```

每个显示条目必须存在于 `damage_enum!`，中英文均需填写。

### 6. damage_internal

```rust
fn damage_internal<D: DamageBuilder>(
    context: &DamageContext<'_, D::AttributeType>,
    s: usize,
    _config: &CharacterSkillConfig,
    fumo: Option<Element>,
) -> D::Result {
    let s: XxxDamageEnum = num::FromPrimitive::from_usize(s).unwrap();
    let (s1, s2, s3) = context.character_common_data.get_3_skill();

    let ratio = damage_ratio!(
        XXX_SKILL
        s
        Normal1 normal_dmg1 s1
        EPress e_press_dmg s2
        QField q_dmg s3
        QHeal q_heal s3
    );

    let mut builder = D::new();
    builder.add_atk_ratio("技能倍率", ratio);

    if s == XxxDamageEnum::QHeal {
        return builder.heal(&context.attribute);
    }

    builder.damage(
        &context.attribute,
        &context.enemy,
        s.get_element(),
        s.get_skill_type(),
        context.character_common_data.level,
        fumo,
    )
}
```

常用方法：

| 机制 | 方法 |
|---|---|
| ATK/HP/DEF 倍率 | `add_atk_ratio` / `add_hp_ratio` / `add_def_ratio` |
| 固定基础值 | `add_extra_damage` |
| 加法增伤区 | `add_extra_bonus` |
| 独立乘区 | `add_extra_independent_multiplier` |
| 治疗 | `return builder.heal(...)` |
| 护盾 | `return builder.shield(...)` |
| 已有特殊反应直伤 | 使用对应 `add_direct_*_ratio` |

如果角色引入全新的伤害/反应类型，不能只改角色文件；还需扩展 Attribute、两种 DamageBuilder、结果结构、DSL 和前端展示链。

---

## 四、阶段 2：角色配置与属性效果

### 1. CharacterConfig 与 CONFIG_DATA

仅当角色有面板级状态时，在 `character_config.rs` 添加：

```rust
Xxx {
    #[serde(default)] effect_stacks: usize,
    #[serde(default)] special_state: bool,
},
```

字段重命名时使用 `#[serde(default, alias = "old_name")]` 保持旧预设兼容。

角色文件对应配置：

```rust
#[cfg(not(target_family = "wasm"))]
const CONFIG_DATA: Option<&'static [ItemConfig]> = Some(&[
    ItemConfig {
        name: "effect_stacks",
        title: locale!(zh_cn: "效果层数", en: "Effect Stacks"),
        config: ItemConfigType::Int { min: 0, max: 2, default: 1 },
    },
    ItemConfig {
        name: "special_state",
        title: locale!(zh_cn: "特殊状态", en: "Special State"),
        config: ItemConfigType::Bool { default: true },
    },
]);
```

必须保持三处同名：`CharacterConfig` 字段、`CONFIG_DATA.name`、`new_effect()` 解构字段。

### 2. ChangeAttribute 与 new_effect

```rust
pub struct XxxEffect {
    effect_stacks: usize,
    skill_level: usize,
    constellation: i32,
}

impl<A: Attribute> ChangeAttribute<A> for XxxEffect {
    fn change_attribute(&self, attribute: &mut A) {
        let max_stacks = if self.constellation >= 6 { 2 } else { 1 };
        let stacks = self.effect_stacks.clamp(0, max_stacks);

        if stacks > 0 {
            attribute.add_atk_percentage(
                "角色效果",
                XXX_SKILL.e_atk_bonus[self.skill_level] * stacks as f64,
            );
        }

        if self.constellation >= 6 && stacks >= 2 {
            attribute.set_value_by(AttributeName::ElementalMastery, "六命效果", 100.0);
        }
    }
}

fn new_effect<A: Attribute>(
    common_data: &CharacterCommonData,
    config: &CharacterConfig,
) -> Option<Box<dyn ChangeAttribute<A>>> {
    let effect_stacks = match *config {
        CharacterConfig::Xxx { effect_stacks, .. } => effect_stacks,
        _ => 0,
    };
    let (_, skill_level, _) = common_data.get_3_skill();

    Some(Box::new(XxxEffect {
        effect_stacks,
        skill_level,
        constellation: common_data.constellation,
    }))
}
```

### 3. 百分比基础属性的关键规则

本项目中的 `ATKPercentage`、`HPPercentage`、`DEFPercentage` 节点存储的是**已由基础属性换算后的绝对贡献值**，不是原始百分比。

```rust
// 正确：增加 20% 基础攻击力
attribute.add_atk_percentage("来源", 0.20);

// 错误：实际只向攻击力贡献节点增加 0.20
attribute.set_value_by(AttributeName::ATKPercentage, "来源", 0.20);

// 固定攻击力才这样写
attribute.set_value_by(AttributeName::ATKFixed, "来源", 200.0);
```

HP% 和 DEF% 同理，使用 `add_hp_percentage`、`add_def_percentage`。

### 4. Edge 与固定写值

- 效果依赖另一属性（如充能→增伤、DEF→固定伤害）：使用 `add_edge1` / `add_edge2`，并提供正确梯度。
- 固定加成（如 +100 精通、+20% 反应增伤）：使用 `set_value_by`。
- 基础 ATK/HP/DEF 百分比：使用对应 `add_*_percentage`，不要直接写 percentage 节点。

### 5. 命座限制层数

`CONFIG_DATA` 是静态元数据，无法随当前命座动态改变 max。标准方案：

1. UI 暴露理论最大层数；
2. Rust 中根据真实命座计算 `max_stacks`；
3. 对输入执行 `clamp`；
4. 后续攻击力、精通等效果统一使用有效 `stacks`。

这样即使旧预设或手工 JSON 传入 2 层，未解锁六命时也只会生效 1 层。

### 6. CharacterSkillConfig（仅按需）

只有同一技能条目需要独立的单次计算状态时，才在 `skill_config.rs` 添加变体并定义 `CONFIG_SKILL`。无此需求时使用 `CharacterSkillConfig::NoConfig`。

`change_attribute()` 无法读取 `CharacterSkillConfig`，`damage_internal()` 无法直接读取 `CharacterConfig`。确需跨层通信时，使用专属 `AttributeName` 存储状态，并在 `damage_internal()` 中读取或计算 delta。

---

## 五、阶段 3：注册角色

### 1. CharacterName

在 `mona_core/src/character/character_name.rs` 的枚举中添加：

```rust
Xxx,
```

`CharacterName` 使用 `#[derive(CharacterData)]`，会自动生成静态数据、伤害、效果、技能映射、配置和默认目标函数等分派。**不需要手工维护多个 match 分支。**

派生宏会按命名约定寻找 `crate::character::characters::Xxx`，所以角色类型必须正确导出。

### 2. 元素模块

在 `mona_core/src/character/characters/{element}/mod.rs` 添加：

```rust
pub mod xxx;
pub use xxx::Xxx;
```

上级元素模块通常已有 `pub use {element}::*`，无需为单个角色重复修改。

---

## 六、阶段 4：实现队伍 Buff（有队伍效果时）

角色自身效果和队伍 Buff 是独立入口：

- 当前角色自身：`XxxEffect`；
- 其他队友：`BuffXxx...`；
- 在角色自身计算中手动再添加同名 Buff 会重复叠加，应在测试时避免。

完整注册点：

1. `buff_name.rs`：添加 `XxxTeamEffect`；
2. `buff_config.rs`：添加所有配置字段；
3. `buffs/character/xxx.rs`：实现 `BuffXxxTeamEffect`；
4. `buffs/character/mod.rs`：同时添加 `pub mod xxx;` 和 `pub use xxx::BuffXxxTeamEffect;`。

命名必须符合派生宏约定：

```text
BuffName::XxxTeamEffect → pub struct BuffXxxTeamEffect
```

队伍 Buff 脱离角色实例，若层数上限依赖命座，应显式提供 `c6`/`constellation` 配置并在运行时限制：

```rust
let max_stacks = if self.c6 { 2 } else { 1 };
let stacks = self.stacks.clamp(0, max_stacks);
```

不要只把六命用于额外效果判断，却让未解锁六命的第二层攻击力继续生效。详细模板参见 `create-buff` 技能。

---

## 七、阶段 5：默认目标函数

### 1. 完整注册点

1. `target_function_name.rs`：添加 `XxxDefault`；
2. `target_functions/{element}/xxx_default.rs`：实现目标函数；
3. 对应元素 `mod.rs`：声明并导出；
4. 角色 `get_target_function_by_role()`：返回默认目标函数；
5. 目标函数有参数时，在 `target_function_config.rs` 添加同名配置；无参数时可使用 `NoConfig`。

命名必须满足派生宏：

```text
TargetFunctionName::XxxDefault
→ pub struct XxxDefaultTargetFunction
```

### 2. 必须实现两个 Trait

```rust
impl TargetFunction for XxxDefaultTargetFunction {
    fn get_target_function_opt_config(&self) -> TargetFunctionOptConfig {
        // 必须完整填写当前结构的所有字段
    }

    fn get_default_artifact_config(&self, _team: &TeamQuantization) -> ArtifactEffectConfig {
        ArtifactEffectConfigBuilder::new()
            // 按真实默认状态启用套装效果
            .build()
    }

    fn target(/* ... */) -> f64 {
        // 按合理轮转组合多个技能，而非随意挑最高单次伤害
        0.0
    }
}

impl TargetFunctionMetaTrait for XxxDefaultTargetFunction {
    const META_DATA: TargetFunctionMeta = /* 名称、描述、图标、配置 */;

    fn create(
        _character: &CharacterCommonData,
        _weapon: &WeaponCommonData,
        _config: &TargetFunctionConfig,
    ) -> Box<dyn TargetFunction> {
        Box::new(XxxDefaultTargetFunction)
    }
}
```

角色主文件还需提供默认路由：

```rust
fn get_target_function_by_role(
    _role_index: usize,
    _team: &TeamQuantization,
    _character: &CharacterCommonData,
    _weapon: &WeaponCommonData,
) -> Box<dyn TargetFunction> {
    Box::new(
        crate::target_functions::target_functions::{element}::
            xxx_default::XxxDefaultTargetFunction,
    )
}
```

### 3. 目标函数建模检查

- 完整填写 `TargetFunctionOptConfig`，不要保留示意省略号；
- 根据输出定位设置主词条与副词条权重；
- 按轮转加入战技、爆发、召唤物、治疗或护盾；
- 命座改变攻击次数时使用真实命座分支；
- 自动模式下正确启用圣遗物套装状态；
- 使用类型安全伤害入口，传入 DamageEnum，而不是手工转成 usize；
- 目标函数只在合理时计入治疗/护盾，避免扭曲伤害优化。

---

## 八、阶段 6：头像、立绘、元数据与 i18n

### 1. 本地立绘

保存为：

```text
src/images/characters/{CharacterName}_splash.webp
```

生成模板会导入：

```javascript
import Xxx_splash from "@image/characters/Xxx_splash"
```

优先使用本地压缩 WebP，不要为单个角色在模板中长期保留远程 URL 特例。

### 2. 头像映射

在 `mona_generate/src/utils/icon_hashmap.rs` 中配置：

- `ICON_PATH_MAP`：推荐，值为养成计算器的 `directory/hash`；
- `ICON_HASHMAP`：旧式单 hash 或完整 URL；
- 两者都没有时回退到 `UI_AvatarIcon_{internal_name}`。

最安全的 Key 约束是：`CharacterName` 字符串、`internal_name`、图片映射 Key 完全一致。

### 3. 生成链

`npm run gen_meta` 会生成/更新：

```text
src/assets/_gen_character.js
src/assets/_gen_tf.js
src/assets/_gen_buff.js
src/assets/_gen_damage_enums.js
src/i18n/generated/zh-cn.json
src/i18n/generated/en.json
```

角色模板位于 `mona_generate/templates/character_meta_template.js`。除非所有角色都需要改变，不要修改模板来特判一个角色。

### 4. i18n

所有名称、技能、配置、目标函数和 Buff 文案通过 Rust `locale!()` 收集。不要手工编辑生成的 i18n JSON；新增文案可能使排序后的索引整体变化，应提交完整生成结果。

---

## 九、阶段 7：验证顺序

### 1. 最小 Rust 检查（首选）

在仓库根目录执行：

```text
cargo check --manifest-path mona_core/Cargo.toml --lib
```

必须带 `--lib`；本仓库历史 bin 目标可能产生与角色无关的错误。

按需检查：

```text
cargo check --manifest-path mona_generate/Cargo.toml --bin gen_meta
cargo check --manifest-path mona_wasm/Cargo.toml
```

### 2. 更新元数据（需要前端数据时）

```text
npm run gen_meta
```

这是写文件操作。运行后核对 `_gen_character.js`、`_gen_tf.js`、`_gen_buff.js`、DamageEnum 与 i18n。

### 3. 更新 WASM（明确需要时）

```text
npm run build:wasm
```

该命令会写入 `mona_wasm/pkg/`。

### 4. 不得主动执行

除非用户明确命令，不执行：

```text
npm run build
npm run build:all
npm run build:wasm:wx:nosimd
npm run sync:wx
```

`npm run build` 不是新增角色的最小验证手段。

### 5. 人工验收清单

- 角色列表中名称、元素、武器、星级正确；
- 头像和立绘正常，无远程临时特例；
- 技能条目与 DamageEnum 顺序一致；
- 15 级倍率数组完整，技能等级索引无偏移；
- 伤害、治疗、护盾分别走正确 Builder 出口；
- 天赋和命座满足条件才生效；
- 百分比 ATK/HP/DEF 按基础值换算；
- 非六命无法通过配置获得六命层数收益；
- 队伍 Buff 未开启命座开关时也会限制层数；
- 角色自身与手动队伍 Buff 不重复计入；
- 默认目标函数轮转、攻击次数和圣遗物状态合理；
- WASM JSON 不出现 `unknown variant`；
- 生成文件中头像 path、立绘 import、Buff、TF、i18n 均存在。

---

## 十、常见错误

### `could not find Xxx in characters`

- 未在元素 `mod.rs` 中 `pub use xxx::Xxx`；
- `CharacterName::Xxx` 与结构体名不一致；
- 文件声明缺失。

### `could not find BuffXxx`

- `BuffName` 已注册，但 Buff 文件未声明/导出；
- `BuffName::Xxx` 对应结构体必须是 `BuffXxx`。

### `could not find XxxDefaultTargetFunction`

- TF 元素模块未导出；
- `TargetFunctionName` 与结构体命名不符合宏约定；
- 忘记实现 `TargetFunctionMetaTrait`。

### 百分比攻击力几乎没有变化

错误使用了：

```rust
set_value_by(AttributeName::ATKPercentage, ..., 0.2)
```

应改为：

```rust
add_atk_percentage(..., 0.2)
```

### 未六命却获得第二层收益

只在 100 精通处检查了 C6，却没有先限制有效层数。应先 `clamp(0, max_stacks)`，所有后续效果统一使用限制后的层数。

### 本地立绘无法解析

- 文件名与 `{CharacterName}_splash` 不一致；
- 模板被添加了角色特判；
- WebP 下载不完整或格式不受构建链支持。

### 生成后出现大量 i18n 改动

locale 会自动收集并排序，这是正常现象。不要手工删除看似无关的索引变化；应核对生成命令和内容后整体保留。

---

## 十一、最终标准化清单

- [ ] 资料 URL、日期、版本和机制核对表已记录
- [ ] 角色基础属性和所有技能倍率均为 15 项
- [ ] 角色主文件实现 DamageEnum、映射、SKILL_MAP、damage_internal
- [ ] 治疗/护盾/特殊反应使用正确 Builder
- [ ] CharacterConfig、CONFIG_DATA、new_effect 字段一致
- [ ] 百分比基础属性使用 `add_*_percentage`
- [ ] 命座层数在 Rust 运行时限制
- [ ] CharacterName 已添加，角色元素 mod 已声明并导出
- [ ] 队伍效果已按需创建 Buff，并完成四处注册
- [ ] 默认 TF 已完成 Name、实现、Meta、元素 mod 和角色路由
- [ ] 默认圣遗物状态与轮转次数已核对
- [ ] 官方头像 path/hash 已配置
- [ ] 本地压缩立绘已保存且命名正确
- [ ] `cargo check --manifest-path mona_core/Cargo.toml --lib` 通过
- [ ] 按需运行 `npm run gen_meta` 并核对全部生成文件
- [ ] 按需构建 WASM；未擅自运行前端生产构建或微信同步
