use crate::attribute::{Attribute, AttributeName, AttributeCommon};
use crate::character::{CharacterConfig, CharacterName, CharacterStaticData};
use crate::character::character_common_data::CharacterCommonData;
use crate::character::character_sub_stat::CharacterSubStatFamily;
use crate::character::macros::{damage_enum, skill_map};
use crate::character::skill_config::CharacterSkillConfig;
use crate::character::traits::{CharacterSkillMap, CharacterSkillMapItem, CharacterTrait};
use crate::common::{ChangeAttribute, Element, SkillType, WeaponType};
use crate::common::i18n::locale;
use crate::common::item_config_type::{ItemConfig, ItemConfigType};
use crate::damage::damage_builder::DamageBuilder;
use crate::damage::DamageContext;
use crate::target_functions::TargetFunction;
use crate::team::TeamQuantization;
use crate::weapon::weapon_common_data::WeaponCommonData;

pub struct IllugaSkillType {
    pub normal_dmg1: [f64; 15],
    pub normal_dmg2: [f64; 15],
    pub normal_dmg3: [f64; 15],
    pub normal_dmg4: [f64; 15],
    pub charged_dmg: [f64; 15],
    pub plunging_dmg: [f64; 15],
    pub plunging_low: [f64; 15],
    pub plunging_high: [f64; 15],

    pub e_tap_em: [f64; 15],
    pub e_tap_def: [f64; 15],
    pub e_hold_em: [f64; 15],
    pub e_hold_def: [f64; 15],

    pub q_dmg_em: [f64; 15],
    pub q_dmg_def: [f64; 15],
    pub q_geo_bonus_em: [f64; 15],
    pub q_moon_bonus_em: [f64; 15],
}

pub const ILLUGA_SKILL: IllugaSkillType = IllugaSkillType {
    normal_dmg1: [0.4737, 0.5122, 0.5508, 0.6058, 0.6444, 0.6885, 0.7490, 0.8096, 0.8702, 0.9363, 1.0024, 1.0685, 1.1346, 1.2007, 1.2668],
    normal_dmg2: [0.4853, 0.5248, 0.5643, 0.6207, 0.6602, 0.7053, 0.7674, 0.8294, 0.8915, 0.9592, 1.0269, 1.0946, 1.1624, 1.2301, 1.2978],
    normal_dmg3: [0.3143, 0.3399, 0.3655, 0.4021, 0.4276, 0.4569, 0.4971, 0.5373, 0.5775, 0.6214, 0.6652, 0.7091, 0.7529, 0.7968, 0.8407],
    normal_dmg4: [0.7628, 0.8249, 0.8870, 0.9757, 1.0377, 1.1087, 1.2063, 1.3038, 1.4014, 1.5078, 1.6143, 1.7207, 1.8271, 1.9336, 2.0400],
    charged_dmg: [1.1103, 1.2006, 1.2910, 1.4201, 1.5105, 1.6138, 1.7558, 1.8978, 2.0398, 2.1947, 2.3496, 2.5045, 2.6595, 2.8144, 2.9693],
    plunging_dmg: [0.6393, 0.6914, 0.7434, 0.8177, 0.8698, 0.9293, 1.0110, 1.0928, 1.1746, 1.2638, 1.3530, 1.4422, 1.5314, 1.6206, 1.7098],
    plunging_low: [1.2784, 1.3824, 1.4865, 1.6351, 1.7392, 1.8581, 2.0216, 2.1851, 2.3486, 2.5270, 2.7054, 2.8838, 3.0622, 3.2405, 3.4189],
    plunging_high: [1.5968, 1.7267, 1.8567, 2.0424, 2.1723, 2.3209, 2.5251, 2.7293, 2.9336, 3.1564, 3.3792, 3.6020, 3.8248, 4.0476, 4.2704],

    e_tap_em: [4.8256, 5.1875, 5.5494, 6.0320, 6.3939, 6.7558, 7.2384, 7.7210, 8.2035, 8.6861, 9.1686, 9.6512, 10.2544, 10.8576, 11.4608],
    e_tap_def: [2.4128, 2.5938, 2.7747, 3.0160, 3.1970, 3.3779, 3.6192, 3.8605, 4.1018, 4.3430, 4.5843, 4.8256, 5.1272, 5.4288, 5.7304],
    e_hold_em: [6.0320, 6.4844, 6.9368, 7.5400, 7.9924, 8.4448, 9.0480, 9.6512, 10.2544, 10.8576, 11.4608, 12.0640, 12.8180, 13.5720, 14.3260],
    e_hold_def: [3.0160, 3.2422, 3.4684, 3.7700, 3.9962, 4.2224, 4.5240, 4.8256, 5.1272, 5.4288, 5.7304, 6.0320, 6.4090, 6.7860, 7.1630],

    q_dmg_em: [8.2720, 8.8924, 9.5128, 10.3400, 10.9604, 11.5808, 12.4080, 13.2352, 14.0624, 14.8896, 15.7168, 16.5440, 17.5780, 18.6120, 19.6460],
    q_dmg_def: [4.1360, 4.4462, 4.7564, 5.1700, 5.4802, 5.7904, 6.2040, 6.6176, 7.0312, 7.4448, 7.8584, 8.2720, 8.7890, 9.3060, 9.8230],
    q_geo_bonus_em: [0.3360, 0.3612, 0.3864, 0.4200, 0.4452, 0.4704, 0.5040, 0.5376, 0.5712, 0.6048, 0.6384, 0.6720, 0.7140, 0.7560, 0.7980],
    q_moon_bonus_em: [2.2592, 2.4286, 2.5981, 2.8240, 2.9934, 3.1629, 3.3888, 3.6147, 3.8406, 4.0666, 4.2925, 4.5184, 4.8008, 5.0832, 5.3656],
};

damage_enum!(IllugaDamageEnum
    Normal1
    Normal2
    Normal3
    Normal4
    Charged
    Plunging
    PlungingLow
    PlungingHigh
    ETap
    EHold
    QDmg
    C2Dmg
);

impl IllugaDamageEnum {
    pub fn get_skill_type(&self) -> SkillType {
        use IllugaDamageEnum::*;
        match self {
            Normal1 | Normal2 | Normal3 | Normal4 => SkillType::NormalAttack,
            Charged => SkillType::ChargedAttack,
            Plunging => SkillType::PlungingAttackInAction,
            PlungingLow | PlungingHigh => SkillType::PlungingAttackOnGround,
            ETap | EHold => SkillType::ElementalSkill,
            QDmg | C2Dmg => SkillType::ElementalBurst,
        }
    }
}

pub struct Illuga;

impl CharacterTrait for Illuga {
    const STATIC_DATA: CharacterStaticData = CharacterStaticData {
        name: CharacterName::Illuga,
        internal_name: "Illuga",
        name_locale: locale!(zh_cn: "叶洛亚", en: "Illuga"),
        element: Element::Geo,
        hp: [1003.0, 2577.0, 3326.0, 4982.0, 5514.0, 6343.0, 7052.0, 7881.0, 8413.0, 9241.0, 9773.0, 10602.0, 11134.0, 11962.0, 12790.0],
        atk: [16.0, 41.0, 53.0, 80.0, 88.0, 101.0, 113.0, 126.0, 134.0, 148.0, 156.0, 169.0, 178.0, 191.0, 240.0],
        def: [68.0, 175.0, 226.0, 339.0, 375.0, 431.0, 480.0, 536.0, 572.0, 628.0, 665.0, 721.0, 757.0, 814.0, 870.0],
        sub_stat: CharacterSubStatFamily::ElementalMastery96,
        weapon_type: WeaponType::Polearm,
        star: 4,
        skill_name1: locale!(zh_cn: "守誓枪术", en: "Oathsworn Spearwork"),
        skill_name2: locale!(zh_cn: "衔莺破晓", en: "Birdsong at Dawn"),
        skill_name3: locale!(zh_cn: "鉴照无影", en: "Shadowless Illumination"),
    };

    type SkillType = IllugaSkillType;
    const SKILL: Self::SkillType = ILLUGA_SKILL;
    type DamageEnumType = IllugaDamageEnum;
    type RoleEnum = ();

    #[cfg(not(target_family = "wasm"))]
    const SKILL_MAP: CharacterSkillMap = CharacterSkillMap {
        skill1: skill_map!(IllugaDamageEnum
            Normal1 locale!(zh_cn: "一段伤害", en: "1-Hit DMG")
            Normal2 locale!(zh_cn: "二段伤害", en: "2-Hit DMG")
            Normal3 locale!(zh_cn: "三段伤害", en: "3-Hit DMG")
            Normal4 locale!(zh_cn: "四段伤害", en: "4-Hit DMG")
            Charged locale!(zh_cn: "重击伤害", en: "Charged Attack DMG")
            Plunging locale!(zh_cn: "下坠期间伤害", en: "Plunging Attack DMG")
            PlungingLow locale!(zh_cn: "低空坠地冲击伤害", en: "Low Plunge DMG")
            PlungingHigh locale!(zh_cn: "高空坠地冲击伤害", en: "High Plunge DMG")
        ),
        skill2: skill_map!(IllugaDamageEnum
            ETap locale!(zh_cn: "点按伤害", en: "Tap DMG")
            EHold locale!(zh_cn: "长按伤害", en: "Hold DMG")
        ),
        skill3: skill_map!(IllugaDamageEnum
            QDmg locale!(zh_cn: "技能伤害", en: "Skill DMG")
            C2Dmg locale!(zh_cn: "二命伤害", en: "C2 DMG")
        )
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG_DATA: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "team_hydro_geo_count",
            title: locale!(zh_cn: "队伍中水/岩元素角色数量(除自身)", en: "Hydro/Geo Count (Exc. Self)"),
            config: ItemConfigType::Int { default: 1, min: 1, max: 3 }
        },
        ItemConfig {
            name: "q_buff_active",
            title: locale!(zh_cn: "「魇夜的莺歌」效果", en: "Nightingale's Chant Active"),
            config: ItemConfigType::Bool { default: true }
        },
        ItemConfig {
            name: "p2_buff_active",
            title: locale!(zh_cn: "「执灯之誓」效果", en: "The Lightbringer's Covenant Active"),
            config: ItemConfigType::Bool { default: true }
        },
        ItemConfig {
            name: "full_moon",
            title: locale!(zh_cn: "处于「月兆·满辉」状态", en: "Full Moon State"),
            config: ItemConfigType::Bool { default: false }
        }
    ]);

    fn damage_internal<D: DamageBuilder>(context: &DamageContext<'_, D::AttributeType>, s: usize, _config: &CharacterSkillConfig, _fumo: Option<Element>) -> D::Result {
        let name_enum: IllugaDamageEnum = num::FromPrimitive::from_usize(s).unwrap();
        let mut builder = D::new();

        let (s1, s2, s3) = context.character_common_data.get_3_skill();

        match name_enum {
            IllugaDamageEnum::Normal1 => builder.add_atk_ratio("一段伤害", ILLUGA_SKILL.normal_dmg1[s1]),
            IllugaDamageEnum::Normal2 => builder.add_atk_ratio("二段伤害", ILLUGA_SKILL.normal_dmg2[s1]),
            IllugaDamageEnum::Normal3 => builder.add_atk_ratio("三段伤害(1/2)", ILLUGA_SKILL.normal_dmg3[s1]),
            IllugaDamageEnum::Normal4 => builder.add_atk_ratio("四段伤害", ILLUGA_SKILL.normal_dmg4[s1]),
            IllugaDamageEnum::Charged => builder.add_atk_ratio("重击伤害", ILLUGA_SKILL.charged_dmg[s1]),
            IllugaDamageEnum::Plunging => builder.add_atk_ratio("下坠期间伤害", ILLUGA_SKILL.plunging_dmg[s1]),
            IllugaDamageEnum::PlungingLow => builder.add_atk_ratio("低空坠地冲击伤害", ILLUGA_SKILL.plunging_low[s1]),
            IllugaDamageEnum::PlungingHigh => builder.add_atk_ratio("高空坠地冲击伤害", ILLUGA_SKILL.plunging_high[s1]),
            IllugaDamageEnum::ETap => {
                builder.add_em_ratio("技能伤害(EM)", ILLUGA_SKILL.e_tap_em[s2]);
                builder.add_def_ratio("技能伤害(防御)", ILLUGA_SKILL.e_tap_def[s2]);
            },
            IllugaDamageEnum::EHold => {
                builder.add_em_ratio("技能伤害(EM)", ILLUGA_SKILL.e_hold_em[s2]);
                builder.add_def_ratio("技能伤害(防御)", ILLUGA_SKILL.e_hold_def[s2]);
            },
            IllugaDamageEnum::QDmg => {
                builder.add_em_ratio("技能伤害(EM)", ILLUGA_SKILL.q_dmg_em[s3]);
                builder.add_def_ratio("技能伤害(防御)", ILLUGA_SKILL.q_dmg_def[s3]);
            },
            IllugaDamageEnum::C2Dmg => {
                builder.add_em_ratio("二命伤害(EM)", 4.0);
                builder.add_def_ratio("二命伤害(防御)", 2.0);
            },
        }

        let skill_type = name_enum.get_skill_type();

        builder.damage(
            context.attribute,
            context.enemy,
            Element::Geo,
            skill_type,
            context.character_common_data.level,
            None
        )
    }

    fn new_effect<A: Attribute>(common_data: &CharacterCommonData, config: &CharacterConfig) -> Option<Box<dyn ChangeAttribute<A>>> {
        match *config {
            CharacterConfig::Illuga { team_hydro_geo_count, q_buff_active, p2_buff_active, full_moon } => {
                Some(Box::new(IllugaEffect {
                    team_hydro_geo_count,
                    q_buff_active,
                    p2_buff_active,
                    full_moon,
                    constellation: common_data.constellation,
                    q_level: common_data.skill3 - 1,
                }))
            }
            _ => None
        }
    }

    fn get_target_function_by_role(_role_index: usize, _team: &TeamQuantization, _character: &CharacterCommonData, _weapon: &WeaponCommonData) -> Box<dyn TargetFunction> {
        Box::new(crate::target_functions::target_functions::geo::illuga_default::IllugaDefaultTargetFunction { recharge_requirement: 1.4 })
    }
}

pub struct IllugaEffect {
    pub team_hydro_geo_count: usize,
    pub q_buff_active: bool,
    pub p2_buff_active: bool,
    pub full_moon: bool,
    pub constellation: i32,
    pub q_level: usize,
}

impl<A: Attribute> ChangeAttribute<A> for IllugaEffect {
    fn change_attribute(&self, attribute: &mut A) {
        let is_c4 = self.constellation >= 4;
        let is_c6 = self.constellation >= 6;

        if self.p2_buff_active {
            let cr = if is_c6 { 0.10 } else { 0.05 };
            let cd = if is_c6 { 0.30 } else { 0.10 };
            attribute.set_value_by(AttributeName::CriticalGeo, "被动：执灯之誓", cr);
            attribute.set_value_by(AttributeName::CriticalDamageGeo, "被动：执灯之誓", cd);

            if self.full_moon {
                let em_bonus = if is_c6 { 80.0 } else { 50.0 };
                attribute.set_value_by(AttributeName::ElementalMastery, "被动：执灯之誓(满辉)", em_bonus);
            }
        }

        if self.q_buff_active {
            let geo_ratio = ILLUGA_SKILL.q_geo_bonus_em[self.q_level];
            let moon_ratio = ILLUGA_SKILL.q_moon_bonus_em[self.q_level];

            let (p3_geo_inc, p3_moon_inc) = match self.team_hydro_geo_count {
                1 => (0.07, 0.48),
                2 => (0.14, 0.96),
                3 => (0.24, 1.60),
                _ => (0.0, 0.0),
            };

            let total_geo_ratio = geo_ratio + p3_geo_inc;
            let total_moon_ratio = moon_ratio + p3_moon_inc;

            attribute.add_edge2(
                AttributeName::ElementalMastery,
                AttributeName::ElementalMasteryExtra,
                AttributeName::ExtraDmgGeo,
                Box::new(move |em, em_extra| (em + em_extra) * total_geo_ratio),
                Box::new(move |grad, _, _| {
                    let em_grad = grad * total_geo_ratio;
                    (em_grad, em_grad)
                }),
                "叶洛亚：魇夜的莺歌",
            );
            attribute.add_edge2(
                AttributeName::ElementalMastery,
                AttributeName::ElementalMasteryExtra,
                AttributeName::MoonCrystallizeExtraFixedDmg,
                Box::new(move |em, em_extra| (em + em_extra) * total_moon_ratio),
                Box::new(move |grad, _, _| {
                    let em_grad = grad * total_moon_ratio;
                    (em_grad, em_grad)
                }),
                "叶洛亚：魇夜的莺歌(月结晶)",
            );
        }

        if is_c4 && self.q_buff_active {
            attribute.set_value_by(AttributeName::DEFFixed, "四命：逐日之狼", 200.0);
        }
    }
}
