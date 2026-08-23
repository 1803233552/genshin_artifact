---
name: artifact-effect-config
description: 'Create and configure complete artifact sets in the mona_core Rust backend. Use when: adding a new artifact set, implementing 2-piece/4-piece effects, adding artifact team buffs, registering ArtifactSetName and ArtifactEffectConfig, configuring target-function auto mode, adding artifact metadata/icons/i18n, or fixing GOOD/YAS/Irminsul import compatibility. Keywords: 新建圣遗物, 圣遗物套装, ArtifactSetName, ArtifactTrait, ArtifactEffect, ArtifactEffectConfig, CONFIG2, CONFIG4, name_mona, GOOD, YAS, Irminsul, get_default_artifact_config, 套装特效, 自动模式.'
argument-hint: 'Artifact set name + 2-piece/4-piece effects + trigger/config, e.g. "Scarlet Proof: ATK +18%, trigger Stellar Swirl for CRIT and reaction DMG"'
---

# 新建与配置完整圣遗物套装

本流程覆盖三类任务：

1. **从零创建全新圣遗物套装**：后端效果、配置、元数据、图标、导入兼容和生成链；
2. **为套装增加全队 Buff 或新反应效果**；
3. **为角色目标函数配置自动模式默认套装状态**。

“血红之证 / Scarlet Proof”适合作为“装备者自身属性 + 特殊反应增伤 + 覆盖率”的参考；“炉火融炼之心 / Heart of the Furnace”适合作为“装备者效果 + 全队 Artifact Buff + 特殊反应增伤”的参考。

## 总原则

1. 先核对官方套装名、五个部位名、效果原文、图标 ID 和导入格式，再写代码。
2. 新套装枚举追加到末尾，不重排或重命名已有成员。
3. 固定 2 件套不依赖配置；触发率、层数、元素选择等动态 4 件套必须注册配置链。
4. 装备者效果与全队效果分开：`ArtifactEffect` 只作用于当前计算角色，全队效果通常另建 Artifact Buff。
5. ATK%/HP%/DEF% 使用 `add_*_percentage`，不要直接向 percentage 节点写原始比例。
6. `name_mona`、GOOD key、WASM 枚举和 YAS 导出名是不同命名层，必须逐一核对。
7. 默认先做最小 Rust 检查；不要主动执行 `npm run build`、微信构建或同步。

---

## 一、先判断任务范围

### A. 仅修现有套装自动模式

只需检查角色目标函数的 `get_default_artifact_config()` 和 `ArtifactEffectConfigBuilder`。无需重新创建套装。

### B. 给现有套装增加可配置效果

需要修改 `effect_config.rs`、套装 `CONFIG2/CONFIG4` 和效果读取逻辑。

### C. 从零创建全新套装

需要完成本文第二至第十部分。

### D. 套装包含全队增益

在 C 的基础上，额外创建 `buffs/buffs/artifact/{set}.rs` 并注册 Buff。

### E. 套装引入全新反应/伤害属性

不能只改套装文件。还要确认或扩展：

- `attribute/attribute_name.rs`；
- `damage/simple_damage_builder.rs`；
- `damage/complicated_damage_builder.rs`；
- 伤害结果、分析、DSL 和前端显示链。

已有反应属性则直接复用，不重复创建。

---

## 二、完整文件与注册点

```text
mona_core/src/artifacts/
├── artifact.rs                              # ArtifactSetName
├── artifact_trait.rs                        # ArtifactMetaData / ArtifactTrait
├── effect.rs                                # ArtifactEffect trait
├── effect_config.rs                         # 配置、可选接口、Builder
└── effects/
    ├── mod.rs                               # 模块声明和根级导出
    └── {snake_case}.rs                      # 2件/4件效果与元数据

可选全队 Buff：
mona_core/src/buffs/
├── buff_name.rs
├── buff_config.rs
└── buffs/artifact/
    ├── mod.rs
    └── {snake_case}.rs

元数据与图标：
mona_generate/src/utils/icon_hashmap.rs
mona_generate/templates/artifact_meta_template.js
src/assets/_gen_artifact.js                  # gen_meta 输出
src/i18n/generated/{zh-cn,en}.json           # gen_meta 输出

前端/导入兼容：
src/utils/converter.ts                       # name_mona → WASM enum
src/utils/goodConverter.ts                   # GOOD key → name_mona
sub/yas1/yas-genshin/src/artifact/artifact.rs
sub/yas1/yas-genshin/src/export/artifact/good.rs
sub/yas1/yas-genshin/src/export/artifact/mona_uranai.rs
sub/yas1/yas-genshin/src/export/artifact/mingyu_lab.rs
```

---

## 三、命名矩阵与派生宏约束

### 1. 新套装的统一命名标准

新增套装优先使用 Rust/WASM 同名的 PascalCase，参考“影中沉凝的幻灭”和“天之美赐”：

| 用途 | 影中沉凝的幻灭 | 天之美赐 | 规则 |
|---|---|---|---|
| Rust 枚举 / WASM 枚举 | `DisenchantmentInDeepShadow` | `HeavensGift` | PascalCase，必须是合法 Rust 标识符 |
| 文件 | `disenchantment_in_deep_shadow.rs` | `heavens_gift.rs` | snake_case |
| `ArtifactEffect` 结构 | `DisenchantmentInDeepShadowEffect` | `HeavensGiftEffect` | `{Set}Effect` |
| `ArtifactTrait` 标记类型 | `DisenchantmentInDeepShadow` | `HeavensGift` | 与枚举成员同名 |
| `name_mona` / 前端 key | `DisenchantmentInDeepShadow` | `HeavensGift` | 新套装默认与 WASM 同名 |
| GOOD `setKey` | `DisenchantmentInDeepShadow` | `HeavensGift` | 使用 GOOD 的 PascalCase key |
| YAS Mona 导出 | `DisenchantmentInDeepShadow` | `HeavensGift` | 使用 PascalCase |
| 明玉 key | `disenchantment_in_deep_shadow` | `heavens_gift` | 使用目标工具规定的 snake_case |

这样新套装从 YAS Mona 导出到 WASM 不需要额外的 `converter.ts` 映射。运行 `gen_meta` 后应看到：

```text
eng/name_mona: DisenchantmentInDeepShadow
name2:          DisenchantmentInDeepShadow

eng/name_mona: HeavensGift
name2:          HeavensGift
```

### 2. 历史套装的兼容规则

仓库中已经存在两种命名风格，不能为了统一外观而批量改名：

- 历史 Mona key：lower camel case，例如 `scarletProof`、`heartOfTheFurnace`；
- 新套装 Mona key：PascalCase，例如 `DisenchantmentInDeepShadow`、`HeavensGift`。

`name_mona` 是前端、本地存档、预设和导入 JSON 使用的稳定 key。已经发布的 key 不要更改，否则会使历史数据中的 `artifactsData[setName]` 查找失败。对于历史 lower camel case 套装，只在 WASM 边界增加映射：

```typescript
const nameMap = {
    "scarletProof": "ScarletProof",
    "heartOfTheFurnace": "HeartOfTheFurnace",
}
```

不要为了减少映射而修改 YAS 的历史 Mona 导出或迁移前端存档。新增套装才采用 PascalCase 标准。

### 3. 以历史套装血红之证为例

血红之证保留历史 lower camel case，不作为新增套装命名模板：

| 用途 | 值 |
|---|---|
| Rust 枚举 | `ArtifactSetName::ScarletProof` |
| 文件 | `scarlet_proof.rs` |
| 效果结构 | `ScarletProofEffect` |
| 标记类型 | `ScarletProof` |
| 配置字段 | `config_scarlet_proof` |
| Builder | `scarlet_proof(...)` |
| `name_mona` | `scarletProof`（历史格式） |
| GOOD key | `ScarletProof` |
| 明玉 key | `scarlet_proof` |

`ArtifactSetName` 使用 `#[derive(ArtifactData)]`。派生宏按枚举名生成：

```rust
ArtifactSetName::ScarletProof
    => crate::artifacts::effects::ScarletProof::create_effect(...)

ArtifactSetName::ScarletProof
    => crate::artifacts::effects::ScarletProof::META_DATA
```

因此必须保证：

- 枚举中存在 `ScarletProof`；
- `pub struct ScarletProof;` 实现 `ArtifactTrait`；
- `effects/mod.rs` 将它导出到 `crate::artifacts::effects::ScarletProof`；
- 标记类型名与枚举成员完全一致。

---

## 四、阶段 0：资料采集

至少记录以下信息及来源 URL、语言、日期：

- 套装中英文名；
- 五个部位的中英文名；
- 2 件套、4 件套完整原文；
- 最低/最高星级；
- 真实 `UI_RelicIcon_*` 套装 ID；
- 五个部位的官方图片 path/hash；
- 触发条件、持续时间、覆盖率、层数上限；
- 效果只作用装备者还是全队；
- 同名效果是否可叠加；
- GOOD `setKey`、Mona 内部名、明玉 key；
- YAS OCR 需要识别的五个中文部位名；
- Irminsul 游戏数据是否已包含正确英文名。

### 图标 ID 注意

`ArtifactMetaData.internal_id` 用于生成：

```text
花：UI_RelicIcon_{id}_4
羽：UI_RelicIcon_{id}_2
沙：UI_RelicIcon_{id}_5
杯：UI_RelicIcon_{id}_1
头：UI_RelicIcon_{id}_3
```

它必须是真实图标套装 ID，不能假定等于 Enka SetId、GOOD key 或其他数据库 ID。

---

## 五、阶段 1：注册 ArtifactSetName 与效果模块

### 1. 添加枚举

文件：`mona_core/src/artifacts/artifact.rs`

```rust
pub enum ArtifactSetName {
    // 已有套装……
    ScarletProof,
    HeartOfTheFurnace,
}
```

新成员通常追加到末尾。不要重排、插入旧成员之间或重命名已有成员，以降低序号和历史存档兼容风险。

### 2. 创建效果文件

文件：`mona_core/src/artifacts/effects/{snake_case}.rs`

```rust
use crate::artifacts::artifact_trait::{ArtifactMetaData, ArtifactTrait};
use crate::artifacts::effect::ArtifactEffect;
use crate::artifacts::{ArtifactSetName, effect_config::ArtifactEffectConfig};
use crate::attribute::attribute::AttributeCommon;
use crate::attribute::{Attribute, AttributeName};
use crate::character::character_common_data::CharacterCommonData;
use crate::common::item_config_type::{ItemConfig, ItemConfigType};

pub struct NewSetEffect {
    pub rate: f64,
}

impl<A: Attribute> ArtifactEffect<A> for NewSetEffect {
    fn effect2(&self, attribute: &mut A) {
        // 2 件套
    }

    fn effect4(&self, attribute: &mut A) {
        // 4 件套
    }
}

pub struct NewSet;

impl ArtifactTrait for NewSet {
    fn create_effect<A: Attribute>(
        config: &ArtifactEffectConfig,
        _: &CharacterCommonData,
    ) -> Box<dyn ArtifactEffect<A>> {
        Box::new(NewSetEffect {
            rate: config.config_new_set.rate,
        })
    }

    #[cfg(not(target_family = "wasm"))]
    const META_DATA: ArtifactMetaData = /* 见后文 */;

    #[cfg(not(target_family = "wasm"))]
    const CONFIG4: Option<&'static [ItemConfig]> = /* 见后文 */;
}
```

`ArtifactEffect` 提供 `effect1` 至 `effect5`。常规五星套装通常只实现 `effect2` 和 `effect4`；达到对应件数时框架自动调用。

### 3. 注册模块与根级导出

文件：`mona_core/src/artifacts/effects/mod.rs`

```rust
pub mod new_set;
pub use new_set::NewSet;
```

两项都需要，特别是根级 `pub use`，否则 `ArtifactData` 派生宏找不到类型。

---

## 六、阶段 2：实现 2 件套与 4 件套

### 1. 基础属性百分比

```rust
fn effect2(&self, attribute: &mut A) {
    attribute.add_atk_percentage("新套装2", 0.18);
}
```

必须导入 `AttributeCommon`。项目中 percentage 节点存储的是由基础属性换算后的绝对贡献，不是原始比例：

```rust
// 正确：+18% ATK
attribute.add_atk_percentage("来源", 0.18);

// 错误：只增加约 0.18 点攻击力
attribute.set_value_by(AttributeName::ATKPercentage, "来源", 0.18);
```

HP%/DEF% 同理使用 `add_hp_percentage` / `add_def_percentage`。固定攻击力才写 `ATKFixed`。

### 2. 普通增伤、暴击和精通

```rust
attribute.set_value_by(AttributeName::CriticalBase, "来源", 0.16 * self.rate);
attribute.set_value_by(AttributeName::BonusElementalSkill, "来源", 0.20 * self.rate);
attribute.set_value_by(AttributeName::ElementalMastery, "来源", 80.0 * self.rate);
```

确认描述对应的乘区，不要把“反应伤害提升”误写成普通元素伤害加成。

### 3. 特殊反应效果

血红之证参考：

```rust
fn effect4(&self, attribute: &mut A) {
    attribute.set_value_by(AttributeName::CriticalBase, "血红之证4", 0.16 * self.rate);
    attribute.set_value_by(AttributeName::EnhanceStellarSwirl, "血红之证4", 0.40 * self.rate);
}
```

炉火融炼之心参考：

```rust
fn effect4(&self, attribute: &mut A) {
    attribute.add_atk_percentage("炉火融炼之心4", 0.12 * self.rate);
    attribute.set_value_by(
        AttributeName::EnhanceStellarGlimmerReaction,
        "炉火融炼之心4",
        0.50 * self.rate,
    );
}
```

使用特殊属性前确认简单与复杂 DamageBuilder 都会消费该属性，并进入正确乘区。

### 4. 减抗/减防

`ArtifactEffect` 不直接修改 `Enemy`，而通过属性图：

```rust
attribute.set_value_by(AttributeName::ResMinusDendro, "深林的记忆4", 0.30 * self.rate);
attribute.set_value_by(AttributeName::DefMinus, "来源", value);
```

最终伤害计算会把敌人基础抗性与属性图中的减抗合并。

### 5. 多元素配置

按元素集合遍历并使用：

```rust
let name = AttributeName::bonus_name_by_element(element);
attribute.set_value_by(name, "来源", bonus);
```

可参考 `scroll_of_the_hero_of_cinder_city.rs`。元素选择字段通常需要专属 Config 类型。

---

## 七、阶段 3：注册 ArtifactEffectConfig

文件：`mona_core/src/artifacts/effect_config.rs`

有动态触发率、层数、元素等参数时，必须检查以下五处。固定无条件效果可以不新增配置。

### 1. 配置结构体

简单覆盖率优先复用：

```rust
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ConfigRate {
    pub rate: f64,
}

impl Default for ConfigRate {
    fn default() -> Self {
        ConfigRate { rate: 0.0 }
    }
}
```

复杂配置才创建专属结构：

```rust
#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct ConfigNewSet {
    pub rate: f64,
    pub stack: f64,
}
```

### 2. 完整后端配置 `ArtifactEffectConfig`

```rust
pub struct ArtifactEffectConfig {
    // ...
    pub config_new_set: ConfigRate,
}
```

### 3. 可缺省接口 `ArtifactConfigInterface`

真实类型名是 `ArtifactConfigInterface`，不是 `ArtifactEffectConfigOptional`：

```rust
pub struct ArtifactConfigInterface {
    // ...
    pub config_new_set: Option<ConfigRate>,
}
```

### 4. `ArtifactConfigInterface::to_config`

```rust
config_new_set: self.config_new_set.unwrap_or_default(),
```

遗漏此处会导致前端传入配置被丢弃。

### 5. Builder 方法

```rust
pub fn new_set(&mut self, rate: f64) -> &mut Self {
    self.config.config_new_set.rate = rate;
    self
}
```

Builder 供目标函数自动模式使用。不要在文档中维护“全部 Builder 方法”静态清单；直接搜索当前 `effect_config.rs`，因为方法会持续增加，且少数历史方法名不完全等于套装名。

### 两种默认值不能混淆

- `ConfigRate::default().rate = 0.0`：后端缺省时效果未触发；
- `ItemConfigType::Float.default = 1.0`：用户打开手动配置时的建议显示值。

固定 2 件套即使动态配置默认为 0 仍会生效；只有依赖 rate/stack/element 的部分会归零。

---

## 八、阶段 4：ArtifactMetaData、CONFIG 与图标

### 1. 元数据

```rust
#[cfg(not(target_family = "wasm"))]
const META_DATA: ArtifactMetaData = ArtifactMetaData {
    name: ArtifactSetName::NewSet,
    name_mona: "newSet",
    name_locale: locale!(zh_cn: "新套装", en: "New Set"),
    flower: Some(locale!(zh_cn: "生之花", en: "Flower")),
    feather: Some(locale!(zh_cn: "死之羽", en: "Plume")),
    sand: Some(locale!(zh_cn: "时之沙", en: "Sands")),
    goblet: Some(locale!(zh_cn: "空之杯", en: "Goblet")),
    head: Some(locale!(zh_cn: "理之冠", en: "Circlet")),
    star: (4, 5),
    effect1: None,
    effect2: Some(locale!(zh_cn: "……", en: "...")),
    effect3: None,
    effect4: Some(locale!(zh_cn: "……", en: "...")),
    effect5: None,
    internal_id: 20000,
};
```

`name_mona` 是前端/存档内部 key，不等同于 Rust 枚举名。一旦发布不要随意更改。新套装使用 PascalCase；历史套装按原 key 保持兼容。

### 2. 手动配置元数据

```rust
#[cfg(not(target_family = "wasm"))]
const CONFIG4: Option<&'static [ItemConfig]> = Some(&[
    ItemConfig {
        name: "rate",
        title: locale!(zh_cn: "效果覆盖率", en: "Buff Uptime Ratio"),
        config: ItemConfigType::Float {
            min: 0.0,
            max: 1.0,
            default: 1.0,
        },
    },
]);
```

`ItemConfig.name` 必须与配置结构字段完全一致。2 件套需要参数时使用 `CONFIG2`。

### 3. 图标映射

在 `mona_generate/src/utils/icon_hashmap.rs` 的 `ICON_PATH_MAP` 中加入五个真实 path：

```rust
("UI_RelicIcon_20000_4", "directory/flower_hash"),
("UI_RelicIcon_20000_2", "directory/feather_hash"),
("UI_RelicIcon_20000_5", "directory/sand_hash"),
("UI_RelicIcon_20000_1", "directory/goblet_hash"),
("UI_RelicIcon_20000_3", "directory/head_hash"),
```

优先使用官方养成计算器或其他可核实官方资源的 path/hash。不要用错误部位顺序，也不要把临时远程 URL 长期写入生成模板。

### 4. i18n 与元数据生成

所有套装名、五部位、效果和配置标题均通过 `locale!()` 自动收集。不要手工编辑：

```text
src/i18n/generated/zh-cn.json
src/i18n/generated/en.json
```

`npm run gen_meta` 会更新：

```text
src/assets/_gen_artifact.js
src/i18n/generated/zh-cn.json
src/i18n/generated/en.json
```

生成后确认 `_gen_artifact.js` 中存在正确的 `name_mona`、Rust `name2`、五个图标、效果和 config。

---

## 九、阶段 5：全队 Artifact Buff（按需）

`ArtifactEffect` 只修改装备者当前计算中的属性。若描述包含“队伍中附近所有角色”，通常还需独立 Artifact Buff。

以炉火融炼之心为例：

```text
mona_core/src/buffs/buffs/artifact/heart_of_the_furnace.rs
BuffName::HeartOfTheFurnace4
BuffConfig::HeartOfTheFurnace4 { rate: f64 }
BuffHeartOfTheFurnace4
```

效果文件只放队友应获得的部分：

```rust
impl<A: Attribute> Buff<A> for BuffHeartOfTheFurnace4 {
    fn change_attribute(&self, attribute: &mut A) {
        attribute.set_value_by(
            AttributeName::EnhanceStellarGlimmerReaction,
            "buff「炉火融炼之心4」",
            0.50 * self.rate,
        );
    }
}
```

完整注册：

1. `buff_name.rs` 添加枚举；
2. `buff_config.rs` 添加配置；
3. 创建 `buffs/artifact/{set}.rs`；
4. `buffs/artifact/mod.rs` 添加 `pub mod` 和 `pub use`。

命名遵循：

```text
BuffName::HeartOfTheFurnace4
→ pub struct BuffHeartOfTheFurnace4
```

注意避免重复计算：装备者自身套装效果和手动队伍 Buff 是独立来源。测试装备者本人时，不应无条件再叠加同名队伍 Buff；“同名效果不可叠加”需要由使用方式或更高层逻辑保证。

---

## 十、阶段 6：GOOD、前端、YAS 与 Irminsul 兼容

### 1. 前端内部名 → WASM 枚举

文件：`src/utils/converter.ts`

如果历史 `name_mona` 与 Rust 枚举字符串不同，必须添加：

```typescript
const nameMap = {
    "scarletProof": "ScarletProof",
    "heartOfTheFurnace": "HeartOfTheFurnace",
}
```

未知值会原样返回；省略历史映射可能把 camelCase 名直接传给 serde，导致无法解析 `ArtifactSetName`。新套装如果严格遵循 PascalCase，则不需要新增映射，但仍必须检查 `name_mona`、生成的 `name2` 和 Rust 枚举是否一致。

### 2. GOOD 导入

文件：`src/utils/goodConverter.ts`

```typescript
"ScarletProof": "scarletProof",
"HeartOfTheFurnace": "heartOfTheFurnace",
```

左侧是 GOOD PascalCase `setKey`，右侧是 `name_mona`。

### 3. YAS 套装枚举与识别

文件：`sub/yas1/yas-genshin/src/artifact/artifact.rs`

新增套装需要同时完成以下链路：

1. YAS 自己的 `ArtifactSetName` 枚举；
2. `ArtifactSetName::from_zh_cn`：五个中文部位名都映射到套装；
3. `ArtifactSlot::from_zh_cn`：每个中文部位名映射到 Flower/Feather/Sand/Goblet/Head。

YAS 的识别输入来自 OCR，`from_zh_cn` 会先移除空白，因此应按游戏内五个部位的完整中文名称添加匹配。需要同时考虑实际可能出现的文字差异：

- 简体/繁体字，例如 `荣` / `榮`、`观` / `觀`；
- 游戏名称中的异体或 OCR 常见误识别；
- 同一部位名是否在不同游戏语言下走了不同识别入口。

套装识别与部位识别必须使用完全相同的部位名称集合。只添加 `ArtifactSetName::from_zh_cn` 而漏掉 `ArtifactSlot::from_zh_cn`，会导致套装已经识别但部位为空，最终导入失败或落入错误部位。

建议按以下顺序实现并检查：

```text
五个游戏内中文部位名
    → ArtifactSetName::from_zh_cn
    → ArtifactSlot::from_zh_cn
    → ArtifactSetName / ArtifactSlot
```

不要只添加套装总名；YAS 扫描结果通常拿到的是部件名称，不是套装名称。

### 4. YAS 导出格式

YAS 为不同目标格式提供独立导出函数，不能用一个格式的名称直接代替其他格式。至少核对：

- `export/artifact/good.rs::to_good()`：GOOD 的 `setKey`；
- `export/artifact/mona_uranai.rs::to_mona()`：Mona/前端 `setName`；
- `export/artifact/mingyu_lab.rs`：明玉使用的套装 key。

对于遵循新标准的套装，推荐：

```text
export/artifact/good.rs          → DisenchantmentInDeepShadow
export/artifact/mona_uranai.rs   → DisenchantmentInDeepShadow
export/artifact/mingyu_lab.rs    → disenchantment_in_deep_shadow
```

这三个值只是说明“影中沉凝的幻灭”的新套装命名方式；实际新增套装仍必须按第三方格式的当前规范填写。不要凭命名规律编造第三方格式不支持的 key。历史套装如血红之证仍按既有 `ScarletProof` / `scarlet_proof` 格式兼容。

`to_mona()` 的命名规则：

- 新套装使用与 Rust/WASM 枚举一致的 PascalCase，通常不需要 `converter.ts` 映射；
- 已发布的历史套装如果已有 lower camel case Mona key，必须保留原值，例如 `scarletProof`、`heartOfTheFurnace`；
- 历史 key 与 WASM 枚举不一致时，在主项目 `src/utils/converter.ts` 增加边界映射，不要为了减少映射而修改旧 YAS 导出和前端存档。

新增 YAS 套装后应至少做一次实际导出检查：

1. OCR/扫描能识别五个部位；
2. Mona JSON 的 `setName` 能被前端 `artifactsData` 找到；
3. GOOD JSON 的 `setKey` 能被 `goodConverter.ts` 转换；
4. 明玉 key 符合明玉当前格式；
5. Mona JSON 经过 `converter.ts` 转换后，WASM 不出现 `unknown variant`。

YAS 修改后的验证命令应使用 YAS 自己的 workspace/package 配置执行针对性检查，例如：

```text
cargo check --manifest-path sub/yas1/Cargo.toml
```

如果 YAS 子仓库的实际 manifest 路径不同，以 `sub/yas1/Cargo.toml` 或其 package 文档为准；不要因为主仓库其他无关 crate 的错误扩大修改范围。

### 5. Irminsul

Irminsul 通常从构建期游戏数据取得英文套装名并转换 GOOD key，不需要手写套装 match。需要：

- 确认其游戏数据包含新套装和正确英文名；
- 重新编译以嵌入新数据；
- 导出 GOOD JSON，核对 `setKey`；
- 确保前端 `goodConverter.ts` 能识别。

若缓存旧游戏数据，应按仓库更新文档清理并重新生成，不要只改前端映射掩盖数据过期。

---

## 十一、阶段 7：角色自动模式配置

### 数据流

```text
前端 artifactEffectMode == "auto"
  → artifact_config = null
  → WASM 收到 None
  → target_function.get_default_artifact_config(...)
  → ArtifactEffectConfig
  → 实际装备达到件数时创建并应用套装效果
```

手动模式则直接使用前端配置。

### 目标函数配置

```rust
use crate::artifacts::effect_config::{
    ArtifactEffectConfig,
    ArtifactEffectConfigBuilder,
};

fn get_default_artifact_config(
    &self,
    _team_config: &TeamQuantization,
) -> ArtifactEffectConfig {
    ArtifactEffectConfigBuilder::new()
        .heart_of_the_furnace(1.0)
        .build()
}
```

原则：

- 只为能可靠触发效果的目标函数设置非零默认值；
- 覆盖率或层数根据该目标函数的实际轮转估算；
- Builder 配置不会强制佩戴套装，未凑够件数时不会应用；
- 可以同时配置多个候选套装；
- 需要队伍信息时读取 `team_config`，否则命名为 `_team_config`；
- 不要因为“新套装已存在”就给所有角色统一设置 `1.0`。

`Default::default()` 不会让固定 2/4 件效果全部失效；只会使依赖 rate、stack、元素选择等配置的动态部分按缺省值归零。

---

## 十二、验证顺序

### 1. 静态核对

确认：

- `ArtifactSetName` 已追加；
- 效果模块已声明并根级导出；
- 标记类型实现 `ArtifactTrait`；
- `effect_config.rs` 五个注册点齐全；
- `CONFIG2/CONFIG4.name` 与配置字段一致；
- `name_mona`、GOOD、WASM、YAS 命名链完整；
- `internal_id` 和五个图片 path 顺序正确；
- 有全队效果时已创建 Artifact Buff；
- 有特殊反应时两个 DamageBuilder 都消费对应属性。

### 2. 最小 Rust 检查

优先执行：

```text
cargo check --manifest-path mona_core/Cargo.toml --lib
cargo check --manifest-path mona_generate/Cargo.toml --bin gen_meta
cargo check --manifest-path mona_wasm/Cargo.toml
```

YAS 有修改时，按其 workspace/package 结构执行针对性 `cargo check`。不要因根 workspace 的历史无关 bin 错误扩大修改范围。

### 3. 生成元数据

需要更新前端数据时执行：

```text
npm run gen_meta
```

这是写文件操作。运行后核对 `_gen_artifact.js` 和两份生成 i18n。

### 4. WASM

明确需要更新前端计算包时执行：

```text
npm run build:wasm
```

仓库标准脚本以 `package.json` 当前定义为准，不要写死自定义 `wasm-pack --target` 参数。

### 5. 不得主动执行

除非用户明确命令，不执行：

```text
npm run build
npm run build:all
npm run build:wasm:wx
npm run build:wasm:wx:nosimd
npm run sync:wx
```

也不要主动运行 Tauri 打包、微信小程序构建或跨仓库同步。

### 6. 人工验收矩阵

- 2 件：只生效 `effect2`；
- 4 件：同时生效 `effect2 + effect4`；
- 覆盖率/层数测试 0、部分、满值；
- 自动模式使用目标函数默认值；
- 手动模式覆盖自动值；
- 未装备该套装时 Builder 配置无效果；
- ATK%/HP%/DEF% 按基础值换算；
- 特殊反应增伤进入正确乘区；
- 减抗与不同敌人基础抗性正确组合；
- 全队 Buff 与装备者自身效果不错误重复；
- 套装名、五部位、效果和图标正常显示；
- GOOD 导入成功；
- YAS 能识别套装和部位，并正确导出 Mona/GOOD；
- Irminsul GOOD `setKey` 正确；
- 旧存档和预设中的 `name_mona` 仍能解析；
- WASM 不出现 `unknown variant`。

---

## 十三、常见错误

### `could not find NewSet in effects`

- 忘记 `pub mod new_set;`；
- 忘记 `pub use new_set::NewSet;`；
- 标记类型名与 `ArtifactSetName` 不一致。

### 手动配置显示但计算不生效

检查 `effect_config.rs`：

- `ArtifactEffectConfig`；
- `ArtifactConfigInterface`；
- `to_config()`；
- `create_effect()` 是否读取正确字段；
- `CONFIG4.name` 是否和字段一致。

### 自动模式动态效果为 0

目标函数返回了默认配置，或 Builder 方法缺失/未调用。为该目标函数设置合理的覆盖率或层数。

### 固定 2 件套也被误认为需要 rate

固定效果直接写在 `effect2`，不乘 `rate`。默认配置为 0 只影响动态部分。

### ATK +18% 只增加了约 0.18

错误地直接写了 `AttributeName::ATKPercentage`。应使用 `add_atk_percentage`。

### GOOD 导入后 WASM `unknown variant`

通常是只添加了 `goodConverter.ts`，却漏了 `converter.ts` 的 `name_mona → ArtifactSetName` 映射。

### YAS 能识别套装却不知道部位

只更新了 `ArtifactSetName::from_zh_cn`，漏了 `ArtifactSlot::from_zh_cn`。

### 图标部位错位

检查固定后缀：花 4、羽 2、沙 5、杯 1、头 3，并确认 `internal_id` 是图标套装 ID。

### 全队效果只对装备者生效

`ArtifactEffect` 只影响当前角色。需要额外创建 Artifact Buff，并在队友计算中启用。

---

## 十四、最终标准化清单

- [ ] 已记录套装、五部位、效果、图标和导入格式来源
- [ ] `ArtifactSetName` 已追加且未重排旧成员
- [ ] `{Set}Effect` 与 `{Set}` 已实现
- [ ] `effects/mod.rs` 已声明并根级导出
- [ ] 2 件/4 件使用正确 Attribute 和乘区
- [ ] ATK%/HP%/DEF% 使用 `add_*_percentage`
- [ ] 动态效果已完成 `effect_config.rs` 五处注册
- [ ] `CONFIG2/CONFIG4` 与配置字段一致
- [ ] `ArtifactMetaData`、五部位、星级、效果和 `internal_id` 正确
- [ ] 五个官方图标 path/hash 与部位顺序正确
- [ ] 全队效果已按需创建 Artifact Buff
- [ ] 新反应属性已在简单/复杂 DamageBuilder 中正确消费
- [ ] `name_mona → WASM enum` 转换已检查
- [ ] GOOD 导入映射已添加
- [ ] YAS 套装、部位及各导出格式已更新
- [ ] Irminsul 游戏数据和 GOOD `setKey` 已核对
- [ ] 推荐角色的自动模式 Builder 配置合理
- [ ] `cargo check --manifest-path mona_core/Cargo.toml --lib` 通过
- [ ] 按需执行 `npm run gen_meta` 并核对生成文件
- [ ] 按需构建 WASM；未擅自执行前端生产构建或微信同步
