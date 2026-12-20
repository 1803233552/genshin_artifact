use num_derive::FromPrimitive;
use strum::EnumCount;
use strum_macros::{EnumCount as EnumCountMacro, EnumString};

use crate::attribute::{Attribute, AttributeCommon, AttributeName};
use crate::character::character_common_data::CharacterCommonData;
use crate::character::{CharacterConfig, CharacterName, CharacterStaticData};
use crate::character::character_sub_stat::CharacterSubStatFamily;
use crate::character::skill_config::CharacterSkillConfig;
use crate::character::traits::{CharacterSkillMap, CharacterSkillMapItem, CharacterTrait};
use crate::common::{ChangeAttribute, Element, SkillType, WeaponType};
use crate::common::i18n::{charged_dmg, hit_n_dmg, locale, plunging_dmg};
use crate::common::item_config_type::{ItemConfig, ItemConfigType};
use crate::damage::damage_builder::DamageBuilder;
use crate::damage::DamageContext;
use crate::target_functions::TargetFunction;
use crate::team::TeamQuantization;
use crate::weapon::weapon_common_data::WeaponCommonData;

pub struct IfaSkillType {
    pub normal_dmg1: [f64; 15],
    pub normal_dmg2: [f64; 15],
    pub normal_dmg3: [f64; 15],
    pub charged_dmg: [f64; 15],
    pub plunging_dmg1: [f64; 15],
    pub plunging_dmg2: [f64; 15],
    pub plunging_dmg3: [f64; 15],

    pub elemental_skill_dmg1: [f64; 15],
    pub elemental_skill_heal_em: [f64; 15],
    pub elemental_skill_heal_flat: [f64; 15],

    pub elemental_burst_dmg1: [f64; 15],
    pub elemental_burst_dmg2: [f64; 15],
}

pub const IFA_SKILL: IfaSkillType = IfaSkillType {
    normal_dmg1: [0.5361, 0.5763, 0.6165, 0.6701, 0.7103, 0.7505, 0.8041, 0.8577, 0.9113, 0.9649, 1.0185, 1.0721, 1.1392, 1.2062, 1.2732],
    normal_dmg2: [0.4747, 0.5103, 0.5459, 0.5933, 0.6289, 0.6645, 0.712, 0.7595, 0.8069, 0.8544, 0.9019, 0.9493, 1.0087, 1.068, 1.1273],
    normal_dmg3: [0.7476, 0.8037, 0.8597, 0.9345, 0.9905, 1.0466, 1.1214, 1.1961, 1.2709, 1.3457, 1.4204, 1.4952, 1.5886, 1.6821, 1.7755],
    charged_dmg: [1.4704, 1.5807, 1.691, 1.838, 1.9483, 2.0586, 2.2056, 2.3526, 2.4997, 2.6467, 2.7938, 2.9408, 3.1246, 3.3084, 3.4922],
    plunging_dmg1: [0.5683, 0.6145, 0.6608, 0.7269, 0.7731, 0.826, 0.8987, 0.9714, 1.0441, 1.1234, 1.2027, 1.282, 1.3612, 1.4405, 1.5198],
    plunging_dmg2: [1.1363, 1.2288, 1.3213, 1.4535, 1.5459, 1.6517, 1.797, 1.9423, 2.0877, 2.2462, 2.4048, 2.5634, 2.7219, 2.8805, 3.039],
    plunging_dmg3: [1.4193, 1.5349, 1.6504, 1.8154, 1.931, 2.063, 2.2445, 2.4261, 2.6076, 2.8057, 3.0037, 3.2018, 3.3998, 3.5979, 3.7959],
    elemental_skill_dmg1: [1.3336, 1.4336, 1.5336, 1.667, 1.767, 1.867, 2.0004, 2.1338, 2.2671, 2.4005, 2.5338, 2.6672, 2.8339, 3.0006, 3.1673],
    elemental_skill_heal_em: [0.2016, 0.2167, 0.2318, 0.252, 0.2671, 0.2822, 0.3024, 0.3226, 0.3427, 0.3629, 0.383, 0.4032, 0.4284, 0.4536, 0.4788],
    elemental_skill_heal_flat: [48.15, 52.96, 58.18, 63.80, 69.82, 76.24, 83.06, 90.28, 97.91, 105.93, 114.36, 123.19, 132.42, 142.05, 152.08],
    elemental_burst_dmg1: [5.0848, 5.4662, 5.8475, 6.356, 6.7374, 7.1187, 7.6272, 8.1357, 8.6442, 9.1526, 9.6611, 10.1696, 10.8052, 11.4408, 12.0764],
    elemental_burst_dmg2: [1.0896, 1.1713, 1.253, 1.362, 1.4437, 1.5254, 1.6344, 1.7434, 1.8523, 1.9613, 2.0702, 2.1792, 2.3154, 2.4516, 2.5878],
};

// Fix a typo in burst dmg (813.57 -> 8.1357, 0.86442 -> 8.6442) manually based on pattern
// elemental_burst_dmg1 Level 8 seems to be 813.57% -> 8.1357. Level 9 0.86442 -> 8.6442. 

#[derive(Copy, Clone, Eq, PartialEq)]
#[derive(FromPrimitive, EnumString, EnumCountMacro)]
pub enum IfaDamageEnum {
    Normal1,
    Normal2,
    Normal3,
    Charged,
    Plunging1,
    Plunging2,
    Plunging3,
    E1,
    EHeal,
    Q1,
    Q2,
}

impl Into<usize> for IfaDamageEnum {
    fn into(self) -> usize {
        self as usize
    }
}

impl IfaDamageEnum {
    pub fn get_skill_type(&self) -> SkillType {
        use IfaDamageEnum::*;
        match *self {
            Normal1 | Normal2 | Normal3 => SkillType::NormalAttack,
            Charged => SkillType::ChargedAttack,
            Plunging1 | Plunging2 | Plunging3 => SkillType::PlungingAttackOnGround,
            E1 | EHeal => SkillType::ElementalSkill,
            Q1 | Q2 => SkillType::ElementalBurst,
        }
    }

    pub fn get_element(&self) -> Element {
        Element::Anemo
    }
}

pub struct IfaEffect {
    pub p3_active: bool,
    pub c4_active: bool,
    pub rescue_essentials: f64,
}

impl<A: Attribute> ChangeAttribute<A> for IfaEffect {
    fn change_attribute(&self, attribute: &mut A) {
        if self.p3_active {
            attribute.set_value_by(AttributeName::ElementalMastery, "天赋：互助救援协议", 80.0);
        }
        if self.c4_active {
            attribute.set_value_by(AttributeName::ElementalMastery, "命座：糜烂应体的置换", 100.0);
        }
        if self.rescue_essentials > 0.0 {
            attribute.set_value_by(AttributeName::EnhanceSwirlBase, "被动：救援要义", self.rescue_essentials * 0.015);
            attribute.set_value_by(AttributeName::EnhanceElectroCharged, "被动：救援要义", self.rescue_essentials * 0.015);
            attribute.set_value_by(AttributeName::EnhanceMoonelectro, "被动：救援要义", self.rescue_essentials * 0.002);
            attribute.set_value_by(AttributeName::EnhanceStellarSwirl, "被动：救援要义", self.rescue_essentials * 0.002);
        }
    }
}

pub struct Ifa;

impl CharacterTrait for Ifa {
    const STATIC_DATA: CharacterStaticData = CharacterStaticData {
        name: CharacterName::Ifa,
        internal_name: "Ifa",
        element: Element::Anemo,
        hp: [845.0, 2171.0, 2803.0, 4198.0, 4647.0, 5345.0, 5943.0, 6641.0, 7090.0, 7787.0, 8236.0, 8934.0, 9383.0, 10081.0, 10778.0],
        atk: [15.0, 38.0, 50.0, 74.0, 82.0, 95.0, 105.0, 118.0, 125.0, 138.0, 146.0, 158.0, 166.0, 178.0, 224.0],
        def: [51.0, 130.0, 168.0, 252.0, 279.0, 321.0, 357.0, 399.0, 426.0, 468.0, 495.0, 537.0, 563.0, 605.0, 647.0],
        sub_stat: CharacterSubStatFamily::ElementalMastery96,
        weapon_type: WeaponType::Catalyst,
        star: 4,
        skill_name1: locale!(
            zh_cn: "普通攻击·祛风妙仪",
            en: "Normal Attack: Rite of Dispelling Winds",
        ),
        skill_name2: locale!(
            zh_cn: "空天疾护",
            en: "Airborne Disease Prevention",
        ),
        skill_name3: locale!(
            zh_cn: "复合镇静域",
            en: "Compound Sedation Field",
        ),
        name_locale: locale!(
            zh_cn: "伊法",
            en: "Ifa",
        )
    };
    type SkillType = IfaSkillType;
    const SKILL: Self::SkillType = IFA_SKILL;
    type DamageEnumType = IfaDamageEnum;
    type RoleEnum = ();

    #[cfg(not(target_family = "wasm"))]
    const SKILL_MAP: CharacterSkillMap = CharacterSkillMap {
        skill1: Some(&[
            CharacterSkillMapItem { index: IfaDamageEnum::Normal1 as usize, text: hit_n_dmg!(1) },
            CharacterSkillMapItem { index: IfaDamageEnum::Normal2 as usize, text: hit_n_dmg!(2) },
            CharacterSkillMapItem { index: IfaDamageEnum::Normal3 as usize, text: hit_n_dmg!(3) },
            CharacterSkillMapItem { index: IfaDamageEnum::Charged as usize, text: charged_dmg!() },
            CharacterSkillMapItem { index: IfaDamageEnum::Plunging1 as usize, text: plunging_dmg!(1) },
            CharacterSkillMapItem { index: IfaDamageEnum::Plunging2 as usize, text: plunging_dmg!(2) },
            CharacterSkillMapItem { index: IfaDamageEnum::Plunging3 as usize, text: plunging_dmg!(3) },
        ]),
        skill2: Some(&[
            CharacterSkillMapItem { index: IfaDamageEnum::E1 as usize, text: locale!(zh_cn: "秘药弹伤害", en: "Tonicshot DMG") },
            CharacterSkillMapItem { index: IfaDamageEnum::EHeal as usize, text: locale!(zh_cn: "治疗量", en: "Healing") },
        ]),
        skill3: Some(&[
            CharacterSkillMapItem { index: IfaDamageEnum::Q1 as usize, text: locale!(zh_cn: "技能伤害", en: "Skill DMG") },
            CharacterSkillMapItem { index: IfaDamageEnum::Q2 as usize, text: locale!(zh_cn: "镇静标记伤害", en: "Sedation Mark DMG") },
        ])
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG_DATA: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "p3_active",
            title: locale!(zh_cn: "夜魂迸发后的精通提升", en: "EM Bonus after Nightsoul Burst"),
            config: ItemConfigType::Bool { default: false }
        },
        ItemConfig {
            name: "c4_active",
            title: locale!(zh_cn: "施放Q后的精通提升", en: "EM Bonus after Q"),
            config: ItemConfigType::Bool { default: false }
        },
        ItemConfig {
            name: "rescue_essentials",
            title: locale!(zh_cn: "救援要义点数", en: "Rescue Essentials Points"),
            config: ItemConfigType::Float { min: 0.0, max: 200.0, default: 0.0 }
        }
    ]);

    fn damage_internal<D: DamageBuilder>(context: &DamageContext<'_, D::AttributeType>, s: usize, _config: &CharacterSkillConfig, fumo: Option<Element>) -> D::Result {
        let s: IfaDamageEnum = num::FromPrimitive::from_usize(s).unwrap();
        let (s1, s2, s3) = context.character_common_data.get_3_skill();

        let mut builder = D::new();

        match s {
            IfaDamageEnum::EHeal => {
                builder.add_em_ratio("技能倍率", Self::SKILL.elemental_skill_heal_em[s2]);
                builder.add_extra_damage("基础治疗", Self::SKILL.elemental_skill_heal_flat[s2]);
            }
            _ => {
                let ratio = match s {
                    IfaDamageEnum::Normal1 => Self::SKILL.normal_dmg1[s1],
                    IfaDamageEnum::Normal2 => Self::SKILL.normal_dmg2[s1],
                    IfaDamageEnum::Normal3 => Self::SKILL.normal_dmg3[s1],
                    IfaDamageEnum::Charged => Self::SKILL.charged_dmg[s1],
                    IfaDamageEnum::Plunging1 => Self::SKILL.plunging_dmg1[s1],
                    IfaDamageEnum::Plunging2 => Self::SKILL.plunging_dmg2[s1],
                    IfaDamageEnum::Plunging3 => Self::SKILL.plunging_dmg3[s1],
                    IfaDamageEnum::E1 => Self::SKILL.elemental_skill_dmg1[s2],
                    IfaDamageEnum::Q1 => Self::SKILL.elemental_burst_dmg1[s3],
                    IfaDamageEnum::Q2 => Self::SKILL.elemental_burst_dmg2[s3],
                    _ => 0.0
                };
                builder.add_atk_ratio("技能倍率", ratio);
            }
        }

        if s == IfaDamageEnum::EHeal {
            builder.heal(&context.attribute)
        } else {
            builder.damage(
                &context.attribute,
                &context.enemy,
                s.get_element(),
                s.get_skill_type(),
                context.character_common_data.level,
                fumo,
            )
        }
    }

    fn new_effect<A: Attribute>(_common_data: &CharacterCommonData, config: &CharacterConfig) -> Option<Box<dyn ChangeAttribute<A>>> {
        match *config {
            CharacterConfig::Ifa { p3_active, c4_active, rescue_essentials } => Some(Box::new(IfaEffect { p3_active, c4_active, rescue_essentials })),
            _ => None
        }
    }

    fn get_target_function_by_role(_role_index: usize, _team: &TeamQuantization, _c: &CharacterCommonData, _w: &WeaponCommonData) -> Box<dyn TargetFunction> {
        unimplemented!()
    }
}
