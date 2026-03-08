use num_derive::FromPrimitive;
use crate::attribute::{Attribute, AttributeName};
use crate::character::character_common_data::CharacterCommonData;
use crate::character::{CharacterConfig, CharacterName, CharacterStaticData};
use crate::character::character_sub_stat::CharacterSubStatFamily;
use crate::character::skill_config::CharacterSkillConfig;
use crate::character::traits::{CharacterSkillMap, CharacterSkillMapItem, CharacterTrait};
use crate::common::{ChangeAttribute, Element, SkillType, WeaponType};
use crate::damage::damage_builder::DamageBuilder;
use crate::damage::DamageContext;
use crate::target_functions::TargetFunction;
use crate::team::TeamQuantization;
use crate::weapon::weapon_common_data::WeaponCommonData;
use strum_macros::{EnumCount as EnumCountMacro, EnumString};
use strum::EnumCount;
use std::str::FromStr;
use crate::common::i18n::{hit_n_dmg, locale, plunging_dmg};
use crate::common::item_config_type::{ItemConfig, ItemConfigType};

pub struct AetherHydroSkillType {
    pub normal_dmg1: [f64; 15],
    pub normal_dmg2: [f64; 15],
    pub normal_dmg3: [f64; 15],
    pub normal_dmg4: [f64; 15],
    pub normal_dmg5: [f64; 15],
    pub charged_dmg1: [f64; 15],
    pub charged_dmg2: [f64; 15],
    pub plunging_dmg1: [f64; 15],
    pub plunging_dmg2: [f64; 15],
    pub plunging_dmg3: [f64; 15],

    pub e_eruption: [f64; 15],
    pub e_dewdrop: [f64; 15],
    pub e_thorn: [f64; 15],
    pub e_suffusion: [f64; 15],

    pub q_dot: [f64; 15],
}

pub const AETHER_HYDRO_SKILL: AetherHydroSkillType = AetherHydroSkillType {
    normal_dmg1: [0.4446, 0.4808, 0.517, 0.5687, 0.6049, 0.6463, 0.7031, 0.76, 0.8169, 0.8789, 0.9409, 1.003, 1.065, 1.1271, 1.1891],
    normal_dmg2: [0.4343, 0.4697, 0.505, 0.5555, 0.5909, 0.6313, 0.6868, 0.7424, 0.7979, 0.8585, 0.9191, 0.9797, 1.0403, 1.1009, 1.1615],
    normal_dmg3: [0.5298, 0.5729, 0.616, 0.6776, 0.7207, 0.77, 0.8378, 0.9055, 0.9733, 1.0472, 1.1211, 1.195, 1.269, 1.3429, 1.4168],
    normal_dmg4: [0.5831, 0.6305, 0.678, 0.7458, 0.7933, 0.8475, 0.9221, 0.9967, 1.0712, 1.1526, 1.234, 1.3153, 1.3967, 1.478, 1.5594],
    normal_dmg5: [0.7078, 0.7654, 0.823, 0.9053, 0.9629, 1.0288, 1.1193, 1.2098, 1.3003, 1.3991, 1.4979, 1.5966, 1.6954, 1.7941, 1.8929],
    charged_dmg1: [0.559, 0.6045, 0.65, 0.715, 0.7605, 0.8125, 0.884, 0.9555, 1.027, 1.105, 1.183, 1.261, 1.339, 1.417, 1.495],
    charged_dmg2: [0.6072, 0.6566, 0.706, 0.7766, 0.826, 0.8825, 0.9602, 1.0378, 1.1155, 1.2002, 1.2849, 1.3696, 1.4544, 1.5391, 1.6238],
    plunging_dmg1: [0.6393, 0.6914, 0.7434, 0.8177, 0.8698, 0.9293, 1.011, 1.0928, 1.1746, 1.2638, 1.353, 1.4422, 1.5314, 1.6206, 1.7098],
    plunging_dmg2: [1.2784, 1.3824, 1.4865, 1.6351, 1.7392, 1.8581, 2.0216, 2.1851, 2.3486, 2.527, 2.7054, 2.8838, 3.0622, 3.2405, 3.4189],
    plunging_dmg3: [1.5968, 1.7267, 1.8567, 2.0424, 2.1723, 2.3209, 2.5251, 2.7293, 2.9336, 3.1564, 3.3792, 3.602, 3.8248, 4.0476, 4.2704],
    e_eruption: [1.8928, 2.0348, 2.1767, 2.366, 2.508, 2.6499, 2.8392, 3.0285, 3.2178, 3.407, 3.5963, 3.7856, 4.0222, 4.2588, 4.4954],
    e_dewdrop: [0.328, 0.3526, 0.3772, 0.41, 0.4346, 0.4592, 0.492, 0.5248, 0.5576, 0.5904, 0.6232, 0.656, 0.697, 0.738, 0.779],
    e_thorn: [0.328, 0.3526, 0.3772, 0.41, 0.4346, 0.4592, 0.492, 0.5248, 0.5576, 0.5904, 0.6232, 0.656, 0.697, 0.738, 0.779],
    e_suffusion: [0.0064, 0.0069, 0.0074, 0.008, 0.0085, 0.009, 0.0096, 0.0102, 0.0109, 0.0115, 0.0122, 0.0128, 0.0136, 0.0144, 0.0152],
    q_dot: [1.0187, 1.0951, 1.1715, 1.2733, 1.3497, 1.4261, 1.528, 1.6299, 1.7317, 1.8336, 1.9355, 2.0373, 2.1647, 2.292, 2.4193],
};

#[derive(Copy, Clone, EnumString, EnumCountMacro, FromPrimitive)]
pub enum AetherHydroDamageEnum {
    Normal1,
    Normal2,
    Normal3,
    Normal4,
    Normal5,
    Charged1,
    Charged2,
    Plunging1,
    Plunging2,
    Plunging3,
    EEruption,
    EDewdrop,
    EThorn,
    QDot,
}

impl Into<usize> for AetherHydroDamageEnum {
    fn into(self) -> usize {
        self as usize
    }
}

impl AetherHydroDamageEnum {
    pub fn get_element(&self) -> Element {
        use AetherHydroDamageEnum::*;
        match *self {
            Normal1 | Normal2 | Normal3 | Normal4 | Normal5 | Charged1 | Charged2 | Plunging1 | Plunging2 | Plunging3 => Element::Physical,
            _ => Element::Hydro
        }
    }

    pub fn get_skill_type(&self) -> SkillType {
        use AetherHydroDamageEnum::*;
        match *self {
            Normal1 | Normal2 | Normal3 | Normal4 | Normal5 => SkillType::NormalAttack,
            Charged1 | Charged2 => SkillType::ChargedAttack,
            Plunging1 => SkillType::PlungingAttackInAction,
            Plunging2 | Plunging3 => SkillType::PlungingAttackOnGround,
            EEruption | EDewdrop | EThorn => SkillType::ElementalSkill,
            QDot => SkillType::ElementalBurst,
        }
    }
}

pub struct AetherHydroEffect {
    pub suffusion: bool,
    pub hp_consumed: f64,
}

impl AetherHydroEffect {
    pub fn new(config: &CharacterConfig) -> AetherHydroEffect {
        match config {
            CharacterConfig::AetherHydro { suffusion, hp_consumed } => AetherHydroEffect {
                suffusion: *suffusion,
                hp_consumed: *hp_consumed,
            },
            _ => AetherHydroEffect {
                suffusion: false,
                hp_consumed: 0.0,
            }
        }
    }
}

impl<T: Attribute> ChangeAttribute<T> for AetherHydroEffect {
    fn change_attribute(&self, attribute: &mut T) {
        if self.suffusion {
            attribute.set_value_by(AttributeName::USER2, "AetherHydro Suffusion", 1.0);
        }
        if self.hp_consumed > 0.0 {
            attribute.set_value_by(AttributeName::USER1, "AetherHydro HP Consumed", self.hp_consumed);
        }
    }
}

pub struct AetherHydro;

impl CharacterTrait for AetherHydro {
    const STATIC_DATA: CharacterStaticData = CharacterStaticData {
        name: CharacterName::AetherHydro,
        internal_name: "PlayerBoy",
        element: Element::Hydro,
        hp: [912.0, 2342.0, 3024.0, 4529.0, 5031.0, 5766.0, 6411.0, 7164.0, 7648.0, 8401.0, 8885.0, 9638.0, 10122.0, 10875.0, 11627.0],
        atk: [18.0, 46.0, 59.0, 88.0, 98.0, 113.0, 125.0, 140.0, 149.0, 164.0, 174.0, 188.0, 198.0, 212.0, 267.0],
        def: [57.0, 147.0, 190.0, 284.0, 315.0, 362.0, 402.0, 450.0, 480.0, 527.0, 558.0, 605.0, 635.0, 683.0, 730.0],
        sub_stat: CharacterSubStatFamily::ATK240,
        weapon_type: WeaponType::Sword,
        star: 5,
        skill_name1: locale!(
            zh_cn: "普通攻击·异邦激流",
            en: "Normal Attack: Foreign Stream",
        ),
        skill_name2: locale!(
            zh_cn: "水纹剑",
            en: "Aquacrest Saber",
        ),
        skill_name3: locale!(
            zh_cn: "扬水制流",
            en: "Rising Waters",
        ),
        name_locale: locale!(
            zh_cn: "空(水)",
            en: "Aether(Hydro)",
        ),
    };

    type DamageEnumType = AetherHydroDamageEnum;
    type RoleEnum = crate::character::characters::traveller::aether_anemo::AetherAnemoRoleEnum;
    type SkillType = AetherHydroSkillType;
    const SKILL: Self::SkillType = AETHER_HYDRO_SKILL;

    #[cfg(not(target_family = "wasm"))]
    const SKILL_MAP: CharacterSkillMap = CharacterSkillMap {
        skill1: Some(&[
            CharacterSkillMapItem { index: AetherHydroDamageEnum::Normal1 as usize, text: hit_n_dmg!(1) },
            CharacterSkillMapItem { index: AetherHydroDamageEnum::Normal2 as usize, text: hit_n_dmg!(2) },
            CharacterSkillMapItem { index: AetherHydroDamageEnum::Normal3 as usize, text: hit_n_dmg!(3) },
            CharacterSkillMapItem { index: AetherHydroDamageEnum::Normal4 as usize, text: hit_n_dmg!(4) },
            CharacterSkillMapItem { index: AetherHydroDamageEnum::Normal5 as usize, text: hit_n_dmg!(5) },
            CharacterSkillMapItem { index: AetherHydroDamageEnum::Charged1 as usize, text: locale!(zh_cn: "重击伤害", en: "Charged Attack DMG") },
            CharacterSkillMapItem { index: AetherHydroDamageEnum::Plunging1 as usize, text: plunging_dmg!(1) },
            CharacterSkillMapItem { index: AetherHydroDamageEnum::Plunging2 as usize, text: plunging_dmg!(2) },
            CharacterSkillMapItem { index: AetherHydroDamageEnum::Plunging3 as usize, text: plunging_dmg!(3) },
        ]),
        skill2: Some(&[
            CharacterSkillMapItem { index: AetherHydroDamageEnum::EEruption as usize, text: locale!(zh_cn: "喷发激流伤害", en: "Eruption DMG") },
            CharacterSkillMapItem { index: AetherHydroDamageEnum::EDewdrop as usize, text: locale!(zh_cn: "露滴伤害", en: "Dewdrop DMG") },
            CharacterSkillMapItem { index: AetherHydroDamageEnum::EThorn as usize, text: locale!(zh_cn: "灵息之刺伤害", en: "Spiritbreath Thorn DMG") },
        ]),
        skill3: Some(&[
            CharacterSkillMapItem { index: AetherHydroDamageEnum::QDot as usize, text: locale!(zh_cn: "技能伤害", en: "Skill DMG") },
        ]),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG_DATA: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "suffusion",
            title: locale!(
                zh_cn: "充盈（生命值>50%）",
                en: "Suffusion (HP > 50%)"
            ),
            config: ItemConfigType::Bool { default: true }
        },
        ItemConfig {
            name: "hp_consumed",
            title: locale!(
                zh_cn: "充盈消耗生命值",
                en: "HP Consumed by Suffusion"
            ),
            config: ItemConfigType::Float { min: 0.0, max: 12000.0, default: 0.0 }
        }
    ]);

    #[cfg(not(target_family = "wasm"))]
    const CONFIG_SKILL: Option<&'static [ItemConfig]> = None;

    fn damage_internal<D: DamageBuilder>(context: &DamageContext<'_, D::AttributeType>, s: usize, _config: &CharacterSkillConfig, fumo: Option<Element>) -> D::Result {
        let s: AetherHydroDamageEnum = num::FromPrimitive::from_usize(s).unwrap();
        let (s1, s2, s3) = context.character_common_data.get_3_skill();

        use AetherHydroDamageEnum::*;
        let ratio = match s {
            Normal1 => AETHER_HYDRO_SKILL.normal_dmg1[s1],
            Normal2 => AETHER_HYDRO_SKILL.normal_dmg2[s1],
            Normal3 => AETHER_HYDRO_SKILL.normal_dmg3[s1],
            Normal4 => AETHER_HYDRO_SKILL.normal_dmg4[s1],
            Normal5 => AETHER_HYDRO_SKILL.normal_dmg5[s1],
            Charged1 => AETHER_HYDRO_SKILL.charged_dmg1[s1],
            Charged2 => AETHER_HYDRO_SKILL.charged_dmg2[s1],
            Plunging1 => AETHER_HYDRO_SKILL.plunging_dmg1[s1],
            Plunging2 => AETHER_HYDRO_SKILL.plunging_dmg2[s1],
            Plunging3 => AETHER_HYDRO_SKILL.plunging_dmg3[s1],
            EEruption => AETHER_HYDRO_SKILL.e_eruption[s2],
            EDewdrop => AETHER_HYDRO_SKILL.e_dewdrop[s2],
            EThorn => AETHER_HYDRO_SKILL.e_thorn[s2],
            QDot => AETHER_HYDRO_SKILL.q_dot[s3],
        };

        let mut builder = D::new();
        builder.add_atk_ratio("技能倍率", ratio);

        let suffusion = context.attribute.get_value(AttributeName::USER2) > 0.5;
        let hp_consumed = context.attribute.get_value(AttributeName::USER1);

        if s as usize == EDewdrop as usize && suffusion {
            let bonus_ratio = AETHER_HYDRO_SKILL.e_suffusion[s2];
            builder.add_hp_ratio("充盈伤害增加", bonus_ratio);
        }

        if s as usize == EEruption as usize {
            let bonus = (hp_consumed * 0.45).min(5000.0);
            if bonus > 0.0 {
                builder.add_extra_damage("澄明的净水", bonus);
            }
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

    fn new_effect<A: Attribute>(_common_data: &CharacterCommonData, config: &CharacterConfig) -> Option<Box<dyn ChangeAttribute<A>>> {
        Some(Box::new(AetherHydroEffect::new(config)))
    }

    fn get_target_function_by_role(role_index: usize, team: &TeamQuantization, c: &CharacterCommonData, w: &WeaponCommonData) -> Box<dyn TargetFunction> {
        unimplemented!()
    }
}

pub enum AetherHydroRoleEnum {}
