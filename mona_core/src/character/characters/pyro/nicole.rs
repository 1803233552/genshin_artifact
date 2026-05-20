use crate::attribute::{Attribute, AttributeName, AttributeCommon};
use crate::character::{CharacterConfig, CharacterName, CharacterStaticData};
use crate::character::character_common_data::CharacterCommonData;
use crate::character::character_sub_stat::CharacterSubStatFamily;
use crate::character::macros::{damage_enum, skill_map};
use crate::character::skill_config::CharacterSkillConfig;
use crate::character::traits::{CharacterSkillMap, CharacterSkillMapItem, CharacterTrait};
use crate::common::{ChangeAttribute, Element, SkillType, WeaponType};
use crate::common::i18n::{locale, hit_n_dmg, plunging_dmg, charged_dmg};
use crate::common::item_config_type::{ItemConfig, ItemConfigType};
use crate::damage::damage_builder::DamageBuilder;
use crate::damage::DamageContext;
use crate::target_functions::TargetFunction;
use crate::team::TeamQuantization;
use crate::weapon::weapon_common_data::WeaponCommonData;

pub struct NicoleSkillType {
    // 普通攻击·托喻
    pub normal_dmg1: [f64; 15],
    pub normal_dmg2: [f64; 15],
    pub normal_dmg3: [f64; 15],
    pub charged_dmg: [f64; 15],
    pub plunging_dmg1: [f64; 15],
    pub plunging_dmg2: [f64; 15],
    pub plunging_dmg3: [f64; 15],

    // 圣言默示·未现之光
    pub e_dmg: [f64; 15],
    /// 炽光护盾 ATK 系数
    pub e_shield_atk: [f64; 15],
    /// 炽光护盾 固定值
    pub e_shield_fixed: [f64; 15],
    /// 虚己之赐 攻击力提升 (基于尼可攻击力的百分比)
    pub e_blessing_atk_scale: [f64; 15],
    /// 虚己之赐 攻击力提升上限 (基础攻击力 < 4000 时不会触发)
    pub e_blessing_atk_cap: [f64; 15],

    // 圣言默示·天路历程
    pub q_dmg: [f64; 15],
    /// 奥迹造影 单次伤害 (基于"接受赐福角色"的攻击力百分比)
    pub q_summon_dmg: [f64; 15],
}

pub const NICOLE_SKILL: NicoleSkillType = NicoleSkillType {
    normal_dmg1: [0.3518, 0.3782, 0.4046, 0.4397, 0.4661, 0.4925, 0.5277, 0.5629, 0.5980, 0.6332, 0.6684, 0.7036, 0.7476, 0.7915, 0.8355],
    normal_dmg2: [0.2963, 0.3186, 0.3408, 0.3704, 0.3926, 0.4149, 0.4445, 0.4741, 0.5038, 0.5334, 0.5630, 0.5927, 0.6297, 0.6668, 0.7038],
    normal_dmg3: [0.4619, 0.4965, 0.5312, 0.5774, 0.6120, 0.6466, 0.6928, 0.7390, 0.7852, 0.8314, 0.8776, 0.9238, 0.9815, 1.0392, 1.0970],
    charged_dmg: [1.1232, 1.2074, 1.2917, 1.4040, 1.4882, 1.5725, 1.6848, 1.7971, 1.9094, 2.0218, 2.1341, 2.2464, 2.3868, 2.5272, 2.6676],
    plunging_dmg1: [0.5683, 0.6145, 0.6608, 0.7269, 0.7731, 0.8260, 0.8987, 0.9714, 1.0441, 1.1234, 1.2027, 1.2820, 1.3612, 1.4405, 1.5198],
    plunging_dmg2: [1.1363, 1.2288, 1.3213, 1.4535, 1.5459, 1.6517, 1.7970, 1.9423, 2.0877, 2.2462, 2.4048, 2.5634, 2.7219, 2.8805, 3.0390],
    plunging_dmg3: [1.4193, 1.5349, 1.6504, 1.8154, 1.9310, 2.0630, 2.2445, 2.4261, 2.6076, 2.8057, 3.0037, 3.2018, 3.3998, 3.5979, 3.7959],

    // E 直伤 138.4% → 328.7%
    e_dmg: [1.3840, 1.4878, 1.5916, 1.7300, 1.8338, 1.9376, 2.0760, 2.2144, 2.3528, 2.4912, 2.6296, 2.7680, 2.9410, 3.1140, 3.2870],
    // 炽光护盾 ATK 系数 221.18% → 525.31%
    e_shield_atk: [2.2118, 2.3777, 2.5436, 2.7648, 2.9307, 3.0966, 3.3178, 3.5389, 3.7601, 3.9813, 4.2025, 4.4237, 4.7002, 4.9766, 5.2531],
    // 炽光护盾 固定值 1386.67 → 4379.98
    e_shield_fixed: [1386.67, 1525.36, 1675.60, 1837.40, 2010.76, 2195.67, 2392.15, 2600.17, 2819.76, 3050.90, 3293.61, 3547.86, 3813.68, 4091.05, 4379.98],
    // 虚己之赐 ATK% 8.25% → 19.5%
    e_blessing_atk_scale: [0.0825, 0.0900, 0.0975, 0.1050, 0.1125, 0.1200, 0.1275, 0.1350, 0.1425, 0.1500, 0.1590, 0.1680, 0.1770, 0.1860, 0.1950],
    // 虚己之赐 上限 330 → 780
    e_blessing_atk_cap: [330.0, 360.0, 390.0, 420.0, 450.0, 480.0, 510.0, 540.0, 570.0, 600.0, 636.0, 672.0, 708.0, 744.0, 780.0],

    // Q 直伤 316.8% → 752.4%
    q_dmg: [3.1680, 3.4056, 3.6432, 3.9600, 4.1976, 4.4352, 4.7520, 5.0688, 5.3856, 5.7024, 6.0192, 6.3360, 6.7320, 7.1280, 7.5240],
    // 奥迹造影 单次 99% → 234%
    q_summon_dmg: [0.9900, 1.0800, 1.1700, 1.2600, 1.3500, 1.4400, 1.5300, 1.6200, 1.7100, 1.8000, 1.9080, 2.0160, 2.1240, 2.2320, 2.3400],
};

pub const NICOLE_STATIC_DATA: CharacterStaticData = CharacterStaticData {
    name: CharacterName::Nicole,
    internal_name: "Nicole",
    name_locale: locale!(zh_cn: "尼可", en: "Nicole"),
    element: Element::Pyro,
    hp: [810.0, 2102.0, 2797.0, 4185.0, 4678.0, 5383.0, 6041.0, 6752.0, 7246.0, 7964.0, 8458.0, 9184.0, 9677.0, 10409.0, 11149.0],
    atk: [26.63, 69.07, 91.90, 137.51, 153.73, 176.87, 198.49, 221.87, 238.09, 261.68, 277.90, 301.76, 317.98, 342.03, 418.98],
    def: [43.80, 113.61, 151.16, 226.18, 252.86, 290.92, 326.49, 364.95, 391.63, 430.43, 457.11, 496.35, 523.03, 562.58, 602.57],
    sub_stat: CharacterSubStatFamily::ATK288,
    weapon_type: WeaponType::Catalyst,
    star: 5,
    skill_name1: locale!(zh_cn: "普通攻击·托喻", en: "Normal Attack: Allegory"),
    skill_name2: locale!(zh_cn: "圣言默示·未现之光", en: "Sacred Revelation: Unseen Light"),
    skill_name3: locale!(zh_cn: "圣言默示·天路历程", en: "Sacred Revelation: Pilgrim's Progress"),
};

damage_enum!(
    NicoleDamageEnum
    Normal1
    Normal2
    Normal3
    Charged
    Plunging1
    Plunging2
    Plunging3
    EHit
    EShield
    QHit
    QSummon
    C1Summon
);

impl NicoleDamageEnum {
    pub fn is_shield(&self) -> bool {
        *self == NicoleDamageEnum::EShield
    }

    pub fn get_skill_type(&self) -> SkillType {
        use NicoleDamageEnum::*;
        match *self {
            Normal1 | Normal2 | Normal3 => SkillType::NormalAttack,
            Charged => SkillType::ChargedAttack,
            Plunging1 => SkillType::PlungingAttackInAction,
            Plunging2 | Plunging3 => SkillType::PlungingAttackOnGround,
            EHit | EShield => SkillType::ElementalSkill,
            QHit | QSummon | C1Summon => SkillType::ElementalBurst,
        }
    }
}

pub struct NicoleEffect {
    pub constellation: usize,
    pub has_talent2: bool,
    /// 虚己之赐：基于尼可攻击力的百分比加成 (基数排除自身加成与 圣祝/C2 +300)
    pub divine_blessing_active: bool,
    /// 圣祝之引：升变后额外 +300 攻击力 (走 ATKFromSecondaryConversion，不计入虚己之赐基数)
    pub ascended_blessing_active: bool,
    /// C2 「我要教导你，指引你应走的路」：额外 +300 攻击力 (走 ATKFromSecondaryConversion，不计入虚己之赐基数)
    pub c2_extra_atk_active: bool,
    /// C2 圣祝之引：对应元素抗性 -25%
    pub c2_res_minus_active: bool,
    /// C6 「这便是正确的道路，莫要彷徨」：忽略目标 40% 防御
    pub c6_def_ignore_active: bool,
    /// 魔导·秘仪：奥迹造影伤害 +300% 攻击力
    pub magus_arcane_active: bool,
    /// C4 先导之佑：普攻/重击/下落/E/Q +70% 攻击力应用比例 (0~1)
    pub c4_atk_buff_ratio: f64,
    /// 当前 E 等级 (索引 0-14)
    pub e_level: usize,
}

impl<A: Attribute> ChangeAttribute<A> for NicoleEffect {
    fn change_attribute(&self, attribute: &mut A) {
        let s2 = self.e_level.min(14);

        // 虚己之赐：基于"已扣除二次转换的攻击力" × scale，并产出到 ATKFromSecondaryConversion
        // 这样既包含基础攻击力 + 武器 + 圣遗物 ATK% / ATKFixed，又不会循环计入自身 / C2 +300
        // 附带 cap (基础攻击力 < ≈4000 时不触发, 保留实现以保持准确)
        if self.divine_blessing_active {
            let scale = NICOLE_SKILL.e_blessing_atk_scale[s2];
            let cap = NICOLE_SKILL.e_blessing_atk_cap[s2];
            attribute.add_edge1(
                AttributeName::ATKExcludingSecondaryConversion,
                AttributeName::ATKFromSecondaryConversion,
                Box::new(move |atk, _| (scale * atk).min(cap)),
                Box::new(move |grad, atk, _out| {
                    let g = if scale * atk >= cap { 0.0 } else { grad * scale };
                    (g, 0.0)
                }),
                "天赋「虚己之赐」"
            );
        }

        // C2 「我要教导你，指引你应走的路」：再 +300 攻击力 → 写到 ATKFromSecondaryConversion 通道，避免计入虚己之赐基数
        if self.constellation >= 2 && self.c2_extra_atk_active {
            attribute.set_value_by(AttributeName::ATKFromSecondaryConversion, "二命「我要教导你，指引你应走的路」", 300.0);
        }

        // 圣祝之引：虚己之赐升变后 +300 攻击力（不计入虚己之赐基数）
        if self.ascended_blessing_active {
            attribute.set_value_by(AttributeName::ATKFromSecondaryConversion, "天赋「圣祝之引」", 300.0);
        }

        // C2 圣祝之引：火元素抗性 -25%
        if self.constellation >= 2 && self.c2_res_minus_active {
            attribute.set_value_by(AttributeName::ResMinusPyro, "二命「我要教导你，指引你应走的路」", 0.25);
        }

        // C6 桥接到 USER2 bit1，供 damage_internal 读取
        if self.constellation >= 6 && self.c6_def_ignore_active {
            attribute.set_value_by(AttributeName::USER2, "六命「这便是正确的道路，莫要彷徨」", 2.0);
        }

        // 魔导·秘仪：通过 USER2 bit0 传给 damage_internal
        if self.magus_arcane_active {
            attribute.set_value_by(AttributeName::USER2, "魔导·秘仪", 1.0);
        }

        // C4 先导之佑：角色级比例存入 USER1 (0~1)。damage_internal 取与技能参数的最大值
        if self.constellation >= 4 && self.c4_atk_buff_ratio > 0.0 {
            let r = self.c4_atk_buff_ratio.clamp(0.0, 1.0);
            attribute.set_value_by(AttributeName::USER1, "C4「先导之佑」", r);
        }
    }
}

pub struct Nicole;

impl CharacterTrait for Nicole {
    const STATIC_DATA: CharacterStaticData = NICOLE_STATIC_DATA;
    type SkillType = NicoleSkillType;
    const SKILL: Self::SkillType = NICOLE_SKILL;
    type DamageEnumType = NicoleDamageEnum;
    type RoleEnum = ();

    #[cfg(not(target_family = "wasm"))]
    const SKILL_MAP: CharacterSkillMap = CharacterSkillMap {
        skill1: skill_map!(
            NicoleDamageEnum
            Normal1 hit_n_dmg!(1)
            Normal2 hit_n_dmg!(2)
            Normal3 hit_n_dmg!(3)
            Charged charged_dmg!()
            Plunging1 plunging_dmg!(1)
            Plunging2 plunging_dmg!(2)
            Plunging3 plunging_dmg!(3)
        ),
        skill2: skill_map!(
            NicoleDamageEnum
            EHit locale!(zh_cn: "圣言默示·未现之光伤害", en: "Sacred Revelation: Unseen Light DMG")
            EShield locale!(zh_cn: "炽光护盾吸收量", en: "Burning Light Shield Absorption")
        ),
        skill3: skill_map!(
            NicoleDamageEnum
            QHit locale!(zh_cn: "圣言默示·天路历程伤害", en: "Sacred Revelation: Pilgrim's Progress DMG")
            QSummon locale!(zh_cn: "奥迹造影单次伤害", en: "Mystery Image DMG")
            C1Summon locale!(zh_cn: "C1 奥迹造影·合一伤害", en: "C1 Mystery Image · Unity DMG")
        ),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG_DATA: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "divine_blessing_active",
            title: locale!(
                zh_cn: "虚己之赐：攻击力加成",
                en: "Divine Blessing: ATK Bonus"
            ),
            config: ItemConfigType::Bool { default: true }
        },
        ItemConfig {
            name: "ascended_blessing_active",
            title: locale!(
                zh_cn: "圣祝之引：提升 300 攻击力",
                en: "Holy Beckoning: +300 ATK"
            ),
            config: ItemConfigType::Bool { default: true }
        },
        ItemConfig {
            name: "magus_arcane_active",
            title: locale!(
                zh_cn: "魔导·秘仪：奥迹造影造成的伤害提升 300% 攻击力",
                en: "Arcane Rite: Mystery Image DMG +300% ATK"
            ),
            config: ItemConfigType::Bool { default: true }
        },
        ItemConfig {
            name: "c2_extra_atk_active",
            title: locale!(
                zh_cn: "二命：提升 300 点攻击力",
                en: "C2: +300 ATK"
            ),
            config: ItemConfigType::Bool { default: true }
        },
        ItemConfig {
            name: "c2_res_minus_active",
            title: locale!(
                zh_cn: "二命：对应元素抗性降低 25%",
                en: "C2: -25% Corresponding Elemental RES"
            ),
            config: ItemConfigType::Bool { default: true }
        },
        
        ItemConfig {
            name: "c4_atk_buff_ratio",
            title: locale!(
                zh_cn: "四命：普攻/重击/下落/E/Q +70% 攻击力应用比例",
                en: "C4: +70% ATK to NA/CA/Plunge/E/Q (Apply Ratio)"
            ),
            config: ItemConfigType::Float { min: 0.0, max: 1.0, default: 1.0 }
        },
        ItemConfig {
            name: "c6_def_ignore_active",
            title: locale!(
                zh_cn: "六命：无视敌人 40% 的防御力",
                en: "C6: Ignore 40% Enemy DEF"
            ),
            config: ItemConfigType::Bool { default: true }
        },
    ]);

    #[cfg(not(target_family = "wasm"))]
    const CONFIG_SKILL: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "c4_atk_buff_ratio",
            title: locale!(
                zh_cn: "四命：普攻/重击/下落/E/Q +70% 攻击力应用比例",
                en: "C4: +70% ATK to NA/CA/Plunge/E/Q (Apply Ratio)"
            ),
            config: ItemConfigType::Float { min: 0.0, max: 1.0, default: 0.0 }
        },
    ]);

    fn damage_internal<D: DamageBuilder>(
        context: &DamageContext<'_, D::AttributeType>,
        s: usize,
        config: &CharacterSkillConfig,
        fumo: Option<Element>
    ) -> D::Result {
        let s: NicoleDamageEnum = num::FromPrimitive::from_usize(s).unwrap();
        let (s1, s2, s3) = context.character_common_data.get_3_skill();

        use NicoleDamageEnum::*;
        let mut builder = D::new();

        // 处理护盾
        if s == EShield {
            let ratio = NICOLE_SKILL.e_shield_atk[s2];
            let fixed = NICOLE_SKILL.e_shield_fixed[s2];
            builder.add_atk_ratio("炽光护盾系数", ratio);
            builder.add_extra_damage("炽光护盾固定值", fixed);
            return builder.shield(&context.attribute, Element::Pyro);
        }

        // 角色级开关：USER2 位标记 (bit0 = 魔导·秘仪, bit1 = C6 防御穿透)
        let user2_flags = context.attribute.get_value(AttributeName::USER2).round() as i32;
        let cfg_magus_arcane = (user2_flags & 1) != 0;
        let c6_def_ignore_on = (user2_flags & 2) != 0;

        // C4 比例：取 角色参数 (USER1) 与 技能参数 中的较大值
        let char_c4_ratio = context.attribute.get_value(AttributeName::USER1).clamp(0.0, 1.0);
        let skill_c4_ratio = match *config {
            CharacterSkillConfig::Nicole { c4_atk_buff_ratio } => c4_atk_buff_ratio.clamp(0.0, 1.0),
            _ => 0.0,
        };
        let c4_ratio = char_c4_ratio.max(skill_c4_ratio);

        let ratio = match s {
            Normal1 => NICOLE_SKILL.normal_dmg1[s1],
            Normal2 => NICOLE_SKILL.normal_dmg2[s1],
            Normal3 => NICOLE_SKILL.normal_dmg3[s1],
            Charged => NICOLE_SKILL.charged_dmg[s1],
            Plunging1 => NICOLE_SKILL.plunging_dmg1[s1],
            Plunging2 => NICOLE_SKILL.plunging_dmg2[s1],
            Plunging3 => NICOLE_SKILL.plunging_dmg3[s1],
            EHit => NICOLE_SKILL.e_dmg[s2],
            QHit => NICOLE_SKILL.q_dmg[s3],
            QSummon => NICOLE_SKILL.q_summon_dmg[s3],
            // C1 奥迹造影·合一: 600% 角色攻击力
            C1Summon => 6.0,
            EShield => 0.0, // 已在前面处理
        };
        builder.add_atk_ratio("技能倍率", ratio);

        // 魔导·秘仪：奥迹造影 +300% 尼可攻击力（只对 QSummon 生效，不含 C1 合一）
        if cfg_magus_arcane && s == QSummon {
            builder.add_atk_ratio("魔导·秘仪", 3.0);
        }

        // C4 先导之佑：普攻/重击/下落/E/Q +70% 尼可攻击力 × 应用比例
        if c4_ratio > 0.0 && context.character_common_data.constellation >= 4
            && matches!(s, Normal1 | Normal2 | Normal3 | Charged
                | Plunging1 | Plunging2 | Plunging3
                | EHit | QHit) {
            builder.add_atk_ratio("C4「先导之佑」", 0.70 * c4_ratio);
        }

        // C6 无视 40% 防御
        let c6_active = context.character_common_data.constellation >= 6 && c6_def_ignore_on;
        if c6_active {
            builder.add_extra_def_penetration("C6「这便是正确的道路，莫要彷徨」", 0.40);
        }

        builder.damage(
            &context.attribute,
            &context.enemy,
            Element::Pyro,
            s.get_skill_type(),
            context.character_common_data.level,
            fumo,
        )
    }

    fn new_effect<A: Attribute>(common_data: &CharacterCommonData, config: &CharacterConfig) -> Option<Box<dyn ChangeAttribute<A>>> {
        let (divine_blessing_active, ascended_blessing_active,
             c2_extra_atk_active, c2_res_minus_active,
             magus_arcane_active, c4_atk_buff_ratio, c6_def_ignore_active) = match *config {
            CharacterConfig::Nicole {
                divine_blessing_active,
                ascended_blessing_active,
                c2_extra_atk_active,
                c2_res_minus_active,
                magus_arcane_active,
                c4_atk_buff_ratio,
                c6_def_ignore_active,
            } => (divine_blessing_active, ascended_blessing_active,
                  c2_extra_atk_active, c2_res_minus_active,
                  magus_arcane_active, c4_atk_buff_ratio, c6_def_ignore_active),
            _ => (true, true, true, true, false, 0.0, true),
        };

        Some(Box::new(NicoleEffect {
            constellation: common_data.constellation as usize,
            has_talent2: common_data.has_talent2,
            divine_blessing_active,
            ascended_blessing_active,
            c2_extra_atk_active,
            c2_res_minus_active,
            c6_def_ignore_active,
            magus_arcane_active,
            c4_atk_buff_ratio,
            e_level: common_data.skill2,
        }))
    }

    fn get_target_function_by_role(_role_index: usize, _team: &TeamQuantization, _c: &CharacterCommonData, _w: &WeaponCommonData) -> Box<dyn TargetFunction> {
        Box::new(crate::target_functions::target_functions::pyro::nicole_default::NicoleDefaultTargetFunction {
            recharge_demand: 1.0,
            field_atk: 2800.0,
            field_crit: 0.8,
            field_crit_dmg: 2.2,
            field_bonus: 0.5,
            enemy_def_minus: 0.0,
            enemy_def_pen: 0.0,
            enemy_res_minus: 0.0,
        })
    }
}
