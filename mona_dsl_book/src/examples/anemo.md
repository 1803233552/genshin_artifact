# 风系角色

## 法尔伽-北风之龙
```dsl
// 技能伤害定义
dmg e = Varka.E
dmg m1 = Varka.ModeNormal1
dmg m2_1 = Varka.ModeNormal2_1
dmg m2_2 = Varka.ModeNormal2_2
dmg m3_1 = Varka.ModeNormal3_1
dmg m3_2 = Varka.ModeNormal3_2
dmg m4_1 = Varka.ModeNormal4_1
dmg m4_2 = Varka.ModeNormal4_2
dmg m5_1 = Varka.ModeNormal5_1
dmg m5_2 = Varka.ModeNormal5_2
dmg se1 = Varka.SpecialE1
dmg se2 = Varka.SpecialE2
dmg q1 = Varka.Q1
dmg q2 = Varka.Q2

// 期望伤害公式：E + (狂飙突进1-5 + 四风将起) * 2 + Q1 + Q2
result = e.normal.e + (
    m1.normal.e + m2_1.normal.e + m2_2.normal.e + 
    m3_1.normal.e + m3_2.normal.e + 
    m4_1.normal.e + m4_2.normal.e + 
    m5_1.normal.e + m5_2.normal.e + 
    se1.normal.e + se2.normal.e
) * 2 + q1.normal.e + q2.normal.e
```

## 布伦妮-默认（4000 攻击力优先）
布伦妮是辅助型角色，天赋「振铃同心」要求 4000 攻击力才能拉满加成。
因此默认目标函数采取**先把攻击力堆到 4000、再考虑伤害**的策略。

```dsl
// 技能伤害定义：E1 + Q1 + Q2 + 四元素裁魔锤
dmg e1 = Prune.E1
dmg q1 = Prune.Q1
dmg q2 = Prune.Q2
dmg h1 = Prune.A1HammerPyro
dmg h2 = Prune.A1HammerHydro
dmg h3 = Prune.A1HammerCryo
dmg h4 = Prune.A1HammerElectro

// 总伤害
prop atk = Prune.atk
dmg_total = e1.normal.e + q1.normal.e + q2.normal.e
          + h1.normal.e + h2.normal.e + h3.normal.e + h4.normal.e

// 4000 攻击力优先：低于 4000 时按 (atk/4000)^2 折扣伤害
//                 高于 4000 时伤害全额计入；同时 atk 项作为梯度引导
atk_factor = min(atk / 4000, 1)
result = dmg_total * atk_factor * atk_factor + atk
```

策略说明：
- `atk_factor = min(atk/4000, 1)` 把攻击力归一化到 [0, 1]
- 平方放大低 ATK 区段的惩罚（2000 ATK 时只拿到 25% 伤害分）
- 加上 `atk` 线性项保证优化器在伤害还很低时也能感知 ATK 提升的梯度
- 4000 攻击力达成后，攻击力继续涨只贡献线性收益（A4 已封顶）
