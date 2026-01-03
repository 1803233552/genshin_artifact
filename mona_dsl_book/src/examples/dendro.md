# 草系角色与月曜反应

## 奈芙尔-月绽放幻戏循环
```
// E技能伤害(2次)
dmg skill = Nefer.Skill({ veil_stacks: 3.0 })
skill_total = skill.normal.e * 2

// 幻戏自身-普通伤害
dmg illusion_self1 = Nefer.IllusionSelf1({ veil_stacks: 3.0 })
dmg illusion_self2 = Nefer.IllusionSelf2({ veil_stacks: 3.0 })

// 幻戏虚影-月绽放伤害(草+水反应)
dmg illusion_shadow1 = Nefer.IllusionShadow1({ veil_stacks: 3.0 })
dmg illusion_shadow2 = Nefer.IllusionShadow2({ veil_stacks: 3.0 })
dmg illusion_shadow3 = Nefer.IllusionShadow3({ veil_stacks: 3.0 })

// 单次幻戏循环伤害
illusion_combo = illusion_self1.normal.e + 
                 illusion_self2.normal.e + 
                 illusion_shadow1.moonbloom.e + 
                 illusion_shadow2.moonbloom.e + 
                 illusion_shadow3.moonbloom.e

// 6次循环总伤害
illusion_total = illusion_combo * 6

// Q大招伤害
dmg burst1 = Nefer.Burst1({ veil_stacks: 3.0 })
dmg burst2 = Nefer.Burst2({ veil_stacks: 3.0 })
burst_total = burst1.normal.e + burst2.normal.e

// 计算总期望伤害
result = skill_total + illusion_total + burst_total
```

## 菈乌玛-月绽放
```
// 菈乌玛技能的月绽放反应
dmg skill = Lauma.SkillHold2

// 月绽放伤害
moonbloom_dmg = skill.direct_moonbloom.e

result = moonbloom_dmg
```

## 月曜反应类型说明

### moonbloom（月绽放）
- 别名：`direct_moonbloom`
- 适用角色：奈芙尔、菈乌玛等草系角色
- 访问方式：
  ```
  dmg x = Nefer.illusion_shadow1
  
  // 完整名称
  result = x.moonbloom.e
  
  // 别名
  result = x.direct_moonbloom.e
  ```

## 注意事项

⚠️ **只有特定技能才有月曜反应伤害**

如果技能不支持月曜反应，访问会报错：
```
dmg a = Amber.Normal1
// Error: damage `direct_moonbloom` not exist
result = a.direct_moonbloom.e
```

✅ **推荐做法**：查看角色技能描述，确认哪些技能会触发月曜反应
