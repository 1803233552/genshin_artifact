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

pub struct DahliaSkillType {
    pub normal_dmg1: [f64; 15],
    pub normal_dmg2: [f64; 15],
    pub normal_dmg3_1: [f64; 15],
    pub normal_dmg3_2: [f64; 15],
    pub normal_dmg4: [f64; 15],
    pub charged_dmg1: [f64; 15],
    pub charged_dmg2: [f64; 15],
    pub plunging_dmg1: [f64; 15],
    pub plunging_dmg2: [f64; 15],
    pub plunging_dmg3: [f64; 15],

    pub elemental_skill_dmg1: [f64; 15],

    pub elemental_burst_dmg1: [f64; 15],
    pub elemental_burst_shield_hp: [f64; 15],
    pub elemental_burst_shield_flat: [f64; 15],
}

pub const DAHLIA_SKILL: DahliaSkillType = DahliaSkillType {
    normal_dmg1: [0.4355, 0.4709, 0.5064, 0.557, 0.5924, 0.633, 0.6887, 0.7443, 0.8, 0.8608, 0.9216, 0.9823, 1.0431, 1.1039, 1.1646],
    normal_dmg2: [0.401, 0.4336, 0.4663, 0.5129, 0.5455, 0.5829, 0.6341, 0.6854, 0.7367, 0.7927, 0.8486, 0.9046, 0.9605, 1.0165, 1.0724],
    normal_dmg3_1: [0.2374, 0.2568, 0.2761, 0.3037, 0.323, 0.3451, 0.3755, 0.4059, 0.4362, 0.4694, 0.5025, 0.5356, 0.5688, 0.6019, 0.635],
    normal_dmg3_2: [0.2902, 0.3138, 0.3374, 0.3711, 0.3948, 0.4218, 0.4589, 0.496, 0.5331, 0.5736, 0.6141, 0.6546, 0.695, 0.7355, 0.776],
    normal_dmg4: [0.6566, 0.71, 0.7635, 0.8398, 0.8932, 0.9543, 1.0383, 1.1223, 1.2063, 1.2979, 1.3895, 1.4811, 1.5727, 1.6643, 1.756],
    charged_dmg1: [0.3988, 0.4312, 0.4637, 0.51, 0.5425, 0.5796, 0.6306, 0.6816, 0.7326, 0.7883, 0.8439, 0.8995, 0.9552, 1.0108, 1.0665],
    charged_dmg2: [0.5507, 0.5955, 0.6403, 0.7044, 0.7492, 0.8004, 0.8708, 0.9413, 1.0117, 1.0885, 1.1654, 1.2422, 1.3191, 1.3959, 1.4727],
    plunging_dmg1: [0.6393, 0.6914, 0.7434, 0.8177, 0.8698, 0.9293, 1.011, 1.0928, 1.1746, 1.2638, 1.353, 1.4422, 1.5314, 1.6206, 1.7098],
    plunging_dmg2: [1.2784, 1.3824, 1.4865, 1.6351, 1.7392, 1.8581, 2.0216, 2.1851, 2.3486, 2.527, 2.7054, 2.8838, 3.0622, 3.2405, 3.4189],
    plunging_dmg3: [1.5968, 1.7267, 1.8567, 2.0424, 2.1723, 2.3209, 2.5251, 2.7293, 2.9336, 3.1564, 3.3792, 3.602, 3.8248, 4.0476, 4.2704],
    elemental_skill_dmg1: [2.328, 2.5026, 2.6772, 2.91, 3.0846, 3.2592, 3.492, 3.7248, 3.9576, 4.1904, 4.4232, 4.656, 4.947, 5.238, 5.529],
    elemental_burst_dmg1: [4.064, 4.3688, 4.6736, 5.08, 5.3848, 5.6896, 6.096, 6.5024, 6.9088, 7.3152, 7.7216, 8.128, 8.636, 9.144, 9.652],
    elemental_burst_shield_hp: [0.0336, 0.0361, 0.0386, 0.042, 0.0445, 0.047, 0.0504, 0.0538, 0.0571, 0.0605, 0.0638, 0.0672, 0.0714, 0.0756, 0.0798],
    elemental_burst_shield_flat: [323.56, 355.92, 390.97, 428.73, 469.18, 512.33, 558.17, 606.71, 657.95, 711.88, 768.51, 827.84, 889.86, 954.58, 1022.0],
};

#[derive(Copy, Clone, Eq, PartialEq)]
#[derive(FromPrimitive, EnumString, EnumCountMacro)]
pub enum DahliaDamageEnum {
    Normal1,
    Normal2,
    Normal3_1,
    Normal3_2,
    Normal4,
    Charged1,
    Charged2,
    Plunging1,
    Plunging2,
    Plunging3,
    E,
    Q,
    QShield,
}

impl Into<usize> for DahliaDamageEnum {
    fn into(self) -> usize {
        self as usize
    }
}

impl DahliaDamageEnum {
    pub fn get_skill_type(&self) -> SkillType {
        use DahliaDamageEnum::*;
        match *self {
            Normal1 | Normal2 | Normal3_1 | Normal3_2 | Normal4 => SkillType::NormalAttack,
            Charged1 | Charged2 => SkillType::ChargedAttack,
            Plunging1 => SkillType::PlungingAttackInAction,
            Plunging2 | Plunging3 => SkillType::PlungingAttackOnGround,
            E => SkillType::ElementalSkill,
            _ => SkillType::ElementalBurst
        }
    }

    pub fn get_element(&self) -> Element {
        use DahliaDamageEnum::*;
        match *self {
            E | Q | QShield => Element::Hydro,
            _ => Element::Physical
        }
    }
}

pub struct Dahlia;

impl CharacterTrait for Dahlia {
    const STATIC_DATA: CharacterStaticData = CharacterStaticData {
        name: CharacterName::Dahlia,
        internal_name: "Dahlia",
        element: Element::Hydro,
        hp: [1049.0, 2694.0, 3477.0, 5208.0, 5765.0, 6631.0, 7373.0, 8239.0, 8796.0, 9661.0, 10217.0, 11083.0, 11640.0, 12506.0, 13371.0],
        atk: [16.0, 41.0, 53.0, 79.0, 87.0, 100.0, 111.0, 125.0, 133.0, 146.0, 154.0, 168.0, 176.0, 189.0, 237.0],
        def: [47.0, 121.0, 156.0, 233.0, 258.0, 297.0, 330.0, 369.0, 394.0, 432.0, 457.0, 496.0, 521.0, 560.0, 598.0],
        sub_stat: CharacterSubStatFamily::HP240,
        weapon_type: WeaponType::Sword,
        star: 4,
        skill_name1: locale!(
            zh_cn: "普通攻击·西风剑术·祭仪",
            en: "Normal Attack: Favonius Bladework - Ritual",
        ),
        skill_name2: locale!(
            zh_cn: "圣浸的礼典",
            en: "Immersive Ordinance",
        ),
        skill_name3: locale!(
            zh_cn: "纯耀的祷咏",
            en: "Radiant Psalter",
        ),
        name_locale: locale!(
            zh_cn: "塔利雅",
            en: "Dahlia",
        )
    };
    type SkillType = DahliaSkillType;
    const SKILL: Self::SkillType = DAHLIA_SKILL;
    type DamageEnumType = DahliaDamageEnum;
    type RoleEnum = DahliaDamageEnum; // Fix: use DahliaDamageEnum if RoleEnum is not needed or just use Default

    #[cfg(not(target_family = "wasm"))]
    const SKILL_MAP: CharacterSkillMap = CharacterSkillMap {
        skill1: Some(&[
            CharacterSkillMapItem { index: DahliaDamageEnum::Normal1 as usize, text: hit_n_dmg!(1) },
            CharacterSkillMapItem { index: DahliaDamageEnum::Normal2 as usize, text: hit_n_dmg!(2) },
            CharacterSkillMapItem { index: DahliaDamageEnum::Normal3_1 as usize, text: locale!(zh_cn: "三段伤害-1", en: "3-Hit DMG-1") },
            CharacterSkillMapItem { index: DahliaDamageEnum::Normal3_2 as usize, text: locale!(zh_cn: "三段伤害-2", en: "3-Hit DMG-2") },
            CharacterSkillMapItem { index: DahliaDamageEnum::Normal4 as usize, text: hit_n_dmg!(4) },
            CharacterSkillMapItem { index: DahliaDamageEnum::Charged1 as usize, text: locale!(zh_cn: "重击伤害-1", en: "Charged DMG-1") },
            CharacterSkillMapItem { index: DahliaDamageEnum::Charged2 as usize, text: locale!(zh_cn: "重击伤害-2", en: "Charged DMG-2") },
            CharacterSkillMapItem { index: DahliaDamageEnum::Plunging1 as usize, text: plunging_dmg!(1) },
            CharacterSkillMapItem { index: DahliaDamageEnum::Plunging2 as usize, text: plunging_dmg!(2) },
            CharacterSkillMapItem { index: DahliaDamageEnum::Plunging3 as usize, text: plunging_dmg!(3) },
        ]),
        skill2: Some(&[
            CharacterSkillMapItem { index: DahliaDamageEnum::E as usize, text: locale!(zh_cn: "技能伤害", en: "Skill DMG") },
        ]),
        skill3: Some(&[
            CharacterSkillMapItem { index: DahliaDamageEnum::Q as usize, text: locale!(zh_cn: "技能伤害", en: "Skill DMG") },
            CharacterSkillMapItem { index: DahliaDamageEnum::QShield as usize, text: locale!(zh_cn: "圣眷护盾吸收量", en: "Shield Absorption") },
        ])
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG_DATA: Option<&'static [ItemConfig]> = None;

    fn damage_internal<D: DamageBuilder>(context: &DamageContext<'_, D::AttributeType>, s: usize, _config: &CharacterSkillConfig, fumo: Option<Element>) -> D::Result {
        let s: DahliaDamageEnum = num::FromPrimitive::from_usize(s).unwrap();
        let (s1, s2, s3) = context.character_common_data.get_3_skill();

        let mut builder = D::new();

        match s {
            DahliaDamageEnum::QShield => {
                builder.add_hp_ratio("技能倍率", Self::SKILL.elemental_burst_shield_hp[s3]);
                builder.add_extra_damage("基础吸收量", Self::SKILL.elemental_burst_shield_flat[s3]);
                builder.shield(&context.attribute, Element::Hydro)
            }
            _ => {
                let ratio = match s {
                    DahliaDamageEnum::Normal1 => Self::SKILL.normal_dmg1[s1],
                    DahliaDamageEnum::Normal2 => Self::SKILL.normal_dmg2[s1],
                    DahliaDamageEnum::Normal3_1 => Self::SKILL.normal_dmg3_1[s1],
                    DahliaDamageEnum::Normal3_2 => Self::SKILL.normal_dmg3_2[s1],
                    DahliaDamageEnum::Normal4 => Self::SKILL.normal_dmg4[s1],
                    DahliaDamageEnum::Charged1 => Self::SKILL.charged_dmg1[s1],
                    DahliaDamageEnum::Charged2 => Self::SKILL.charged_dmg2[s1],
                    DahliaDamageEnum::Plunging1 => Self::SKILL.plunging_dmg1[s1],
                    DahliaDamageEnum::Plunging2 => Self::SKILL.plunging_dmg2[s1],
                    DahliaDamageEnum::Plunging3 => Self::SKILL.plunging_dmg3[s1],
                    DahliaDamageEnum::E => Self::SKILL.elemental_skill_dmg1[s2],
                    DahliaDamageEnum::Q => Self::SKILL.elemental_burst_dmg1[s3],
                    _ => 0.0
                };
                builder.add_atk_ratio("技能倍率", ratio);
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
    }

    fn new_effect<A: Attribute>(_common_data: &CharacterCommonData, _config: &CharacterConfig) -> Option<Box<dyn ChangeAttribute<A>>> {
        None
    }

    fn get_target_function_by_role(_role_index: usize, _team: &TeamQuantization, _c: &CharacterCommonData, _w: &WeaponCommonData) -> Box<dyn TargetFunction> {
        unimplemented!()
    }
}
