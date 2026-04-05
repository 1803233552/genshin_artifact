use crate::attribute::{Attribute, AttributeCommon, AttributeName};
use crate::character::{CharacterConfig, CharacterName, CharacterStaticData};
use crate::character::character_common_data::CharacterCommonData;
use crate::character::character_sub_stat::CharacterSubStatFamily;
use crate::character::macros::{damage_enum};
use crate::character::skill_config::CharacterSkillConfig;
use crate::character::traits::{CharacterSkillMap, CharacterSkillMapItem, CharacterTrait};
use crate::common::{ChangeAttribute, Element, SkillType, StatName, WeaponType};
use crate::common::i18n::locale;
use crate::common::item_config_type::{ItemConfig, ItemConfigType};
use crate::damage::damage_builder::DamageBuilder;
use crate::damage::DamageContext;
use crate::target_functions::TargetFunction;
use crate::team::TeamQuantization;
use crate::weapon::weapon_common_data::WeaponCommonData;

pub struct LinneaSkillType {
    pub normal_dmg1: [f64; 15],
    pub normal_dmg2: [f64; 15],
    pub normal_dmg3: [f64; 15],
    pub aimed_dmg: [f64; 15],
    pub aimed_full_dmg: [f64; 15],
    pub plunging_dmg: [f64; 15],
    pub plunging_low: [f64; 15],
    pub plunging_high: [f64; 15],

    pub e_hit: [f64; 15],
    pub e_heavy: [f64; 15],
    pub e_mega: [f64; 15],

    pub q_heal_1: [f64; 15],
    pub q_heal_1_fixed: [f64; 15],
    pub q_heal_2: [f64; 15],
    pub q_heal_2_fixed: [f64; 15],
}

pub const LINNEA_SKILL: LinneaSkillType = LinneaSkillType {
    normal_dmg1: [0.59, 0.638, 0.686, 0.7546, 0.8026, 0.8575, 0.9330, 1.0084, 1.0839, 1.1662, 1.2485, 1.3309, 1.4132, 1.4955, 1.5778],
    normal_dmg2: [0.5115, 0.5532, 0.5948, 0.6543, 0.6959, 0.7435, 0.8089, 0.8743, 0.9398, 1.0111, 1.0825, 1.1539, 1.2253, 1.2966, 1.3680],
    normal_dmg3: [0.8163, 0.8828, 0.9492, 1.0441, 1.1106, 1.1865, 1.2909, 1.3953, 1.4997, 1.6136, 1.7275, 1.8414, 1.9554, 2.0693, 2.1832],
    aimed_dmg: [0.4386, 0.4743, 0.5100, 0.5610, 0.5967, 0.6375, 0.6936, 0.7497, 0.8058, 0.8670, 0.9282, 0.9894, 1.0506, 1.1118, 1.1730],
    aimed_full_dmg: [1.24, 1.333, 1.426, 1.55, 1.643, 1.736, 1.86, 1.984, 2.108, 2.232, 2.356, 2.48, 2.635, 2.79, 2.945],
    plunging_dmg: [0.5683, 0.6145, 0.6608, 0.7269, 0.7731, 0.8260, 0.8987, 0.9714, 1.0441, 1.1234, 1.2027, 1.2820, 1.3612, 1.4405, 1.5198],
    plunging_low: [1.1363, 1.2288, 1.3213, 1.4535, 1.5459, 1.6516, 1.7970, 1.9423, 2.0877, 2.2462, 2.4048, 2.5634, 2.7219, 2.8805, 3.0390],
    plunging_high: [1.4193, 1.5349, 1.6504, 1.8154, 1.9310, 2.0630, 2.2445, 2.4261, 2.6076, 2.8057, 3.0037, 3.2018, 3.3998, 3.5979, 3.7959],

    e_hit: [0.96, 1.032, 1.104, 1.20, 1.272, 1.344, 1.44, 1.536, 1.632, 1.728, 1.824, 1.92, 2.04, 2.16, 2.28],
    e_heavy: [1.0, 1.075, 1.15, 1.25, 1.325, 1.40, 1.50, 1.60, 1.70, 1.80, 1.90, 2.00, 2.125, 2.25, 2.375],
    e_mega: [4.0, 4.3, 4.6, 5.0, 5.3, 5.6, 6.0, 6.4, 6.8, 7.2, 7.6, 8.0, 8.5, 9.0, 9.5],

    q_heal_1: [1.60, 1.72, 1.84, 2.00, 2.12, 2.24, 2.40, 2.56, 2.72, 2.88, 3.04, 3.20, 3.40, 3.60, 3.80],
    q_heal_1_fixed: [770.38, 847.42, 930.89, 1020.78, 1117.09, 1219.82, 1328.98, 1444.55, 1566.54, 1694.95, 1829.79, 1971.04, 2118.72, 2272.82, 2433.33],
    q_heal_2: [0.32, 0.344, 0.368, 0.40, 0.424, 0.448, 0.48, 0.512, 0.544, 0.576, 0.608, 0.64, 0.68, 0.72, 0.76],
    q_heal_2_fixed: [154.08, 169.48, 186.18, 204.16, 223.42, 243.96, 265.8, 288.91, 313.31, 338.99, 365.96, 394.21, 423.74, 454.56, 486.67],
};

damage_enum!(LinneaDamageEnum
    Normal1
    Normal2
    Normal3
    Aimed
    AimedFull
    Plunging
    PlungingLow
    PlungingHigh
    EHit
    EHeavy
    EMega
    QHealInitial
    QHealOverTime
);

impl LinneaDamageEnum {
    pub fn get_skill_type(&self) -> SkillType {
        use LinneaDamageEnum::*;
        match self {
            Normal1 | Normal2 | Normal3 | Aimed => SkillType::NormalAttack,
            AimedFull => SkillType::ChargedAttack,
            Plunging => SkillType::PlungingAttackInAction,
            PlungingLow | PlungingHigh => SkillType::PlungingAttackOnGround,
            EHit | EHeavy | EMega => SkillType::ElementalSkill,
            QHealInitial | QHealOverTime => SkillType::ElementalBurst,
        }
    }

    pub fn get_element(&self) -> Element {
        use LinneaDamageEnum::*;
        match self {
            Normal1 | Normal2 | Normal3 | Aimed | Plunging | PlungingLow | PlungingHigh => Element::Physical,
            _ => Element::Geo,
        }
    }
}

pub const LINNEA_STATIC_DATA: CharacterStaticData = CharacterStaticData {
    name: CharacterName::Linnea,
    internal_name: "Linnea",
    name_locale: locale!(zh_cn: "莉奈娅", en: "Linnea"),
    element: Element::Geo,
    hp: [770.0, 1998.0, 2659.0, 3978.0, 4447.0, 5117.0, 5742.0, 6419.0, 6888.0, 7570.0, 8040.0, 8730.0, 9199.0, 9895.0, 10598.0],
    atk: [11.17, 28.98, 38.56, 57.7, 64.5, 74.21, 83.28, 93.09, 99.9, 109.8, 116.6, 126.61, 133.42, 143.51, 175.79],
    def: [70.6, 183.13, 243.67, 364.61, 407.62, 468.97, 526.32, 588.3, 631.31, 693.86, 736.87, 800.13, 843.14, 906.89, 971.35],
    sub_stat: CharacterSubStatFamily::CriticalRate192,
    weapon_type: WeaponType::Bow,
    star: 5,
    skill_name1: locale!(zh_cn: "捕获方案", en: "Capture Plan"),
    skill_name2: locale!(zh_cn: "对策·露米呀吼吼！", en: "Countermeasure: Lumi, Ho-Ho!"),
    skill_name3: locale!(zh_cn: "备忘·绝境生存指南", en: "Memo: Survival Guide in Extremis"),
};

pub struct Linnea;

impl CharacterTrait for Linnea {
    const STATIC_DATA: CharacterStaticData = LINNEA_STATIC_DATA;
    type SkillType = LinneaSkillType;
    const SKILL: Self::SkillType = LINNEA_SKILL;
    type DamageEnumType = LinneaDamageEnum;
    type RoleEnum = ();

    #[cfg(not(target_family = "wasm"))]
    const SKILL_MAP: CharacterSkillMap = CharacterSkillMap {
        skill1: Some(&[
            CharacterSkillMapItem { index: LinneaDamageEnum::Normal1 as usize, text: locale!(zh_cn: "一段伤害", en: "1-Hit DMG") },
            CharacterSkillMapItem { index: LinneaDamageEnum::Normal2 as usize, text: locale!(zh_cn: "二段伤害", en: "2-Hit DMG") },
            CharacterSkillMapItem { index: LinneaDamageEnum::Normal3 as usize, text: locale!(zh_cn: "三段伤害", en: "3-Hit DMG") },
            CharacterSkillMapItem { index: LinneaDamageEnum::Aimed as usize, text: locale!(zh_cn: "瞄准射击", en: "Aimed Shot") },
            CharacterSkillMapItem { index: LinneaDamageEnum::AimedFull as usize, text: locale!(zh_cn: "满蓄力瞄准射击", en: "Fully Charged Aimed Shot") },
            CharacterSkillMapItem { index: LinneaDamageEnum::Plunging as usize, text: locale!(zh_cn: "下坠期间伤害", en: "Plunge DMG") },
            CharacterSkillMapItem { index: LinneaDamageEnum::PlungingLow as usize, text: locale!(zh_cn: "低空坠地冲击伤害", en: "Low Plunge DMG") },
            CharacterSkillMapItem { index: LinneaDamageEnum::PlungingHigh as usize, text: locale!(zh_cn: "高空坠地冲击伤害", en: "High Plunge DMG") },
        ]),
        skill2: Some(&[
            CharacterSkillMapItem { index: LinneaDamageEnum::EHit as usize, text: locale!(zh_cn: "露米捶捶乱打伤害", en: "Lumi Combo Slam DMG") },
            CharacterSkillMapItem { index: LinneaDamageEnum::EHeavy as usize, text: locale!(zh_cn: "露米加力重锤伤害", en: "Lumi Heavy Hammer DMG") },
            CharacterSkillMapItem { index: LinneaDamageEnum::EMega as usize, text: locale!(zh_cn: "露米百万吨重锤伤害", en: "Lumi Megaton Hammer DMG") },
        ]),
        skill3: Some(&[
            CharacterSkillMapItem { index: LinneaDamageEnum::QHealInitial as usize, text: locale!(zh_cn: "首次治疗量", en: "Initial Healing") },
            CharacterSkillMapItem { index: LinneaDamageEnum::QHealOverTime as usize, text: locale!(zh_cn: "持续治疗量", en: "Continuous Healing") },
        ])
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG_DATA: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "talent1_enabled",
            title: locale!(zh_cn: "启用天赋「月兆祝赐·栖地考察」", en: "Enable Talent: Campsite Survey"),
            config: ItemConfigType::Bool { default: true }
        },
        ItemConfig {
            name: "talent2_mode",
            title: locale!(zh_cn: "野外观察手记：效果", en: "Field Notes: Effect"),
            config: ItemConfigType::Option { options: "露米不在场上,露米在场上,月兆·满辉且在场", default: 2 }
        },
        ItemConfig {
            name: "talent3_enabled",
            title: locale!(zh_cn: "启用天赋「万类博物图鉴」", en: "Enable Talent: Compendium of All Things"),
            config: ItemConfigType::Bool { default: true }
        },
        ItemConfig {
            name: "c1_record_mooncrystallize_rate",
            title: locale!(zh_cn: "「历览编录」：月结晶反应伤害提升应用比例", en: "Record: Mooncrystallize DMG Bonus Ratio"),
            config: ItemConfigType::Float { min: 0.0, max: 1.0, default: 1.0 }
        },
        ItemConfig {
            name: "c1_record_mega_layers",
            title: locale!(zh_cn: "「历览编录」：百万吨重锤消耗层数", en: "Record: Megaton Layers"),
            config: ItemConfigType::Float { min: 0.0, max: 5.0, default: 5.0 }
        },
        ItemConfig {
            name: "c2_geo_hydro_crit_damage_rate",
            title: locale!(zh_cn: "二命「喜或悲的谕告」：水/岩角色暴击伤害提升应用比例", en: "C2: Geo/Hydro Crit DMG Bonus Ratio"),
            config: ItemConfigType::Float { min: 0.0, max: 1.0, default: 1.0 }
        },
        ItemConfig {
            name: "c2_mega_crit_damage_rate",
            title: locale!(zh_cn: "二命「喜或悲的谕告」：百万吨重锤额外暴击伤害提升应用比例", en: "C2: Megaton Extra Crit DMG Bonus Ratio"),
            config: ItemConfigType::Float { min: 0.0, max: 1.0, default: 1.0 }
        },
        ItemConfig {
            name: "c4_mode",
            title: locale!(zh_cn: "四命「专家的直感觉」：效果", en: "C4: Effect"),
            config: ItemConfigType::Option { options: "关闭,莉奈娅后台,莉奈娅前台", default: 1 }
        },
        ItemConfig {
            name: "c4_rate",
            title: locale!(zh_cn: "四命「专家的直感觉」：应用比例", en: "C4: Effect Ratio"),
            config: ItemConfigType::Float { min: 0.0, max: 1.0, default: 1.0 }
        },
        ItemConfig {
            name: "c6_full_moon",
            title: locale!(zh_cn: "六命「黄金猎犬之梦」：月兆·满辉", en: "C6: Full Moon"),
            config: ItemConfigType::Bool { default: true }
        },
    ]);

    #[cfg(not(target_family = "wasm"))]
    const CONFIG_SKILL: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "c1_record_mooncrystallize_rate",
            title: locale!(zh_cn: "「历览编录」：月结晶反应伤害提升应用比例", en: "Record: Mooncrystallize DMG Bonus Ratio"),
            config: ItemConfigType::Float { min: 0.0, max: 1.0, default: 0.0 }
        },
        ItemConfig {
            name: "c1_record_mega_layers",
            title: locale!(zh_cn: "「历览编录」：百万吨重锤消耗层数", en: "Record: Megaton Layers"),
            config: ItemConfigType::Float { min: 0.0, max: 5.0, default: 0.0 }
        },
    ]);

    fn damage_internal<D: DamageBuilder>(context: &DamageContext<'_, D::AttributeType>, s: usize, config: &CharacterSkillConfig, fumo: Option<Element>) -> D::Result {
        let s: LinneaDamageEnum = num::FromPrimitive::from_usize(s).unwrap();
        let (s1, s2, s3) = context.character_common_data.get_3_skill();
        let mut builder = D::new();
        let c1_mega_layers = match *config {
            CharacterSkillConfig::Linnea { c1_record_mega_layers, .. } if c1_record_mega_layers > 0.0 => c1_record_mega_layers.min(5.0),
            _ => context.attribute.get_value(AttributeName::LinneaC1MegaLayers),
        };

        // 技能设置覆盖：月结晶反应伤害提升应用比例
        if context.character_common_data.constellation >= 1 {
            let skill_rate = match *config {
                CharacterSkillConfig::Linnea { c1_record_mooncrystallize_rate, .. } if c1_record_mooncrystallize_rate > 0.0 => Some(c1_record_mooncrystallize_rate),
                _ => None,
            };
            if let Some(rate) = skill_rate {
                let attr_rate = context.attribute.get_value(AttributeName::MoonCrystallizeExtraFixedRate);
                let c6_multiplier = if context.character_common_data.constellation >= 6 { 1.5 * 2.0 } else { 1.0 };
                let def = context.attribute.get_def();
                let desired = def * 0.75 * rate * c6_multiplier;
                let current = def * 0.75 * attr_rate * c6_multiplier;
                let delta = desired - current;
                if delta.abs() > 1e-6 {
                    builder.add_extra_mooncrystallize_fixed("技能设置：历览编录", delta);
                }
            }
        }

        match s {
            LinneaDamageEnum::Normal1 => builder.add_atk_ratio("一段伤害", LINNEA_SKILL.normal_dmg1[s1]),
            LinneaDamageEnum::Normal2 => builder.add_atk_ratio("二段伤害", LINNEA_SKILL.normal_dmg2[s1]),
            LinneaDamageEnum::Normal3 => builder.add_atk_ratio("三段伤害", LINNEA_SKILL.normal_dmg3[s1]),
            LinneaDamageEnum::Aimed => builder.add_atk_ratio("瞄准射击", LINNEA_SKILL.aimed_dmg[s1]),
            LinneaDamageEnum::AimedFull => builder.add_atk_ratio("满蓄力瞄准射击", LINNEA_SKILL.aimed_full_dmg[s1]),
            LinneaDamageEnum::Plunging => builder.add_atk_ratio("下坠期间伤害", LINNEA_SKILL.plunging_dmg[s1]),
            LinneaDamageEnum::PlungingLow => builder.add_atk_ratio("低空坠地冲击伤害", LINNEA_SKILL.plunging_low[s1]),
            LinneaDamageEnum::PlungingHigh => builder.add_atk_ratio("高空坠地冲击伤害", LINNEA_SKILL.plunging_high[s1]),
            LinneaDamageEnum::EHit => builder.add_def_ratio("露米捶捶乱打伤害(1/2)", LINNEA_SKILL.e_hit[s2]),
            LinneaDamageEnum::EHeavy => {
                let ratio = LINNEA_SKILL.e_heavy[s2];
                builder.add_def_ratio("露米加力重锤伤害", ratio);
                builder.add_direct_mooncrystallize_ratio("视为月结晶", ratio);
            }
            LinneaDamageEnum::EMega => {
                let ratio = LINNEA_SKILL.e_mega[s2];
                builder.add_def_ratio("露米百万吨重锤伤害", ratio);
                builder.add_direct_mooncrystallize_ratio("视为月结晶", ratio);
                let c2_mega_crit_damage = context.attribute.get_value(AttributeName::LinneaC2MegaCriticalDamage);
                if c2_mega_crit_damage > 0.0 {
                    builder.add_extra_direct_mooncrystallize_critical_damage("二命：百万吨重锤", c2_mega_crit_damage);
                }
                if c1_mega_layers > 0.0 && context.character_common_data.constellation >= 1 {
                    let extra_ratio = if context.character_common_data.constellation >= 6 {
                        2.25 + 4.5 * (c1_mega_layers - 1.0).max(0.0)
                    } else {
                        0.75 + 1.5 * (c1_mega_layers - 1.0).max(0.0)
                    };
                    builder.add_direct_mooncrystallize_extra_def_ratio("一命：百万吨重锤", extra_ratio);
                }
            }
            LinneaDamageEnum::QHealInitial => {
                builder.add_def_ratio("首次治疗量", LINNEA_SKILL.q_heal_1[s3]);
                builder.add_extra_damage("首次治疗量", LINNEA_SKILL.q_heal_1_fixed[s3]);
                return builder.heal(&context.attribute);
            }
            LinneaDamageEnum::QHealOverTime => {
                builder.add_def_ratio("持续治疗量", LINNEA_SKILL.q_heal_2[s3]);
                builder.add_extra_damage("持续治疗量", LINNEA_SKILL.q_heal_2_fixed[s3]);
                return builder.heal(&context.attribute);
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

    fn new_effect<A: Attribute>(common_data: &CharacterCommonData, config: &CharacterConfig) -> Option<Box<dyn ChangeAttribute<A>>> {
        match *config {
            CharacterConfig::Linnea {
                talent1_enabled,
                talent2_mode,
                talent3_enabled,
                c1_record_mooncrystallize_rate,
                c1_record_mega_layers,
                c2_geo_hydro_crit_damage_rate,
                c2_mega_crit_damage_rate,
                c4_mode,
                c4_rate,
                c6_full_moon,
            } => {
                Some(Box::new(LinneaEffect {
                    talent1_enabled,
                    talent2_mode,
                    talent3_enabled,
                    c1_record_mooncrystallize_rate,
                    c1_record_mega_layers,
                    c2_geo_hydro_crit_damage_rate,
                    c2_mega_crit_damage_rate,
                    c4_mode,
                    c4_rate,
                    c6_full_moon,
                    constellation: common_data.constellation,
                }))
            }
            _ => None
        }
    }

    fn get_target_function_by_role(_role_index: usize, _team: &TeamQuantization, _c: &CharacterCommonData, _w: &WeaponCommonData) -> Box<dyn TargetFunction> {
        Box::new(crate::target_functions::target_functions::geo::linnea_default::LinneaDefaultTargetFunction)
    }
}

pub struct LinneaEffect {
    pub talent1_enabled: bool,
    pub talent2_mode: usize,
    pub talent3_enabled: bool,
    pub c1_record_mooncrystallize_rate: f64,
    pub c1_record_mega_layers: f64,
    pub c2_geo_hydro_crit_damage_rate: f64,
    pub c2_mega_crit_damage_rate: f64,
    pub c4_mode: usize,
    pub c4_rate: f64,
    pub c6_full_moon: bool,
    pub constellation: i32,
}

impl<A: Attribute> ChangeAttribute<A> for LinneaEffect {
    fn change_attribute(&self, attribute: &mut A) {
        if self.constellation >= 4 && self.c4_rate > 0.0 {
            let c4_def = match self.c4_mode {
                1 => 0.25,
                2 => 0.50,
                _ => 0.0,
            };
            if c4_def > 0.0 {
                attribute.add_def_percentage("莉奈娅：四命", c4_def * self.c4_rate);
            }
        }

        if self.talent1_enabled {
            let fwd = Box::new(move |def: f64, _| {
                (def / 100.0 * 0.007).min(0.14)
            });
            let bwd = Box::new(move |grad: f64, def: f64, _| {
                if def < 2000.0 {
                    (grad * 0.00007, 0.0)
                } else {
                    (0.0, 0.0)
                }
            });
            attribute.add_edge1(AttributeName::DEF, AttributeName::EnhanceMoonCrystallizeBase, fwd, bwd, "莉奈娅：栖地考察");
        }

        if self.talent3_enabled {
            let fwd = Box::new(move |def: f64, _| def * 0.05);
            let bwd = Box::new(move |grad: f64, _def: f64, _| (grad * 0.05, 0.0));
            attribute.add_edge1(AttributeName::DEF, AttributeName::ElementalMastery, fwd, bwd, "莉奈娅：万类博物图鉴");
        }

        let geo_res_minus = match self.talent2_mode {
            0 => 0.0,
            2 => 0.30,
            _ => 0.15,
        };
        attribute.set_value_by(AttributeName::ResMinusGeo, "莉奈娅：野外观察手记", geo_res_minus);

        if self.constellation >= 1 && self.c1_record_mooncrystallize_rate > 0.0 {
            let c1_record_mooncrystallize_rate = self.c1_record_mooncrystallize_rate;
            let c6_multiplier = if self.constellation >= 6 { 1.5 * 2.0 } else { 1.0 };
            let fwd = Box::new(move |def: f64, _| def * 0.75 * c1_record_mooncrystallize_rate * c6_multiplier);
            let bwd = Box::new(move |grad: f64, _def: f64, _| (grad * 0.75 * c1_record_mooncrystallize_rate * c6_multiplier, 0.0));
            attribute.add_edge1(AttributeName::DEF, AttributeName::MoonCrystallizeExtraFixedDmg, fwd, bwd, "莉奈娅：一命历览编录");
            attribute.set_value_by(AttributeName::MoonCrystallizeExtraFixedRate, "莉奈娅：一命历览编录", c1_record_mooncrystallize_rate);
        }

        if self.constellation >= 1 && self.c1_record_mega_layers > 0.0 {
            let mega_layers = self.c1_record_mega_layers.min(5.0);
            attribute.set_value_by(AttributeName::LinneaC1MegaLayers, "莉奈娅：一命百万吨重锤层数", mega_layers);
        }

        if self.constellation >= 2 {
            if self.c2_geo_hydro_crit_damage_rate > 0.0 {
                attribute.set_value_by(AttributeName::CriticalDamageGeo, "莉奈娅：二命", 0.4 * self.c2_geo_hydro_crit_damage_rate);
                attribute.set_value_by(AttributeName::CriticalDamageHydro, "莉奈娅：二命", 0.4 * self.c2_geo_hydro_crit_damage_rate);
            }
            if self.c2_mega_crit_damage_rate > 0.0 {
                attribute.set_value_by(AttributeName::LinneaC2MegaCriticalDamage, "莉奈娅：二命百万吨重锤", 1.5 * self.c2_mega_crit_damage_rate);
            }
        }

        if self.constellation >= 6 && self.c6_full_moon {
            attribute.set_value_by(AttributeName::ElevateMoonCrystallize, "莉奈娅：六命", 0.25);
        }
    }
}