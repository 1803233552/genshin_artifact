use crate::attribute::{Attribute, AttributeCommon, AttributeName};
use crate::character::character_common_data::CharacterCommonData;
use crate::character::character_sub_stat::CharacterSubStatFamily;
use crate::character::skill_config::CharacterSkillConfig;
use crate::character::traits::{CharacterSkillMap, CharacterSkillMapItem, CharacterTrait};
use crate::character::{CharacterConfig, CharacterName, CharacterStaticData};
use crate::common::i18n::{hit_n_dmg, locale, plunging_dmg};
use crate::common::item_config_type::{ItemConfig, ItemConfigType};
use crate::common::{ChangeAttribute, Element, SkillType, WeaponType};
use crate::damage::damage_builder::DamageBuilder;
use crate::damage::DamageContext;
use crate::target_functions::TargetFunction;
use crate::team::TeamQuantization;
use crate::weapon::weapon_common_data::WeaponCommonData;
use num_derive::FromPrimitive;
use strum_macros::{EnumCount as EnumCountMacro, EnumString};

pub struct AetherCryoSkillType {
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
    pub crystal_dmg: [f64; 15],
    pub burst_dmg: [f64; 15],
    pub burst_bonus: [f64; 15],
    pub stellar_burst_dmg: [f64; 15],
    pub stellar_burst_bonus: [f64; 15],
}

pub const AETHER_CRYO_SKILL: AetherCryoSkillType = AetherCryoSkillType {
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
    skill_dmg: [0.9168, 0.9856, 1.0543, 1.146, 1.2148, 1.2835, 1.3752, 1.4669, 1.5586, 1.6502, 1.7419, 1.8336, 1.9482, 2.0628, 2.1774],
    crystal_dmg: [0.2139, 0.23, 0.246, 0.2674, 0.2834, 0.2995, 0.3209, 0.3423, 0.3637, 0.3851, 0.4064, 0.4278, 0.4546, 0.4813, 0.5081],
    burst_dmg: [0.5513, 0.5927, 0.634, 0.6891, 0.7305, 0.7718, 0.827, 0.8821, 0.9372, 0.9924, 1.0475, 1.1026, 1.1715, 1.2404, 1.3094],
    burst_bonus: [0.0276, 0.0296, 0.0317, 0.0345, 0.0365, 0.0386, 0.0413, 0.0441, 0.0469, 0.0496, 0.0524, 0.0551, 0.0586, 0.062, 0.0655],
    stellar_burst_dmg: [0.3675, 0.3951, 0.4227, 0.4594, 0.487, 0.5146, 0.5513, 0.5881, 0.6248, 0.6616, 0.6983, 0.7351, 0.781, 0.827, 0.8729],
    stellar_burst_bonus: [0.0184, 0.0198, 0.0211, 0.023, 0.0244, 0.0257, 0.0276, 0.0294, 0.0312, 0.0331, 0.0349, 0.0368, 0.0391, 0.0413, 0.0436],
};

const RADIANCE_NONE: usize = 0;
const RADIANCE_STELLAR_CONDUCT: usize = 1;
const RADIANCE_STELLAR_SWIRL: usize = 2;

#[derive(Copy, Clone, Eq, PartialEq, EnumString, EnumCountMacro, FromPrimitive)]
pub enum AetherCryoDamageEnum {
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
    Crystal,
    Burst,
    StellarBurst,
    StellarSwirlBurst,
    ChargedIceCondensation1,
    ChargedIceCondensation2,
}

impl Into<usize> for AetherCryoDamageEnum {
    fn into(self) -> usize {
        self as usize
    }
}

impl AetherCryoDamageEnum {
    pub fn get_element(&self) -> Element {
        use AetherCryoDamageEnum::*;
        match *self {
            Normal1 | Normal2 | Normal3 | Normal4 | Normal5 | Charged1 | Charged2 | Plunging1 | Plunging2 | Plunging3 => Element::Physical,
            _ => Element::Cryo,
        }
    }
    pub fn get_skill_type(&self) -> SkillType {
        use AetherCryoDamageEnum::*;
        match *self {
            Normal1 | Normal2 | Normal3 | Normal4 | Normal5 => SkillType::NormalAttack,
            Charged1 | Charged2 => SkillType::ChargedAttack,
            Plunging1 => SkillType::PlungingAttackInAction,
            Plunging2 | Plunging3 => SkillType::PlungingAttackOnGround,
            ChargedIceCondensation1 | ChargedIceCondensation2 => SkillType::ChargedAttack,
            Skill | Crystal => SkillType::ElementalSkill,
            Burst | StellarBurst | StellarSwirlBurst => SkillType::ElementalBurst,
        }
    }
}

pub struct AetherCryoEffect {
    pub cold_glow_stacks: usize,
    pub radiance_mode: usize,
    pub c2_em_state: usize,
    pub constellation: usize,
    pub has_talent1: bool,
    pub has_talent2: bool,
}

impl AetherCryoEffect {
    pub fn new(common_data: &CharacterCommonData, config: &CharacterConfig) -> AetherCryoEffect {
        match config {
            CharacterConfig::AetherCryo { cold_glow_stacks, radiance_mode, c2_em_state } => AetherCryoEffect {
                cold_glow_stacks: (*cold_glow_stacks).min(8),
                radiance_mode: (*radiance_mode).min(2),
                c2_em_state: (*c2_em_state).min(2),
                constellation: common_data.constellation.max(0) as usize,
                has_talent1: common_data.has_talent1,
                has_talent2: common_data.has_talent2,
            },
            _ => AetherCryoEffect {
                cold_glow_stacks: 0,
                radiance_mode: 0,
                c2_em_state: 0,
                constellation: common_data.constellation.max(0) as usize,
                has_talent1: common_data.has_talent1,
                has_talent2: common_data.has_talent2,
            },
        }
    }
}

impl<A: Attribute> ChangeAttribute<A> for AetherCryoEffect {
    fn change_attribute(&self, attribute: &mut A) {
        attribute.set_value_by(
            AttributeName::AetherCryoRadianceMode,
            "冰旅行者辉映状态",
            self.radiance_mode as f64,
        );
        if self.radiance_mode > 0 {
            let target = if self.radiance_mode == 1 {
                AttributeName::EnhanceStellarConductBase
            } else {
                AttributeName::EnhanceStellarSwirlBase
            };
            attribute.add_edge1(
                AttributeName::ATK,
                target,
                Box::new(|atk, _| (atk / 100.0 * 0.0035).min(0.07)),
                Box::new(|grad, atk, _x2| {
                    if atk >= 2000.0 {
                        (0.0, 0.0)
                    } else {
                        (grad * 0.0035 / 100.0, 0.0)
                    }
                }),
                "星耀祝礼·幻变冰镜",
            );
        }
        if self.constellation >= 2 && self.c2_em_state > 0 {
            attribute.set_value_by(
                AttributeName::ElementalMastery,
                "冰旅行者二命·嗡鸣的陨冰",
                if self.c2_em_state == 2 { 120.0 } else { 60.0 },
            );
        }
        attribute.set_value_to(
            AttributeName::AetherCryoColdGlowStacks,
            "冰旅行者寒辉层数",
            self.cold_glow_stacks as f64,
        );
        if self.has_talent2 {
            attribute.set_value_by(AttributeName::ElementalMastery, "通明的冽冰", 0.0);
            attribute.add_edge1(
                AttributeName::ATK,
                AttributeName::ElementalMastery,
                Box::new(|atk, _| (atk * 0.08).min(160.0)),
                Box::new(|grad, atk, _x2| {
                    if atk >= 2000.0 {
                        (0.0, 0.0)
                    } else {
                        (grad * 0.08, 0.0)
                    }
                }),
                "通明的冽冰",
            );
        }
    }
}

pub struct AetherCryo;

impl CharacterTrait for AetherCryo {
    const STATIC_DATA: CharacterStaticData = CharacterStaticData {
        name: CharacterName::AetherCryo,
        internal_name: "PlayerBoy",
        element: Element::Cryo,
        hp: [912.0, 2342.0, 3024.0, 4529.0, 5031.0, 5766.0, 6411.0, 7164.0, 7648.0, 8401.0, 8885.0, 9638.0, 10122.0, 10875.0, 11627.0],
        atk: [18.0, 46.0, 59.0, 88.0, 98.0, 113.0, 125.0, 140.0, 149.0, 164.0, 174.0, 188.0, 198.0, 212.0, 267.0],
        def: [57.0, 147.0, 190.0, 284.0, 315.0, 362.0, 402.0, 450.0, 480.0, 527.0, 558.0, 605.0, 635.0, 683.0, 730.0],
        sub_stat: CharacterSubStatFamily::ATK240,
        weapon_type: WeaponType::Sword,
        star: 5,
        skill_name1: locale!(zh_cn: "普通攻击·异邦寒芒", en: "Normal Attack: Foreign Frostblade"),
        skill_name2: locale!(zh_cn: "冰雾剑", en: "Frostmist Blade"),
        skill_name3: locale!(zh_cn: "聚冰成锋", en: "Glacial Spear"),
        name_locale: locale!(zh_cn: "空-冰", en: "Aether(Cryo)"),
    };
    type DamageEnumType = AetherCryoDamageEnum;
    type RoleEnum = crate::character::characters::traveller::aether_anemo::AetherAnemoRoleEnum;
    type SkillType = AetherCryoSkillType;
    const SKILL: Self::SkillType = AETHER_CRYO_SKILL;

    #[cfg(not(target_family = "wasm"))]
    const SKILL_MAP: CharacterSkillMap = CharacterSkillMap {
        skill1: Some(&[
            CharacterSkillMapItem { index: AetherCryoDamageEnum::Normal1 as usize, text: hit_n_dmg!(1) },
            CharacterSkillMapItem { index: AetherCryoDamageEnum::Normal2 as usize, text: hit_n_dmg!(2) },
            CharacterSkillMapItem { index: AetherCryoDamageEnum::Normal3 as usize, text: hit_n_dmg!(3) },
            CharacterSkillMapItem { index: AetherCryoDamageEnum::Normal4 as usize, text: hit_n_dmg!(4) },
            CharacterSkillMapItem { index: AetherCryoDamageEnum::Normal5 as usize, text: hit_n_dmg!(5) },
            CharacterSkillMapItem { index: AetherCryoDamageEnum::Charged1 as usize, text: locale!(zh_cn: "重击伤害1", en: "Charged Attack DMG 1") },
            CharacterSkillMapItem { index: AetherCryoDamageEnum::Charged2 as usize, text: locale!(zh_cn: "重击伤害2", en: "Charged Attack DMG 2") },
            CharacterSkillMapItem { index: AetherCryoDamageEnum::ChargedIceCondensation1 as usize, text: locale!(zh_cn: "重击·冰凝-1", en: "Charged Attack: Ice Condensation 1") },
            CharacterSkillMapItem { index: AetherCryoDamageEnum::ChargedIceCondensation2 as usize, text: locale!(zh_cn: "重击·冰凝-2", en: "Charged Attack: Ice Condensation 2") },
            CharacterSkillMapItem { index: AetherCryoDamageEnum::Plunging1 as usize, text: plunging_dmg!(1) },
            CharacterSkillMapItem { index: AetherCryoDamageEnum::Plunging2 as usize, text: plunging_dmg!(2) },
            CharacterSkillMapItem { index: AetherCryoDamageEnum::Plunging3 as usize, text: plunging_dmg!(3) },
        ]),
        skill2: Some(&[
            CharacterSkillMapItem { index: AetherCryoDamageEnum::Skill as usize, text: locale!(zh_cn: "技能伤害", en: "Skill DMG") },
            CharacterSkillMapItem { index: AetherCryoDamageEnum::Crystal as usize, text: locale!(zh_cn: "冰晶伤害", en: "Ice Crystal DMG") },
        ]),
        skill3: Some(&[
            CharacterSkillMapItem { index: AetherCryoDamageEnum::Burst as usize, text: locale!(zh_cn: "投矛单段伤害", en: "Spear DMG per Hit") },
            CharacterSkillMapItem { index: AetherCryoDamageEnum::StellarBurst as usize, text: locale!(zh_cn: "辉映·星超导：投矛单段伤害", en: "Stellar Conduct: Spear DMG per Hit") },
            CharacterSkillMapItem { index: AetherCryoDamageEnum::StellarSwirlBurst as usize, text: locale!(zh_cn: "辉映·星扩散：投矛单段伤害", en: "Stellar Swirl: Spear DMG per Hit") },
        ]),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG_DATA: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "cold_glow_stacks",
            title: locale!(zh_cn: "寒辉层数", en: "Cold Glow Stacks"),
            config: ItemConfigType::Int {
                min: 0,
                max: 8,
                default: 8,
            },
        },
        ItemConfig {
            name: "radiance_mode",
            title: locale!(zh_cn: "辉映状态（无/星超导/星扩散）", en: "Radiance State (None/Stellar Conduct/Stellar Swirl)"),
            config: ItemConfigType::Option {
                options: "无,星超导,星扩散",
                default: 1,
            },
        },
        ItemConfig {
            name: "c2_em_state",
            title: locale!(zh_cn: "二命·冰晶命中效果", en: "C2: Ice Crystal Hit"),
            config: ItemConfigType::Option {
                options: "未触发,+60元素精通,+120元素精通",
                default: 2,
            },
        },
    ]);

    #[cfg(not(target_family = "wasm"))]
    const CONFIG_SKILL: Option<&'static [ItemConfig]> = Some(&[ItemConfig {
        name: "e_infusion",
        title: locale!(zh_cn: "普通攻击冰附魔", en: "Cryo Infusion"),
        config: ItemConfigType::Bool { default: true },
    }]);

    fn damage_internal<D: DamageBuilder>(
        context: &DamageContext<'_, D::AttributeType>,
        s: usize,
        config: &CharacterSkillConfig,
        fumo: Option<Element>,
    ) -> D::Result {
        let s: AetherCryoDamageEnum = num::FromPrimitive::from_usize(s).unwrap();
        let (s1, s2, s3) = context.character_common_data.get_3_skill();
        use AetherCryoDamageEnum::*;
        let ratio = match s {
            Normal1 => AETHER_CRYO_SKILL.normal_dmg1[s1],
            Normal2 => AETHER_CRYO_SKILL.normal_dmg2[s1],
            Normal3 => AETHER_CRYO_SKILL.normal_dmg3[s1],
            Normal4 => AETHER_CRYO_SKILL.normal_dmg4[s1],
            Normal5 => AETHER_CRYO_SKILL.normal_dmg5[s1],
            Charged1 => AETHER_CRYO_SKILL.charged_dmg1[s1],
            Charged2 => AETHER_CRYO_SKILL.charged_dmg2[s1],
            Plunging1 => AETHER_CRYO_SKILL.plunging_dmg1[s1],
            Plunging2 => AETHER_CRYO_SKILL.plunging_dmg2[s1],
            Plunging3 => AETHER_CRYO_SKILL.plunging_dmg3[s1],
            Skill => AETHER_CRYO_SKILL.skill_dmg[s2],
            Crystal => AETHER_CRYO_SKILL.crystal_dmg[s2],
            Burst => AETHER_CRYO_SKILL.burst_dmg[s3],
            StellarBurst => AETHER_CRYO_SKILL.stellar_burst_dmg[s3],
            StellarSwirlBurst => AETHER_CRYO_SKILL.burst_dmg[s3],
            ChargedIceCondensation1 => AETHER_CRYO_SKILL.charged_dmg1[s1],
            ChargedIceCondensation2 => AETHER_CRYO_SKILL.charged_dmg2[s1],
        };
        let mut builder = D::new();
        let (e_infusion, configured_radiance_mode) = match *config {
            CharacterSkillConfig::AetherCryo { e_infusion, radiance_mode } => (e_infusion, radiance_mode.min(RADIANCE_STELLAR_SWIRL)),
            _ => (false, RADIANCE_NONE),
        };
        let attribute_radiance_mode = context.attribute.get_value(AttributeName::AetherCryoRadianceMode).round().clamp(0.0, 2.0) as usize;
        let has_sharpened_frost = context.character_common_data.has_talent1;
        let radiance_mode = if configured_radiance_mode == RADIANCE_NONE {
            attribute_radiance_mode
        } else {
            configured_radiance_mode
        };
        let stellar = radiance_mode == RADIANCE_STELLAR_CONDUCT;
        let stellar_swirl = radiance_mode == RADIANCE_STELLAR_SWIRL;
        let cold_glow = context.attribute.get_value(AttributeName::AetherCryoColdGlowStacks).clamp(0.0, 8.0);
        if matches!(s, ChargedIceCondensation1 | ChargedIceCondensation2) {
            if stellar {
                builder.add_direct_stellarconduct_ratio("重击·冰凝", ratio);
                builder.add_extra_direct_stellarconduct_damage(
                    "重击·冰凝伤害提升",
                    context.attribute.get_value(AttributeName::ATK) * 1.4,
                );
            } else if stellar_swirl {
                builder.add_direct_stellarswirl_ratio("重击·冰凝", ratio);
                builder.add_extra_direct_stellarswirl_damage(
                    "重击·冰凝伤害提升",
                    context.attribute.get_value(AttributeName::ATK) * 1.4,
                );
            } else {
                builder.add_atk_ratio("重击·冰凝", ratio);
                builder.add_extra_damage(
                    "重击·冰凝伤害提升",
                    context.attribute.get_value(AttributeName::ATK) * 1.4,
                );
            }
            return builder.damage(
                &context.attribute,
                &context.enemy,
                Element::Cryo,
                SkillType::ChargedAttack,
                context.character_common_data.level,
                fumo,
            );
        }
        if s == StellarBurst {
            builder.add_direct_stellarconduct_ratio("辉映·星超导投矛", ratio);
            builder.add_extra_enhance_direct_stellarconduct(
                "寒辉伤害提升",
                cold_glow * AETHER_CRYO_SKILL.stellar_burst_bonus[s3],
            );
            return builder.damage(
                &context.attribute,
                &context.enemy,
                Element::Cryo,
                s.get_skill_type(),
                context.character_common_data.level,
                fumo,
            );
        }
        if s == StellarSwirlBurst {
            builder.add_direct_stellarswirl_ratio("辉映·星扩散投矛", ratio);
            builder.add_extra_enhance_direct_stellarswirl(
                "寒辉伤害提升",
                cold_glow * AETHER_CRYO_SKILL.burst_bonus[s3],
            );
            return builder.damage(
                &context.attribute,
                &context.enemy,
                Element::Cryo,
                s.get_skill_type(),
                context.character_common_data.level,
                fumo,
            );
        }
        builder.add_atk_ratio("技能倍率", ratio);
        if s == Burst {
            builder.add_extra_bonus(
                "寒辉伤害提升",
                cold_glow * AETHER_CRYO_SKILL.burst_bonus[s3],
            );
        }
        if stellar && has_sharpened_frost && matches!(s, Normal1 | Normal2 | Normal3 | Normal4 | Normal5 | Charged1 | Charged2 | Plunging1 | Plunging2 | Plunging3) {
            builder.add_extra_damage(
                "自锐的凛冰",
                context.attribute.get_value(AttributeName::ATK) * 0.8,
            );
        }
        let element = if e_infusion && matches!(s, Normal1 | Normal2 | Normal3 | Normal4 | Normal5 | Charged1 | Charged2 | Plunging1 | Plunging2 | Plunging3) {
            Element::Cryo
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
        Some(Box::new(AetherCryoEffect::new(common_data, config)))
    }
    fn get_target_function_by_role(_role_index: usize, _team: &TeamQuantization, _c: &CharacterCommonData, _w: &WeaponCommonData) -> Box<dyn TargetFunction> {
        Box::new(crate::target_functions::target_functions::cryo::AetherCryoDefaultTargetFunction)
    }
}
