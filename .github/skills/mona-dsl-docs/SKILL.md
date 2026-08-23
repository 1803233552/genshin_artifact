---
name: mona-dsl-docs
description: '面向外部用户讲解并生成 MONA-DSL。Use when: 编写 DSL、解释 DSL 语法、排查 DSL 写法报错、精炼 DSL 教程、给出可直接复制的角色伤害/属性/反应示例。Keywords: DSL, MONA-DSL, dmg, prop, result, 元素反应, 月绽放, 月感电, 月结晶, transformative, target function.'
argument-hint: '需求示例："帮我写一个月绽放 DSL"'
---

# MONA-DSL 外部使用 Skill

这个 skill 只面向“写 DSL 的人”。

目标：
- 直接生成可复制的 MONA-DSL
- 用最少规则解释 DSL 怎么写
- 遇到报错时，优先给出正确写法

---

## 输出原则

回答 DSL 问题时，优先按这个顺序输出：

1. 先给能直接复制的 DSL 代码
2. 再给简短规则说明
3. 如果容易写错，再补一个“错误 / 正确”对照

默认不要长篇解释。

---

## 角色技能列表动态读取规则

当用户要求“帮某个角色写 DSL”时，遵循以下规则：

1. **优先读取角色技能列表，再写 DSL**
	- 角色技能列表不是手写固定表，而是**动态读取**出来的
	- 读取时应从角色元数据与技能枚举数据中组合得到每个角色的可用技能
	- 一个角色的技能列表通常由：角色基础信息、技能枚举、各类 `skillMap` 映射共同组成
	- 相关文件位置可直接写明：
	  - 角色元数据：`src/assets/_gen_character`
	  - 技能枚举数据：`src/assets/_gen_damage_enums`
	  - 文档页组装逻辑：`src/pages/MonaPlaygroundPage/DSLDocumentation.vue`
2. **不要臆造技能名**，必须以角色技能列表中的实际技能名为准
3. 如果用户只给了角色名，没有给具体技能名：
	- 先列出该角色可用技能名
	- 再根据用户描述挑选最接近的技能生成 DSL
4. 如果用户给的是中文描述而不是技能变量名：
	- 先在角色技能列表里匹配中文技能说明
	- 再转换成正确的 DSL 技能名
5. 如果找不到完全对应的技能：
	- 明确说“未找到完全对应技能”
	- 给最接近的候选项
	- 不要硬写一个不存在的技能名

动态读取时的判断规则：
- 先枚举角色列表
- 再定位目标角色
- 再读取该角色对应的技能枚举集合
- 再结合该角色的 `skillMap1`、`skillMap2`、`skillMap3` 等映射，整理出最终展示给用户的技能列表
- 如果某个技能有参数，还要同时保留参数信息，避免只拿到技能名却不知道怎么调用

如果需要准确追踪“技能列表到底从哪里来”，优先看：
- `src/pages/MonaPlaygroundPage/DSLDocumentation.vue` 中的角色列表与技能列表组装逻辑
- `src/assets/_gen_character` 中的角色基础信息与技能映射
- `src/assets/_gen_damage_enums` 中的技能枚举定义

输出建议：
- 先给最终可复制 DSL
- 如有必要，再补一句“本次使用的技能名是 xxx”

---

## 一、最核心的三种写法

### 1. 声明技能伤害

```text
dmg 变量名 = 角色名.技能名
```

带参数时：

```text
dmg 变量名 = 角色名.技能名({ 参数名: 值 })
```

示例：

```text
dmg skill = Ganyu.Charged3
result = skill.normal.e
```

```text
dmg ca = HuTao.Charged({ after_e: true })
result = ca.vaporize.e
```

---

### 2. 读取角色属性

```text
prop 变量名 = 角色名.属性名
```

示例：

```text
prop atk = Ganyu.atk
result = atk
```

常见属性：
- `atk` — 完整面板攻击力（含二次转换：尼可虚己之赐 / 伊涅芙 / 赤沙之杖等）
- `atk_excl` — 排除二次转换的攻击力（= ATKBase + ATK% + ATKFixed），复刻角色目标函数时使用
- `def`
- `hp`
- `em` — 完整面板元素精通（含 ElementalMasteryExtra：纳西妲 / 砂糖 / 圣显之钥 / 伊涅芙等隔离精通）
- `em_excl` — 仅 ElementalMastery 主链路（不含 Extra）
- `recharge`
- `crit0` — 「底」暴击率（`AttributeName::CriticalBase`，不含特定技能/天赋临时加成）
- `cd0` — 「底」暴击伤害（`AttributeName::CriticalDamageBase`，不含特定技能/天赋临时加成）
- `heal`

---

### 3. 最终结果必须写到 `result`

```text
total = a + b
result = total
```

规则：
- 中间变量可以自己取名
- 最终输出必须赋值给 `result`

---

## 二、伤害读取方式

### 直伤 / 暴击 / 非暴击

- `.e`：期望伤害
- `.c`：暴击伤害
- `.n`：非暴击伤害

常见写法：

```text
result = skill.normal.e
result = skill.normal.c
result = skill.normal.n
```

---

### 增幅 / 激化反应

常见写法：

- `skill.melt.e`
- `skill.vaporize.e`
- `skill.aggravate.e`
- `skill.spread.e`

示例：

```text
dmg charged = Ganyu.Charged3
result = charged.melt.e
```

```text
dmg ca = HuTao.Charged({ after_e: true })
result = ca.vaporize.e
```

---

## 三、月曜反应写法

### 1. 月绽放

常用后缀：
- `.direct_moonbloom.e`
- `.moonbloom.e`
- `.mb.e`
- `.dmb.e`

规则：
- 月绽放**只有直伤类型**
- `direct_moonbloom` 和 `moonbloom` 可按同义理解
- `.mb` / `.dmb` 是直伤月绽放的简写
- 直伤月绽放只存在于**部分角色的特定技能**，不是所有技能都有

示例：

```text
dmg s = Nefer.IllusionShadow1
result = s.moonbloom.e
```

---

### 2. 月感电

常用后缀：
- `.moonelectro.e`
- `.me.e`
- `.direct_moonelectro.e`
- `.dme.e`

规则：
- 月感电分为**反应月感电**和**直伤月感电**
- `.moonelectro` / `.me` 表示反应月感电
- `.direct_moonelectro` / `.dme` 表示直伤月感电
- 直伤月感电只存在于**部分角色的特定技能**，不是通用写法

示例：

```text
dmg talent = Ineffa.TalentOverclocking
result = talent.me.e
```

如果要写直伤月感电：

```text
dmg talent = Ineffa.TalentOverclocking
result = talent.dme.e
```

---

### 3. 月结晶

常用后缀：
- `.mooncrystallize.e`
- `.mc.e`
- `.direct_mooncrystallize.e`
- `.dmc.e`

规则：
- 月结晶分为**反应月结晶**和**直伤月结晶**
- `.mooncrystallize` / `.mc` 表示反应月结晶
- `.direct_mooncrystallize` / `.dmc` 表示直伤月结晶
- 直伤月结晶只存在于**部分角色的特定技能**，不是通用写法

示例：

```text
dmg s = Xilonen.Normal4
result = s.mooncrystallize.e
```

---

## 四、剧变反应写法

剧变反应使用 `transformative`：

```text
dmg trans = 角色名.transformative
```

示例：

```text
dmg trans = Amber.transformative
result = trans.overload
```

常见可用反应：
- `.swirl_cryo`
- `.swirl_pyro`
- `.swirl_electro`
- `.swirl_hydro`
- `.overload`
- `.electro_charged`
- `.superconduct`
- `.shatter`
- `.burning`
- `.crystallize`
- `.bloom`
- `.hyperbloom`
- `.burgeon`

---

## 五、最常见的完整示例

### 示例 1：单个技能直伤

```text
dmg skill = Ganyu.Charged3
result = skill.normal.e
```

### 示例 2：带参数的蒸发

```text
dmg ca = HuTao.Charged({ after_e: true })
result = ca.vaporize.e
```

### 示例 3：月绽放

```text
dmg s = Nefer.IllusionShadow1
result = s.moonbloom.e
```

### 示例 4：月感电

```text
dmg talent = Ineffa.TalentOverclocking
result = talent.moonelectro.e
```

### 示例 4b：直伤月感电

```text
dmg talent = Ineffa.TalentOverclocking
result = talent.direct_moonelectro.e
```

### 示例 4c：直伤月绽放

```text
dmg skill = Lauma.SkillPress
result = skill.direct_moonbloom.e
```

### 示例 5：读取属性

```text
prop em = Nahida.em
result = em
```

### 示例 6：多个技能求和

```text
dmg charged = Ganyu.Charged3
dmg bloom = Ganyu.Charged4
dmg burst = Ganyu.Q1

result = charged.normal.e * 3 + bloom.normal.e * 3 + burst.normal.e
```

---

## 六、高频报错处理

### 1. `skill.e` 报错

原因通常是：
- 这个技能没有普通伤害
- 它只能通过反应后缀访问
- 月曜直伤/反应类型写错了

错误：

```text
dmg skill = Ineffa.TalentOverclocking
result = skill.e
```

正确：

```text
dmg skill = Ineffa.TalentOverclocking
result = skill.moonelectro.e
```

---

### 2. 蒸发 / 融化访问报错

原因通常是：
- 技能缺少状态参数
- 没有正确附魔

错误：

```text
dmg ca = HuTao.Charged
result = ca.vaporize.e
```

正确：

```text
dmg ca = HuTao.Charged({ after_e: true })
result = ca.vaporize.e
```

---

### 3. 多段技能少算

默认要先按“单段”理解。
如果技能会触发多次，通常手动乘段数。

示例：

```text
dmg clean = Columbina.MoondewCleanse
result = clean.mb.e * 3
```

---

## 七、将默认目标函数同步到 DSL 文档

新增或修改角色默认目标函数后，如果项目要求提供可复制的 DSL 示例，应同步更新：

```text
src/pages/MonaPlaygroundPage/DSLDocumentation.vue
```

目标函数示例维护在：

```text
const targetFunctionDSLs = ref<TargetFunctionDSLInfo[]>([ ... ])
```

### 同步流程

1. 读取角色的 Rust 默认目标函数，确认实际计算公式：
	- `mona_core/src/target_functions/target_functions/<element>/<character>_default.rs`
2. 读取角色实现，核对真实技能枚举：
	- `mona_core/src/character/characters/<element>/<character>.rs`
	- 必须使用 `damage_enum!` 中存在且已进入 `SKILL_MAP` 的名称。
3. 将 Rust 中每个 `Character::damage(...)` 转换为 DSL 的 `dmg` 声明。
4. 将 `.normal.expectation` 转换为 `.normal.e`；其他伤害类型按实际公式选择对应后缀。
5. 将 Rust 中的次数、权重和加法结构原样转换到 `result`，不要凭描述重新设计公式。
6. 在 `targetFunctionDSLs` 中新增包含以下字段的对象：
	- `charName`：角色内部英文名
	- `charChs`：中文名
	- `title`：目标函数标题
	- `description`：公式作用和可调参数说明
	- `code`：可直接复制执行的 DSL
7. 修改后检查 `DSLDocumentation.vue` 的 Vue/TypeScript 诊断。

### 命座与条件分支

DSL 示例不能直接读取当前角色命座时，不要假装可以自动判断。应将 Rust 中的命座分支展开为普通 DSL 参数，并在注释和 `description` 中写明如何调整。

常见转换：

```rust
let count = if constellation >= 2 { 10.0 } else { 7.0 };
```

转换为：

```text
attack_count = 7 // 二命及以上改为 10
```

可选伤害或治疗使用 0/1 开关：

```text
c4_enabled = 0 // 四命及以上改为 1
result = base + extra * c4_enabled
```

### 阿罗夏默认目标函数示例

Rust 公式：

```text
E + attack_count × (QField + QTugarin)
  + attack_count × (QTugarinHeal + C4TugarinHeal)
```

对应 DSL：

```text
// 0-1命：attack_count = 7，c4_enabled = 0
// 2-3命：attack_count = 10，c4_enabled = 0
// 4命及以上：attack_count = 10，c4_enabled = 1
attack_count = 7
c4_enabled = 0

dmg e = Alyosha.EPress
dmg field = Alyosha.QField
dmg tugarin = Alyosha.QTugarin
dmg heal = Alyosha.QTugarinHeal
dmg c4_heal = Alyosha.C4TugarinHeal

result = e.normal.e
		 + attack_count * (field.normal.e + tugarin.normal.e)
		 + attack_count * (heal.normal.e + c4_heal.normal.e * c4_enabled)
```

注意：如果 Rust 目标函数已经根据命座自动排除四命治疗，DSL 示例必须通过 `c4_enabled` 保持同样语义，不能默认把未解锁命座的效果计入。

---

## 八、回答用户时的推荐模板

如果用户说“帮我写一个 DSL”，优先按下面格式输出：

### 写法

```text
这里放可直接复制的 DSL
```

### 说明

- 1 句话解释每个变量
- 1 句话说明为什么用这个后缀
- 如果有坑，再补 1 句提醒

---

## 九、一页速记版

```text
// 声明技能
dmg skill = Ganyu.Charged3

// 读取伤害
result = skill.normal.e
```

```text
// 带参数技能
dmg ca = HuTao.Charged({ after_e: true })
result = ca.vaporize.e
```

```text
// 读取属性
prop em = Nahida.em
result = em
```

```text
// 剧变反应
dmg trans = Amber.transformative
result = trans.overload
```

规则速记：
- `dmg`：声明伤害对象
- `prop`：声明角色属性
- `result`：最终结果
- `.e/.c/.n`：期望 / 暴击 / 非暴击
- 月绽放只有直伤类型：`.direct_moonbloom` / `.moonbloom` / `.mb` / `.dmb`
- 月感电、月结晶区分反应和直伤两类
- 直伤月绽放 / 直伤月感电 / 直伤月结晶只存在于部分角色的特定技能
- 报错优先检查：是否缺反应后缀、是否把直伤和反应写混、是否缺参数、是否要手动乘段数
