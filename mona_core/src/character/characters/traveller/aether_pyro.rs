use num_derive::FromPrimitive;
use crate::attribute::{Attribute, AttributeName};
use crate::character::character_common_data::CharacterCommonData;
use crate::character::{CharacterConfig, CharacterName, CharacterStaticData};
use crate::character::character_sub_stat::CharacterSubStatFamily;
use crate::character::characters::geo::albedo::AlbedoRoleEnum;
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

pub struct AetherPyroSkillType {
    pub normal_dmg1: [f64; 15],
    pub normal_dmg2: [f64; 15],
    pub normal_dmg3: [f64; 15],
    pub normal_dmg4: [f64; 15],
    pub normal_dmg5: [f64; 15],
    pub charged_dmg11: [f64; 15],
    pub charged_dmg12: [f64; 15],
    pub plunging_dmg1: [f64; 15],
    pub plunging_dmg2: [f64; 15],
    pub plunging_dmg3: [f64; 15],

    pub e_tap_dmg: [f64; 15],
    pub e_hold_dmg: [f64; 15],
    pub e_dot_dmg: [f64; 15],

    pub q_dmg: [f64; 15],
}

const AETHER_PYRO_SKILL: AetherPyroSkillType = AetherPyroSkillType {
    normal_dmg1: [0.4446, 0.4808, 0.517, 0.5687, 0.6049, 0.6463, 0.7031, 0.76, 0.8169, 0.8789, 0.9409, 1.003, 1.065, 1.1271, 1.1891],
    normal_dmg2: [0.4343, 0.4697, 0.505, 0.5555, 0.5909, 0.6313, 0.6868, 0.7423, 0.7979, 0.8585, 0.9191, 0.9797, 1.0403, 1.1009, 1.1615],
    normal_dmg3: [0.5298, 0.5729, 0.616, 0.6776, 0.7207, 0.77, 0.8378, 0.9055, 0.9733, 1.0472, 1.1211, 1.195, 1.269, 1.3429, 1.4168],
    normal_dmg4: [0.5831, 0.6305, 0.678, 0.7458, 0.7933, 0.8475, 0.9221, 0.9967, 1.0712, 1.1526, 1.234, 1.3153, 1.3967, 1.478, 1.5594],
    normal_dmg5: [0.7078, 0.7654, 0.823, 0.9053, 0.9629, 1.0288, 1.1193, 1.2098, 1.3003, 1.3991, 1.4979, 1.5966, 1.6954, 1.7941, 1.8929],
    charged_dmg11: [0.559, 0.6045, 0.65, 0.715, 0.7605, 0.8125, 0.884, 0.9555, 1.027, 1.105, 1.183, 1.261, 1.339, 1.417, 1.495],
    charged_dmg12: [0.6072, 0.6566, 0.706, 0.7766, 0.826, 0.8825, 0.9602, 1.0378, 1.1155, 1.2002, 1.2849, 1.3696, 1.4544, 1.5391, 1.6238],
    plunging_dmg1: [0.6393, 0.6914, 0.7434, 0.8177, 0.8698, 0.9293, 1.011, 1.0928, 1.1746, 1.2638, 1.353, 1.4422, 1.5314, 1.6206, 1.7098],
    plunging_dmg2: [1.2784, 1.3824, 1.4865, 1.6351, 1.7392, 1.8581, 2.0216, 2.1851, 2.3486, 2.527, 2.7054, 2.8838, 3.0622, 3.2405, 3.4189],
    plunging_dmg3: [1.5968, 1.7267, 1.8567, 2.0424, 2.1723, 2.3209, 2.5251, 2.7293, 2.9336, 3.1564, 3.3792, 3.602, 3.8248, 4.0476, 4.2704],
    e_tap_dmg: [0.2808, 0.3019, 0.3229, 0.351, 0.3721, 0.3931, 0.4212, 0.4493, 0.4774, 0.5054, 0.5335, 0.5616, 0.5967, 0.6318, 0.6669],
    e_hold_dmg: [0.988, 1.0621, 1.1362, 1.235, 1.3091, 1.3832, 1.482, 1.5808, 1.6796, 1.7784, 1.8772, 1.976, 2.0995, 2.223, 2.3465],
    e_dot_dmg: [0.8144, 0.8755, 0.9366, 1.018, 1.0791, 1.1402, 1.2216, 1.303, 1.3845, 1.4659, 1.5474, 1.6288, 1.7306, 1.8324, 1.9342],
    q_dmg: [4.272, 4.5924, 4.9128, 5.34, 5.6604, 5.9808, 6.408, 6.8352, 7.2624, 7.6896, 8.1168, 8.544, 9.078, 9.612, 10.146],
};

pub struct AetherPyroEffect {
    pub c1: bool,
    pub c4: bool,
    pub c6: bool,
    pub nightsoul_state: bool,
    pub after_q: bool,
    pub foreign_starfire_active: bool,
}

impl<A: Attribute> ChangeAttribute<A> for AetherPyroEffect {
    fn change_attribute(&self, attribute: &mut A) {
        if self.c1 {
            attribute.set_value_by(AttributeName::BonusBase, "命座1流光的星火", 0.06);
            if self.nightsoul_state {
                attribute.set_value_by(AttributeName::BonusBase, "命座1流光的星火-夜魂", 0.09);
            }
        }
        if self.c4 && self.after_q {
            attribute.set_value_by(AttributeName::BonusPyro, "命座4燎灼的烈火", 0.20);
        }
        if self.c6 && self.nightsoul_state {
            attribute.set_value_by(AttributeName::CriticalDamageNormalAttack, "命座6永燃的圣火", 0.40);
            attribute.set_value_by(AttributeName::CriticalDamageChargedAttack, "命座6永燃的圣火", 0.40);
            attribute.set_value_by(AttributeName::CriticalDamagePlungingAttack, "命座6永燃的圣火", 0.40);
        }
        if self.foreign_starfire_active {
            attribute.set_value_by(AttributeName::USER1, "异邦的星火·火噬", 1.0);
        }
    }
}

#[derive(Copy, Clone, Eq, PartialEq)]
#[derive(FromPrimitive, EnumCountMacro, EnumString)]
pub enum AetherPyroDamageEnum {
    Normal1,
    Normal2,
    Normal3,
    Normal4,
    Normal5,
    Charged11,
    Charged12,
    Plunging1,
    Plunging2,
    Plunging3,
    E1, // Tap DoT
    E2, // Hold Hit
    E3, // Hold DoT
    Q1, // Skill DMG
}

impl Into<usize> for AetherPyroDamageEnum {
    fn into(self) -> usize {
        self as usize
    }
}

impl AetherPyroDamageEnum {
    pub fn get_element(&self) -> Element {
        use AetherPyroDamageEnum::*;

        match *self {
            Normal1 | Normal2 | Normal3 | Normal4 | Normal5 | Charged11 | Charged12 | Plunging1 | Plunging2 | Plunging3 => Element::Physical,
            E1 | E2 | E3 | Q1 => Element::Pyro,
        }
    }

    pub fn get_skill_type(&self) -> SkillType {
        use AetherPyroDamageEnum::*;

        match *self {
            Normal1 | Normal2 | Normal3 | Normal4 | Normal5 => SkillType::NormalAttack,
            Charged11 | Charged12 => SkillType::ChargedAttack,
            Plunging1 => SkillType::PlungingAttackInAction,
            Plunging2 | Plunging3 => SkillType::PlungingAttackOnGround,
            E1 | E2 | E3 => SkillType::ElementalSkill,
            Q1 => SkillType::ElementalBurst
        }
    }
}

pub struct AetherPyro;

impl CharacterTrait for AetherPyro {
    const STATIC_DATA: CharacterStaticData = CharacterStaticData {
        name: CharacterName::AetherPyro,
        internal_name: "PlayerBoy",
        element: Element::Pyro,
        hp: [912.0, 2342.0, 3024.0, 4529.0, 5013.0, 5766.0, 6411.0, 7164.0, 7648.0, 8401.0, 8885.0, 9638.0, 10122.0, 10875.0, 11627.0],
        atk: [18.0, 46.0, 59.0, 88.0, 98.0, 113.0, 125.0, 140.0, 149.0, 164.0, 174.0, 188.0, 198.0, 212.0, 267.0],
        def: [57.0, 147.0, 190.0, 284.0, 315.0, 362.0, 402.0, 450.0, 480.0, 527.0, 558.0, 605.0, 635.0, 683.0, 730.0],
        sub_stat: CharacterSubStatFamily::ATK240,
        weapon_type: WeaponType::Sword,
        star: 5,
        skill_name1: locale!(
            zh_cn: "普通攻击·异邦烈焰",
            en: "Normal Attack: Foreign Flare",
        ),
        skill_name2: locale!(
            zh_cn: "流火剑",
            en: "Flowing Fire Sword",
        ),
        skill_name3: locale!(
            zh_cn: "灼火燎原",
            en: "Scorching Prairie",
        ),
        name_locale: locale!(
            zh_cn: "空-火",
            en: "Aether(Pyro)",
        )
    };
    type SkillType = AetherPyroSkillType;
    const SKILL: Self::SkillType = AETHER_PYRO_SKILL;
    type DamageEnumType = AetherPyroDamageEnum;
    type RoleEnum = ();

    #[cfg(not(target_family = "wasm"))]
    const SKILL_MAP: CharacterSkillMap = CharacterSkillMap {
        skill1: Some(&[
            CharacterSkillMapItem { index: AetherPyroDamageEnum::Normal1 as usize, text: hit_n_dmg!(1) },
            CharacterSkillMapItem { index: AetherPyroDamageEnum::Normal2 as usize, text: hit_n_dmg!(2) },
            CharacterSkillMapItem { index: AetherPyroDamageEnum::Normal3 as usize, text: hit_n_dmg!(3) },
            CharacterSkillMapItem { index: AetherPyroDamageEnum::Normal4 as usize, text: hit_n_dmg!(4) },
            CharacterSkillMapItem { index: AetherPyroDamageEnum::Normal5 as usize, text: hit_n_dmg!(5) },
            CharacterSkillMapItem { index: AetherPyroDamageEnum::Charged11 as usize, text: locale!(zh_cn: "重击伤害-1", en: "Charged Attack-1") },
            CharacterSkillMapItem { index: AetherPyroDamageEnum::Charged12 as usize, text: locale!(zh_cn: "重击伤害-2", en: "Charged Attack-2") },
            CharacterSkillMapItem { index: AetherPyroDamageEnum::Plunging1 as usize, text: plunging_dmg!(1) },
            CharacterSkillMapItem { index: AetherPyroDamageEnum::Plunging2 as usize, text: plunging_dmg!(2) },
            CharacterSkillMapItem { index: AetherPyroDamageEnum::Plunging3 as usize, text: plunging_dmg!(3) },
        ]),
        skill2: Some(&[
            CharacterSkillMapItem { index: AetherPyroDamageEnum::E1 as usize, text: locale!(zh_cn: "焰烈之槛伤害", en: "Blazing Pillar DMG") },
            CharacterSkillMapItem { index: AetherPyroDamageEnum::E2 as usize, text: locale!(zh_cn: "长按伤害", en: "Hold DMG") },
            CharacterSkillMapItem { index: AetherPyroDamageEnum::E3 as usize, text: locale!(zh_cn: "灼火之槛伤害", en: "Scorching Pillar DMG") },
        ]),
        skill3: Some(&[
            CharacterSkillMapItem { index: AetherPyroDamageEnum::Q1 as usize, text: locale!(zh_cn: "技能伤害", en: "Skill DMG") },
        ])
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG_DATA: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "nightsoul_state",
            title: locale!(
                zh_cn: "夜魂加持状态",
                en: "Nightsoul Blessing State"
            ),
            config: ItemConfigType::Bool { default: false }
        },
        ItemConfig {
            name: "after_q",
            title: locale!(
                zh_cn: "施放元素爆发后",
                en: "After Elemental Burst"
            ),
            config: ItemConfigType::Bool { default: false }
        },
        ItemConfig {
            name: "foreign_starfire_active",
            title: locale!(
                zh_cn: "异邦的星火·火噬（2层圣火之刃）",
                en: "Foreign Starfire: Inferno (2 Sacred Flame Blades)"
            ),
            config: ItemConfigType::Bool { default: false }
        }
    ]);

    fn damage_internal<D: DamageBuilder>(context: &DamageContext<'_, D::AttributeType>, s: usize, config: &CharacterSkillConfig, fumo: Option<Element>) -> D::Result {
        let s: AetherPyroDamageEnum = num::FromPrimitive::from_usize(s).unwrap();
        let (s1, s2, s3) = context.character_common_data.get_3_skill();

        use AetherPyroDamageEnum::*;
        let ratio = match s {
            Normal1 => AETHER_PYRO_SKILL.normal_dmg1[s1],
            Normal2 => AETHER_PYRO_SKILL.normal_dmg2[s1],
            Normal3 => AETHER_PYRO_SKILL.normal_dmg3[s1],
            Normal4 => AETHER_PYRO_SKILL.normal_dmg4[s1],
            Normal5 => AETHER_PYRO_SKILL.normal_dmg5[s1],
            Charged11 => AETHER_PYRO_SKILL.charged_dmg11[s1],
            Charged12 => AETHER_PYRO_SKILL.charged_dmg12[s1],
            Plunging1 => AETHER_PYRO_SKILL.plunging_dmg1[s1],
            Plunging2 => AETHER_PYRO_SKILL.plunging_dmg2[s1],
            Plunging3 => AETHER_PYRO_SKILL.plunging_dmg3[s1],
            E1 => AETHER_PYRO_SKILL.e_tap_dmg[s2],
            E2 => AETHER_PYRO_SKILL.e_hold_dmg[s2],
            E3 => AETHER_PYRO_SKILL.e_dot_dmg[s2],
            Q1 => AETHER_PYRO_SKILL.q_dmg[s3],
        };

        let mut builder = D::new();
        builder.add_atk_ratio("技能倍率", ratio);

        let nightsoul_state = match *config {
            CharacterSkillConfig::AetherPyro { nightsoul_state } => nightsoul_state,
            _ => false
        };

        let foreign_starfire_active = context.attribute.get_value(AttributeName::USER1) > 0.5;

        if foreign_starfire_active && (s == Charged11 || s == Charged12) {
            builder.add_extra_damage("异邦的星火·火噬", context.attribute.get_value(AttributeName::ATK) * 2.0);
        }

        let element = if foreign_starfire_active && (s == Charged11 || s == Charged12) {
            Element::Pyro
        } else if context.character_common_data.constellation >= 6 && nightsoul_state {
            match s {
                Normal1 | Normal2 | Normal3 | Normal4 | Normal5 | Charged11 | Charged12 | Plunging1 | Plunging2 | Plunging3 => Element::Pyro,
                _ => s.get_element()
            }
        } else {
            s.get_element()
        };

        builder.damage(
            &context.attribute,
            &context.enemy,
            element,
            s.get_skill_type(),
            context.character_common_data.level,
            fumo,
        )
    }

    fn new_effect<A: Attribute>(common_data: &CharacterCommonData, config: &CharacterConfig) -> Option<Box<dyn ChangeAttribute<A>>> {
        let (nightsoul_state, after_q, foreign_starfire_active) = match *config {
            CharacterConfig::AetherPyro { nightsoul_state, after_q, foreign_starfire_active } => (nightsoul_state, after_q, foreign_starfire_active),
            _ => (false, false, false)
        };

        Some(Box::new(AetherPyroEffect {
            c1: common_data.constellation >= 1,
            c4: common_data.constellation >= 4,
            c6: common_data.constellation >= 6,
            nightsoul_state,
            after_q,
            foreign_starfire_active,
        }))
    }

    fn get_target_function_by_role(role_index: usize, team: &TeamQuantization, c: &CharacterCommonData, w: &WeaponCommonData) -> Box<dyn TargetFunction> {
        unimplemented!()
    }
}
