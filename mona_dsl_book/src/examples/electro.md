# 雷系角色与月曜反应

## 伊涅芙-完整输出循环
```
// 频率超限回路反应月感电
dmg talent = Ineffa.TalentOverclocking
// 频率超限回路直伤月感电
dmg talent2 = Ineffa.TalentOverclocking
//薇尔琪塔放电伤害
dmg talent3 =Ineffa.VilkitaDischarge
result = talent.moonelectro.e+talent.direct_moonelectro.e +talent3.normal.e
```

## 菲林斯-直伤月感电
```
// 菲林斯技能的月感电反应
dmg skill = Flins.BurstFinalMoonelectro

// 直伤月感电伤害
result = skill.direct_moonelectro.e

result = moonelectro_dmg
```

## 月曜反应类型说明

### direct_moonelectro（直伤月感电）
  ```
  dmg x = Flins.BurstFinalMoonelectro
  
  result = x.direct_moonelectro.e
  ```

### moonelectro（反应月感电）
  ```
  dmg x = Flins.BurstFinalMoonelectro
  
  result = x.moonelectro.e
  ```

## 注意事项

⚠️ **只有特定技能才有月感电反应伤害**

如果技能不支持月感电反应，访问会报错：
```
dmg a = Raiden.Skill
// Error: damage `direct_moonelectro` not exist
result = a.direct_moonelectro.e
```

✅ **推荐做法**：查看角色技能描述，确认哪些技能会触发月感电反应
