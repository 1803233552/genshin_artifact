use num_derive::FromPrimitive;
use crate::attribute::{Attribute, AttributeName, AttributeCommon};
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

pub struct AetherDendroSkillType {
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

    pub skill_dmg: [f64; 15],
    pub lamp_dmg: [f64; 15],
    pub explosion_dmg: [f64; 15],
}

pub const AETHER_DENDRO_SKILL: AetherDendroSkillType = AetherDendroSkillType {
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
    skill_dmg: [2.304, 2.4768, 2.6496, 2.88, 3.0528, 3.2256, 3.456, 3.6864, 3.9168, 4.1472, 4.3776, 4.608, 4.896, 5.184, 5.472],
    lamp_dmg: [0.8016, 0.8617, 0.9218, 1.002, 1.0621, 1.1222, 1.2024, 1.2826, 1.3627, 1.4429, 1.523, 1.6032, 1.7034, 1.8036, 1.9038],
    explosion_dmg: [4.008, 4.3086, 4.6092, 5.01, 5.3106, 5.6112, 6.012, 6.4128, 6.8136, 7.2144, 7.6152, 8.016, 8.517, 9.018, 9.519],
};

#[derive(Copy, Clone, EnumString, EnumCountMacro, FromPrimitive)]
pub enum AetherDendroDamageEnum {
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
    Skill,
    Lamp,
    Explosion,
}

impl Into<usize> for AetherDendroDamageEnum {
    fn into(self) -> usize {
        self as usize
    }
}

impl AetherDendroDamageEnum {
    pub fn get_element(&self) -> Element {
        use AetherDendroDamageEnum::*;
        match *self {
            Normal1 | Normal2 | Normal3 | Normal4 | Normal5 | Charged1 | Charged2 | Plunging1 | Plunging2 | Plunging3 => Element::Physical,
            _ => Element::Dendro
        }
    }

    pub fn get_skill_type(&self) -> SkillType {
        use AetherDendroDamageEnum::*;
        match *self {
            Normal1 | Normal2 | Normal3 | Normal4 | Normal5 => SkillType::NormalAttack,
            Charged1 | Charged2 => SkillType::ChargedAttack,
            Plunging1 => SkillType::PlungingAttackInAction,
            Plunging2 | Plunging3 => SkillType::PlungingAttackOnGround,
            Skill => SkillType::ElementalSkill,
            Lamp | Explosion => SkillType::ElementalBurst,
        }
    }
}

pub struct AetherDendroEffect {
    pub p1_stacks: usize,
    pub burst_transform: usize, // 0: None, 1: Hydro, 2: Electro, 3: Pyro
    pub has_talent1: bool,
    pub has_talent2: bool,
    pub c6_active: bool,
}

impl AetherDendroEffect {
    pub fn new(common_data: &CharacterCommonData, config: &CharacterConfig) -> AetherDendroEffect {
        match config {
            CharacterConfig::AetherDendro { p1_stacks, burst_transform } => AetherDendroEffect {
                p1_stacks: *p1_stacks,
                burst_transform: *burst_transform,
                has_talent1: common_data.has_talent1,
                has_talent2: common_data.has_talent2,
                c6_active: common_data.constellation >= 6,
            },
            _ => AetherDendroEffect {
                p1_stacks: 0,
                burst_transform: 0,
                has_talent1: false,
                has_talent2: false,
                c6_active: false,
            }
        }
    }
}

impl<T: Attribute> ChangeAttribute<T> for AetherDendroEffect {
    fn change_attribute(&self, attribute: &mut T) {
        if self.has_talent1 && self.p1_stacks > 0 {
            let stacks = self.p1_stacks.min(10) as f64;
            attribute.set_value_by(AttributeName::ElementalMastery, "AetherDendro Talent 1", stacks * 6.0);
        }

        if self.has_talent2 {
            attribute.add_edge1(
                AttributeName::ElementalMastery,
                AttributeName::BonusElementalSkill,
                Box::new(|em, _| em * 0.0015),
                Box::new(|grad, _x1, _x2| (grad * 0.0015, 0.0)),
                "AetherDendro Talent 2"
            );
            attribute.add_edge1(
                AttributeName::ElementalMastery,
                AttributeName::BonusElementalBurst,
                Box::new(|em, _| em * 0.001),
                Box::new(|grad, _x1, _x2| (grad * 0.001, 0.0)),
                "AetherDendro Talent 2"
            );
        }

        if self.c6_active && self.p1_stacks > 0 {
            attribute.set_value_by(AttributeName::BonusDendro, "AetherDendro C6", 0.12);
            match self.burst_transform {
                1 => attribute.set_value_by(AttributeName::BonusHydro, "AetherDendro C6", 0.12),
                2 => attribute.set_value_by(AttributeName::BonusElectro, "AetherDendro C6", 0.12),
                3 => attribute.set_value_by(AttributeName::BonusPyro, "AetherDendro C6", 0.12),
                _ => {}
            }
        }
    }
}

pub struct AetherDendro;

impl CharacterTrait for AetherDendro {
    const STATIC_DATA: CharacterStaticData = CharacterStaticData {
        name: CharacterName::AetherDendro,
        internal_name: "PlayerBoy",
        element: Element::Dendro,
        hp: [912.0, 2342.0, 3024.0, 4529.0, 5031.0, 5766.0, 6411.0, 7164.0, 7648.0, 8401.0, 8885.0, 9638.0, 10122.0, 10875.0, 11627.0],
        atk: [18.0, 46.0, 59.0, 88.0, 98.0, 113.0, 125.0, 140.0, 149.0, 164.0, 174.0, 188.0, 198.0, 212.0, 267.0],
        def: [57.0, 147.0, 190.0, 284.0, 315.0, 362.0, 402.0, 450.0, 480.0, 527.0, 558.0, 605.0, 635.0, 683.0, 730.0],
        sub_stat: CharacterSubStatFamily::ATK240,
        weapon_type: WeaponType::Sword,
        star: 5,
        skill_name1: locale!(
            zh_cn: "普通攻击·异邦草翦",
            en: "Normal Attack: Foreign Fieldcleaver",
        ),
        skill_name2: locale!(
            zh_cn: "草缘剑",
            en: "Razorgrass Blade",
        ),
        skill_name3: locale!(
            zh_cn: "偃草若化",
            en: "Surgent Manifestation",
        ),
        name_locale: locale!(
            zh_cn: "空(草)",
            en: "Aether(Dendro)",
        ),
    };

    type DamageEnumType = AetherDendroDamageEnum;
    type RoleEnum = crate::character::characters::traveller::aether_anemo::AetherAnemoRoleEnum;
    type SkillType = AetherDendroSkillType;
    const SKILL: Self::SkillType = AETHER_DENDRO_SKILL;

    #[cfg(not(target_family = "wasm"))]
    const SKILL_MAP: CharacterSkillMap = CharacterSkillMap {
        skill1: Some(&[
            CharacterSkillMapItem { index: AetherDendroDamageEnum::Normal1 as usize, text: hit_n_dmg!(1) },
            CharacterSkillMapItem { index: AetherDendroDamageEnum::Normal2 as usize, text: hit_n_dmg!(2) },
            CharacterSkillMapItem { index: AetherDendroDamageEnum::Normal3 as usize, text: hit_n_dmg!(3) },
            CharacterSkillMapItem { index: AetherDendroDamageEnum::Normal4 as usize, text: hit_n_dmg!(4) },
            CharacterSkillMapItem { index: AetherDendroDamageEnum::Normal5 as usize, text: hit_n_dmg!(5) },
            CharacterSkillMapItem { index: AetherDendroDamageEnum::Charged1 as usize, text: locale!(zh_cn: "重击伤害1", en: "Charged Attack DMG 1") },
            CharacterSkillMapItem { index: AetherDendroDamageEnum::Charged2 as usize, text: locale!(zh_cn: "重击伤害2", en: "Charged Attack DMG 2") },
            CharacterSkillMapItem { index: AetherDendroDamageEnum::Plunging1 as usize, text: plunging_dmg!(1) },
            CharacterSkillMapItem { index: AetherDendroDamageEnum::Plunging2 as usize, text: plunging_dmg!(2) },
            CharacterSkillMapItem { index: AetherDendroDamageEnum::Plunging3 as usize, text: plunging_dmg!(3) },
        ]),
        skill2: Some(&[
            CharacterSkillMapItem { index: AetherDendroDamageEnum::Skill as usize, text: locale!(zh_cn: "技能伤害", en: "Skill DMG") },
        ]),
        skill3: Some(&[
            CharacterSkillMapItem { index: AetherDendroDamageEnum::Lamp as usize, text: locale!(zh_cn: "草灯莲攻击伤害", en: "Lea Lotus Lamp Attack DMG") },
            CharacterSkillMapItem { index: AetherDendroDamageEnum::Explosion as usize, text: locale!(zh_cn: "激烈爆发伤害", en: "Explosion DMG") },
        ]),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG_DATA: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "p1_stacks",
            title: locale!(
                zh_cn: "莲光遍照层数",
                en: "Lotuslight Stacks"
            ),
            config: ItemConfigType::Int { min: 0, max: 10, default: 0 }
        },
        ItemConfig {
            name: "burst_transform",
            title: locale!(
                zh_cn: "莲光幻变转化",
                en: "Lea Lotus Lamp Transformation"
            ),
            config: ItemConfigType::Option {
                options: "无,水,雷,火",
                default: 0
            }
        }
    ]);

    #[cfg(not(target_family = "wasm"))]
    const CONFIG_SKILL: Option<&'static [ItemConfig]> = None;

    fn damage_internal<D: DamageBuilder>(context: &DamageContext<'_, D::AttributeType>, s: usize, _config: &CharacterSkillConfig, fumo: Option<Element>) -> D::Result {
        let s: AetherDendroDamageEnum = num::FromPrimitive::from_usize(s).unwrap();
        let (s1, s2, s3) = context.character_common_data.get_3_skill();

        use AetherDendroDamageEnum::*;
        let ratio = match s {
            Normal1 => AETHER_DENDRO_SKILL.normal_dmg1[s1],
            Normal2 => AETHER_DENDRO_SKILL.normal_dmg2[s1],
            Normal3 => AETHER_DENDRO_SKILL.normal_dmg3[s1],
            Normal4 => AETHER_DENDRO_SKILL.normal_dmg4[s1],
            Normal5 => AETHER_DENDRO_SKILL.normal_dmg5[s1],
            Charged1 => AETHER_DENDRO_SKILL.charged_dmg1[s1],
            Charged2 => AETHER_DENDRO_SKILL.charged_dmg2[s1],
            Plunging1 => AETHER_DENDRO_SKILL.plunging_dmg1[s1],
            Plunging2 => AETHER_DENDRO_SKILL.plunging_dmg2[s1],
            Plunging3 => AETHER_DENDRO_SKILL.plunging_dmg3[s1],
            Skill => AETHER_DENDRO_SKILL.skill_dmg[s2],
            Lamp => AETHER_DENDRO_SKILL.lamp_dmg[s3],
            Explosion => AETHER_DENDRO_SKILL.explosion_dmg[s3],
        };

        let mut builder = D::new();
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

    fn new_effect<A: Attribute>(common_data: &CharacterCommonData, config: &CharacterConfig) -> Option<Box<dyn ChangeAttribute<A>>> {
        Some(Box::new(AetherDendroEffect::new(common_data, config)))
    }

    fn get_target_function_by_role(role_index: usize, _team: &TeamQuantization, _c: &CharacterCommonData, _w: &WeaponCommonData) -> Box<dyn TargetFunction> {
        Box::new(crate::target_functions::target_functions::dendro::AetherDendroDefaultTargetFunction { spread_rate: 0.0 })
    }
}
