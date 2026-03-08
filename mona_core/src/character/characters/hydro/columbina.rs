use crate::attribute::{Attribute, AttributeName, AttributeCommon};
use crate::character::{CharacterConfig, CharacterName, CharacterStaticData, character};
use crate::character::character_common_data::CharacterCommonData;
use crate::character::character_sub_stat::CharacterSubStatFamily;
use crate::character::macros::{damage_enum, skill_map};
use crate::character::skill_config::CharacterSkillConfig;
use crate::character::traits::{CharacterSkillMap, CharacterSkillMapItem, CharacterTrait};
use crate::common::{ChangeAttribute, Element, SkillType, StatName, WeaponType};
use crate::common::i18n::{locale, I18nLocale};
use crate::common::item_config_type::{ItemConfig, ItemConfigType};
use crate::damage::damage_builder::DamageBuilder;
use crate::damage::DamageContext;
use crate::target_functions::TargetFunction;
use crate::team::TeamQuantization;
use crate::weapon::weapon_common_data::WeaponCommonData;

pub struct ColumbinaSkillType {
    pub normal_dmg1: [f64; 15],
    pub normal_dmg2: [f64; 15],
    pub normal_dmg3: [f64; 15],
    pub charged_dmg: [f64; 15],
    pub moondew_cleanse_dmg: [f64; 15],
    pub plunging_dmg: [f64; 15],
    pub plunging_low: [f64; 15],
    pub plunging_high: [f64; 15],
    pub e_dmg: [f64; 15],
    pub e_continuous_dmg: [f64; 15],
    pub e_interference_charged: [f64; 15],
    pub e_interference_bloom: [f64; 15],
    pub e_interference_crystallize: [f64; 15],
    pub q_dmg: [f64; 15],
    pub q_reaction_bonus: [f64; 15],
}

pub const COLUMBINA_SKILL: ColumbinaSkillType = ColumbinaSkillType {
    normal_dmg1: [0.4679, 0.503, 0.5381, 0.5849, 0.62, 0.6551, 0.7019, 0.7487, 0.7955, 0.8423, 0.889, 0.9358, 0.9943, 1.0528, 1.1113],
    normal_dmg2: [0.3663, 0.3937, 0.4212, 0.4578, 0.4853, 0.5128, 0.5494, 0.586, 0.6226, 0.6593, 0.6959, 0.7325, 0.7783, 0.8241, 0.8699],
    normal_dmg3: [0.5848, 0.6287, 0.6726, 0.7311, 0.7749, 0.8188, 0.8773, 0.9357, 0.9942, 1.0527, 1.1112, 1.1697, 1.2428, 1.3159, 1.389],
    charged_dmg: [1.1608, 1.2479, 1.3349, 1.451, 1.5381, 1.6251, 1.7412, 1.8573, 1.9734, 2.0894, 2.2055, 2.3216, 2.4667, 2.6118, 2.7569],
    moondew_cleanse_dmg: [0.0151, 0.0162, 0.0174, 0.0189, 0.02, 0.0212, 0.0227, 0.0242, 0.0257, 0.0272, 0.0287, 0.0302, 0.0321, 0.034, 0.0359],
    plunging_dmg: [0.5683, 0.6145, 0.6608, 0.7269, 0.7731, 0.826, 0.8987, 0.9714, 1.0441, 1.1234, 1.2027, 1.282, 1.3612, 1.4405, 1.5198],
    plunging_low: [1.1363, 1.2288, 1.3213, 1.4535, 1.5459, 1.6517, 1.797, 1.9423, 2.0877, 2.2462, 2.4048, 2.5634, 2.7219, 2.8805, 3.039],
    plunging_high: [1.4193, 1.5349, 1.6504, 1.8154, 1.931, 2.063, 2.2445, 2.4261, 2.6076, 2.8057, 3.0037, 3.2018, 3.3998, 3.5979, 3.7959],
    e_dmg: [0.1672, 0.1797, 0.1923, 0.209, 0.2215, 0.2341, 0.2508, 0.2675, 0.2842, 0.301, 0.3177, 0.3344, 0.3553, 0.3762, 0.3971],
    e_continuous_dmg: [0.0936, 0.1006, 0.1076, 0.117, 0.124, 0.131, 0.1404, 0.1498, 0.1591, 0.1685, 0.1778, 0.1872, 0.1989, 0.2106, 0.2223],
    e_interference_charged: [0.047, 0.0506, 0.0541, 0.0588, 0.0623, 0.0659, 0.0706, 0.0753, 0.08, 0.0847, 0.0894, 0.0941, 0.1, 0.1058, 0.1117],
    e_interference_bloom: [0.0141, 0.0151, 0.0162, 0.0176, 0.0187, 0.0197, 0.0211, 0.0225, 0.0239, 0.0253, 0.0268, 0.0282, 0.0299, 0.0317, 0.0334],
    e_interference_crystallize: [0.0882, 0.0949, 0.1015, 0.1103, 0.1169, 0.1235, 0.1324, 0.1412, 0.15, 0.1588, 0.1677, 0.1765, 0.1875, 0.1985, 0.2096],
    q_dmg: [0.3224, 0.3466, 0.3708, 0.403, 0.4272, 0.4514, 0.4836, 0.5158, 0.5481, 0.5803, 0.6126, 0.6448, 0.6851, 0.7254, 0.7657],
    q_reaction_bonus: [0.13, 0.16, 0.19, 0.22, 0.25, 0.28, 0.31, 0.34, 0.37, 0.4, 0.43, 0.46, 0.49, 0.52, 0.55],
};

damage_enum!(ColumbinaDamageEnum
    Normal1
    Normal2
    Normal3
    Charged
    MoondewCleanse
    Plunging
    PlungingLow
    PlungingHigh
    EDmg
    EContinuous
    EInterferenceCharged
    EInterferenceBloom
    EInterferenceCrystallize
    QDmg
);

impl ColumbinaDamageEnum {
    pub fn get_skill_type(&self) -> SkillType {
        match self {
            ColumbinaDamageEnum::Normal1 | ColumbinaDamageEnum::Normal2 | ColumbinaDamageEnum::Normal3 => SkillType::NormalAttack,
            ColumbinaDamageEnum::Charged | ColumbinaDamageEnum::MoondewCleanse => SkillType::ChargedAttack,
            ColumbinaDamageEnum::Plunging => SkillType::PlungingAttackInAction,
            ColumbinaDamageEnum::PlungingLow | ColumbinaDamageEnum::PlungingHigh => SkillType::PlungingAttackOnGround,
            ColumbinaDamageEnum::EDmg | ColumbinaDamageEnum::EContinuous | ColumbinaDamageEnum::EInterferenceCharged | ColumbinaDamageEnum::EInterferenceBloom | ColumbinaDamageEnum::EInterferenceCrystallize => SkillType::ElementalSkill,
            ColumbinaDamageEnum::QDmg => SkillType::ElementalBurst,
        }
    }

    pub fn get_element(&self) -> Element {
        match self {
            ColumbinaDamageEnum::MoondewCleanse => Element::Dendro,
            ColumbinaDamageEnum::EInterferenceCharged => Element::Electro,
            ColumbinaDamageEnum::EInterferenceBloom => Element::Dendro,
            ColumbinaDamageEnum::EInterferenceCrystallize => Element::Geo,
            _ => Element::Hydro
        }
    }
}

pub struct Columbina;

impl CharacterTrait for Columbina {
    const STATIC_DATA: CharacterStaticData = CharacterStaticData {
        name: CharacterName::Columbina,
        internal_name: "Columbina",
        name_locale: locale!(zh_cn: "哥伦比娅", en: "Columbina"),
        element: Element::Hydro,
        hp: [1144.0, 2967.0, 3948.0, 5908.0, 6605.0, 7599.0, 8528.0, 9533.0, 10230.0, 11243.0, 11940.0, 12965.0, 13662.0, 14695.0, 15740.0],
        atk: [7.0, 19.0, 26.0, 38.0, 43.0, 49.0, 56.0, 62.0, 67.0, 73.0, 78.0, 84.0, 89.0, 96.0, 117.0],
        def: [40.0, 104.0, 138.0, 207.0, 231.0, 266.0, 299.0, 334.0, 358.0, 394.0, 418.0, 454.0, 479.0, 515.0, 552.0],
        sub_stat: CharacterSubStatFamily::CriticalRate192,
        weapon_type: WeaponType::Catalyst,
        star: 5,
        skill_name1: locale!(zh_cn: "月露泼降", en: "Moondew Cascade"),
        skill_name2: locale!(zh_cn: "万古潮汐", en: "Eternal Tides"),
        skill_name3: locale!(zh_cn: "她的乡愁", en: "Moonlit Melancholy"),
    };

    type SkillType = ColumbinaSkillType;
    const SKILL: Self::SkillType = COLUMBINA_SKILL;
    type DamageEnumType = ColumbinaDamageEnum;
    type RoleEnum = ();

    #[cfg(not(target_family = "wasm"))]
    const SKILL_MAP: CharacterSkillMap = CharacterSkillMap {
        skill1: skill_map!(ColumbinaDamageEnum
            Normal1 locale!(zh_cn: "一段伤害", en: "1-Hit DMG")
            Normal2 locale!(zh_cn: "二段伤害", en: "2-Hit DMG")
            Normal3 locale!(zh_cn: "三段伤害", en: "3-Hit DMG")
            Charged locale!(zh_cn: "重击伤害", en: "Charged Attack DMG")
            MoondewCleanse locale!(zh_cn: "月露涤荡伤害 (1/3)", en: "Moondew Cleanse DMG (1/3)")
            Plunging locale!(zh_cn: "下坠期间伤害", en: "Plunging DMG")
            PlungingLow locale!(zh_cn: "低空坠地冲击伤害", en: "Low Plunge DMG")
            PlungingHigh locale!(zh_cn: "高空坠地冲击伤害", en: "High Plunge DMG")
        ),
        skill2: skill_map!(ColumbinaDamageEnum
            EDmg locale!(zh_cn: "技能伤害", en: "Skill DMG")
            EContinuous locale!(zh_cn: "引力涟漪·持续伤害", en: "Gravity Ripple: Continuous DMG")
            EInterferenceCharged locale!(zh_cn: "引力干涉·月感电伤害", en: "Gravity Interference: Lunar-Charged DMG")
            EInterferenceBloom locale!(zh_cn: "引力干涉·月绽放伤害 (1/5)", en: "Gravity Interference: Lunar-Bloom DMG (1/5)")
            EInterferenceCrystallize locale!(zh_cn: "引力干涉·月结晶伤害", en: "Gravity Interference: Lunar-Crystallize DMG")
        ),
        skill3: skill_map!(ColumbinaDamageEnum
            QDmg locale!(zh_cn: "技能伤害", en: "Skill DMG")
        ),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG_DATA: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "p1_max_hp_stack",
            title: locale!(zh_cn: "月兆祝赐·借汝月光", en: "P1: Reaction Base Bonus from HP"),
            config: ItemConfigType::Bool { default: true }
        },
        ItemConfig {
            name: "p3_active",
            title: locale!(zh_cn: "处于月之领域中", en: "Inside Lunar Domain"),
            config: ItemConfigType::Bool { default: true }
        },
        ItemConfig {
            name: "p2_stacks",
            title: locale!(zh_cn: "月亮诱发的疯狂", en: "P2: Moon-Induced Madness Stacks"),
            config: ItemConfigType::Int { default: 0, min: 0, max: 3 }
        },
        ItemConfig {
            name: "lunar_domain_active",
            title: locale!(zh_cn: "元素爆发：月之领域反应增伤", en: "Q: Lunar Domain Reaction Bonus"),
            config: ItemConfigType::Bool { default: true }
        },
        ItemConfig {
            name: "gravity_type",
            title: locale!(zh_cn: "引力干涉类型", en: "Gravity Interference Type"),
            config: ItemConfigType::Option {
                options: "无,月感电,月绽放,月结晶",
                default: 0
            }
        },
        ItemConfig {
            name: "has_verdant_dew",
            title: locale!(zh_cn: "拥有草露", en: "Has Verdant Dew"),
            config: ItemConfigType::Bool { default: false }
        },
        ItemConfig {
            name: "c2_active",
            title: locale!(zh_cn: "二命：生命值提升及反应对应属性提升", en: "C2: HP Bonus & Reaction Stat Bonus"),
            config: ItemConfigType::Bool { default: false }
        },
        ItemConfig {
            name: "c4_active",
            title: locale!(zh_cn: "四命：引力干涉伤害提升", en: "C4: Gravity Interference DMG Bonus"),
            config: ItemConfigType::Bool { default: false }
        },
        ItemConfig {
            name: "c6_active",
            title: locale!(zh_cn: "六命：暴击伤害提升", en: "C6: CRIT DMG Bonus"),
            config: ItemConfigType::Bool { default: false }
        }
    ]);

    fn damage_internal<D: DamageBuilder>(context: &DamageContext<'_, D::AttributeType>, s: usize, config: &CharacterSkillConfig, fumo: Option<Element>) -> D::Result {
        let s: ColumbinaDamageEnum = num::FromPrimitive::from_usize(s).unwrap();
        let (s1, s2, s3) = context.character_common_data.get_3_skill();

        let level = context.character_common_data.level;
        let hp = context.attribute.get_hp();

        let mut builder = D::new();

        match s {
            ColumbinaDamageEnum::Normal1 => builder.add_atk_ratio("技能倍率", COLUMBINA_SKILL.normal_dmg1[s1]),
            ColumbinaDamageEnum::Normal2 => builder.add_atk_ratio("技能倍率", COLUMBINA_SKILL.normal_dmg2[s1]),
            ColumbinaDamageEnum::Normal3 => builder.add_atk_ratio("技能倍率", COLUMBINA_SKILL.normal_dmg3[s1]),
            ColumbinaDamageEnum::Charged => builder.add_atk_ratio("技能倍率", COLUMBINA_SKILL.charged_dmg[s1]),
            ColumbinaDamageEnum::MoondewCleanse => {
                let r = COLUMBINA_SKILL.moondew_cleanse_dmg[s1];
                builder.add_hp_ratio("技能倍率", r);
                // 视为月绽放反应伤害，且是直伤
                builder.add_direct_moonbloom_ratio("技能倍率", r);
            },
            ColumbinaDamageEnum::Plunging => builder.add_atk_ratio("技能倍率", COLUMBINA_SKILL.plunging_dmg[s1]),
            ColumbinaDamageEnum::PlungingLow => builder.add_atk_ratio("技能倍率", COLUMBINA_SKILL.plunging_low[s1]),
            ColumbinaDamageEnum::PlungingHigh => builder.add_atk_ratio("技能倍率", COLUMBINA_SKILL.plunging_high[s1]),
            ColumbinaDamageEnum::EDmg => builder.add_hp_ratio("技能倍率", COLUMBINA_SKILL.e_dmg[s2]),
            ColumbinaDamageEnum::EContinuous => builder.add_hp_ratio("技能倍率", COLUMBINA_SKILL.e_continuous_dmg[s2]),
            ColumbinaDamageEnum::EInterferenceCharged => {
                let r = COLUMBINA_SKILL.e_interference_charged[s2];
                builder.add_hp_ratio("技能倍率", r);
                builder.add_direct_moonelectro_ratio("技能倍率", r);
            },
            ColumbinaDamageEnum::EInterferenceBloom => {
                let r = COLUMBINA_SKILL.e_interference_bloom[s2];
                builder.add_hp_ratio("技能倍率", r);
                builder.add_direct_moonbloom_ratio("技能倍率", r);
            },
            ColumbinaDamageEnum::EInterferenceCrystallize => {
                let r = COLUMBINA_SKILL.e_interference_crystallize[s2];
                builder.add_hp_ratio("技能倍率", r);
                builder.add_direct_mooncrystallize_ratio("技能倍率", r);
            },
            ColumbinaDamageEnum::QDmg => builder.add_hp_ratio("技能倍率", COLUMBINA_SKILL.q_dmg[s3]),
        }

        builder.damage(
            &context.attribute,
            &context.enemy,
            s.get_element(),
            s.get_skill_type(),
            level,
            fumo
        )
    }

    fn new_effect<A: Attribute>(common_data: &CharacterCommonData, config: &CharacterConfig) -> Option<Box<dyn ChangeAttribute<A>>> {
        match config {
            CharacterConfig::Columbina {
                p1_max_hp_stack,
                p3_active,
                p2_stacks,
                c1_active,
                c2_active,
                c4_active,
                c6_active,
                lunar_domain_active,
                gravity_type,
                has_verdant_dew
            } => {
                Some(Box::new(ColumbinaEffect {
                    p1_max_hp_stack: *p1_max_hp_stack,
                    p2_stacks: *p2_stacks,
                    p3_active: *p3_active,
                    c2_active: *c2_active,
                    c4_active: *c4_active,
                    c6_active: *c6_active,
                    lunar_domain_active: *lunar_domain_active,
                    gravity_type: *gravity_type,
                    skill3_level: common_data.skill3,
                    constellation: common_data.constellation as usize,
                }))
            }
            _ => None
        }
    }

    fn get_target_function_by_role(role_index: usize, team: &TeamQuantization, c: &CharacterCommonData, w: &WeaponCommonData) -> Box<dyn TargetFunction> {
        let t = crate::target_functions::target_functions::hydro::ColumbinaDefaultTargetFunction {
            recharge_demand: 1.2,
            moonelectro_ratio: 1.0,
            moonbloom_ratio: 0.0,
            mooncrystallize_ratio: 0.0,
        };
        Box::new(t)
    }
}

pub struct ColumbinaEffect {
    pub p1_max_hp_stack: bool,
    pub p2_stacks: usize,
    pub p3_active: bool,
    pub c2_active: bool,
    pub c4_active: bool,
    pub c6_active: bool,
    pub lunar_domain_active: bool,
    pub gravity_type: usize,
    pub skill3_level: usize,
    pub constellation: usize,
}

impl<A: Attribute> ChangeAttribute<A> for ColumbinaEffect {
    fn change_attribute(&self, attribute: &mut A) {
        // P2: Critical Rate
        if self.p2_stacks > 0 {
            attribute.set_value_by(AttributeName::CriticalBase, "哥伦比娅天赋：月亮诱发的疯狂", self.p2_stacks as f64 * 0.05);
        }

        // P1: Every 1000 HP -> 0.2% Lunar reaction base DMG (max 7%)
        if self.p1_max_hp_stack {
            attribute.add_edge1(
                AttributeName::HP,
                AttributeName::EnhanceMoonelectroBase,
                Box::new(|hp, _| (hp / 1000.0 * 0.002).min(0.07)),
                Box::new(|_, _, _| (0.0, 0.0)),
                "哥伦比娅天赋：月兆祝赐·借汝月光·月感电"
            );
            attribute.add_edge1(
                AttributeName::HP,
                AttributeName::EnhanceMoonbloomBase,
                Box::new(|hp, _| (hp / 1000.0 * 0.002).min(0.07)),
                Box::new(|_, _, _| (0.0, 0.0)),
                "哥伦比娅天赋：月兆祝赐·借汝月光·月绽放"
            );
            attribute.add_edge1(
                AttributeName::HP,
                AttributeName::EnhanceMoonCrystallizeBase,
                Box::new(|hp, _| (hp / 1000.0 * 0.002).min(0.07)),
                Box::new(|_, _, _| (0.0, 0.0)),
                "哥伦比娅天赋：月兆祝赐·借汝月光·月结晶"
            );
        }

        // Q: Lunar Domain Reaction Bonus
        if self.lunar_domain_active {
            let bonus = COLUMBINA_SKILL.q_reaction_bonus[self.skill3_level];
            attribute.set_value_by(AttributeName::EnhanceMoonReaction, "哥伦比娅爆发：月之领域", bonus);
        }

        // C2
        if self.constellation >= 2 && self.c2_active {
            attribute.add_hp_percentage("哥伦比娅二命：皎辉", 0.4);
            
            // Reaction specific bonuses
            match self.gravity_type {
                1 => { // Lunar-Charged
                    attribute.add_edge1(
                        AttributeName::HP,
                        AttributeName::ATKFixed,
                        Box::new(|hp, _| hp * 0.01),
                        Box::new(|_, _, _| (0.0, 0.0)),
                        "哥伦比娅二命：月感电对应提升"
                    );
                },
                2 => { // Lunar-Bloom
                    attribute.add_edge1(
                        AttributeName::HP,
                        AttributeName::ElementalMastery,
                        Box::new(|hp, _| hp * 0.0035),
                        Box::new(|_, _, _| (0.0, 0.0)),
                        "哥伦比娅二命：月绽放对应提升"
                    );
                },
                3 => { // Lunar-Crystallize
                    attribute.add_edge1(
                        AttributeName::HP,
                        AttributeName::DEFFixed,
                        Box::new(|hp, _| hp * 0.01),
                        Box::new(|_, _, _| (0.0, 0.0)),
                        "哥伦比娅二命：月结晶对应提升"
                    );
                },
                _ => {}
            }
        }

        // C4: 引力干涉伤害提升（固定数值加成）
        if self.constellation >= 4 && self.c4_active {
            match self.gravity_type {
                1 => { // Moonelectro
                    attribute.add_edge1(
                        AttributeName::HP,
                        AttributeName::MoonelectroExtraFixedDmg,
                        Box::new(|hp, _| hp * 0.125),
                        Box::new(|_, _, _| (0.0, 0.0)),
                        "哥伦比娅四命：引力干涉·月感电"
                    );
                },
                2 => { // Moonbloom
                    attribute.add_edge1(
                        AttributeName::HP,
                        AttributeName::MoonbloomExtraFixedDmg,
                        Box::new(|hp, _| hp * 0.025),
                        Box::new(|_, _, _| (0.0, 0.0)),
                        "哥伦比娅四命：引力干涉·月绽放"
                    );
                },
                3 => { // MoonCrystallize
                    attribute.add_edge1(
                        AttributeName::HP,
                        AttributeName::MoonCrystallizeExtraFixedDmg,
                        Box::new(|hp, _| hp * 0.125),
                        Box::new(|_, _, _| (0.0, 0.0)),
                        "哥伦比娅四命：引力干涉·月结晶"
                    );
                },
                _ => {}
            }
        }

        // C6
        if self.constellation >= 6 && self.c6_active && self.p3_active {
            let name = "哥伦比娅六命：夜昏且暗，且随月光";
            attribute.set_value_by(AttributeName::CriticalDamageHydro, name, 0.8);
            attribute.set_value_by(AttributeName::CriticalDamageElectro, name, 0.8);
            attribute.set_value_by(AttributeName::CriticalDamageDendro, name, 0.8);
            attribute.set_value_by(AttributeName::CriticalDamageGeo, name, 0.8);
        }

        // Elevated damage from constellations
        let mut elevated = 0.0;
        if self.constellation >= 1 { elevated += 0.015; }
        if self.constellation >= 2 { elevated += 0.07; }
        if self.constellation >= 3 { elevated += 0.015; }
        if self.constellation >= 4 { elevated += 0.015; }
        if self.constellation >= 5 { elevated += 0.015; }
        if self.constellation >= 6 { elevated += 0.07; }

        if elevated > 0.0 {
            attribute.set_value_by(AttributeName::ElevateMoonReaction, "哥伦比娅：多重之月擢升", elevated);
        }
    }
}


