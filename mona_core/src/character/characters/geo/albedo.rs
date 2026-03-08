use num_derive::FromPrimitive;
use crate::attribute::{Attribute, AttributeName};
use crate::attribute::attribute::AttributeCommon;
use crate::character::character_common_data::CharacterCommonData;
use crate::common::{Element, WeaponType, StatName, SkillType, ChangeAttribute};
use crate::common::item_config_type::{ItemConfig, ItemConfigType};
use crate::character::{CharacterConfig, CharacterName, CharacterStaticData};
use crate::character::character_sub_stat::CharacterSubStatFamily;
use crate::character::characters::geo::albedo::AlbedoDamageEnum::ETransientBlossom;
use crate::character::skill_config::CharacterSkillConfig;
use crate::character::traits::{CharacterSkillMap, CharacterSkillMapItem, CharacterTrait};
use crate::damage::{DamageContext};
use crate::damage::damage_builder::DamageBuilder;
use crate::target_functions::target_functions::AlbedoDefaultTargetFunction;
use crate::target_functions::TargetFunction;
use crate::team::TeamQuantization;
use crate::weapon::weapon_common_data::WeaponCommonData;
use strum::EnumCount;
use strum_macros::{EnumCount as EnumCountMacro, EnumString};
use crate::common::i18n::{charged_dmg, hit_n_dmg, locale, plunging_dmg};

pub struct AlbedoSkillType {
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

    pub elemental_skill_dmg1: [f64; 15],
    pub elemental_skill_dmg2: [f64; 15],

    pub elemental_burst_dmg1: [f64; 15],
    pub elemental_burst_dmg2: [f64; 15],
}

const ALBEDO_SKILL: AlbedoSkillType = AlbedoSkillType {
    normal_dmg1: [0.3674, 0.3973, 0.4272, 0.4699, 0.4998, 0.534, 0.581, 0.628, 0.675, 0.7262, 0.785, 0.8541, 0.9231, 0.9922, 1.0676],
    normal_dmg2: [0.3674, 0.3973, 0.4272, 0.4699, 0.4998, 0.534, 0.581, 0.628, 0.675, 0.7262, 0.785, 0.8541, 0.9231, 0.9922, 1.0676],
    normal_dmg3: [0.4745, 0.5132, 0.5518, 0.607, 0.6456, 0.6898, 0.7504, 0.8111, 0.8718, 0.9381, 1.0139, 1.1032, 1.1924, 1.2816, 1.3789],
    normal_dmg4: [0.4975, 0.538, 0.5785, 0.6364, 0.6768, 0.7231, 0.7868, 0.8504, 0.914, 0.9835, 1.063, 1.1565, 1.2501, 1.3436, 1.4457],
    normal_dmg5: [0.6207, 0.6713, 0.7218, 0.794, 0.8445, 0.9022, 0.9816, 1.061, 1.1404, 1.227, 1.3263, 1.443, 1.5597, 1.6764, 1.8038],
    charged_dmg1: [0.473, 0.5115, 0.55, 0.605, 0.6435, 0.6875, 0.748, 0.8085, 0.869, 0.935, 1.0106, 1.0996, 1.1885, 1.2774, 1.3745],
    charged_dmg2: [0.602, 0.651, 0.7, 0.77, 0.819, 0.875, 0.952, 1.029, 1.106, 1.19, 1.2862, 1.3994, 1.5126, 1.6258, 1.7493],
    plunging_dmg1: [0.6393, 0.6914, 0.7434, 0.8177, 0.8698, 0.9293, 1.011, 1.0928, 1.1746, 1.2638, 1.353, 1.4422, 1.5314, 1.6206, 1.7098],
    plunging_dmg2: [1.2784, 1.3824, 1.4865, 1.6351, 1.7392, 1.8581, 2.0216, 2.1851, 2.3486, 2.527, 2.7054, 2.8838, 3.0622, 3.2405, 3.4189],
    plunging_dmg3: [1.5968, 1.7267, 1.8567, 2.0424, 2.1723, 2.3209, 2.5251, 2.7293, 2.9336, 3.1564, 3.3792, 3.602, 3.8248, 4.0476, 4.2704],
    elemental_skill_dmg1: [1.304, 1.4018, 1.4996, 1.63, 1.7278, 1.8256, 1.956, 2.0864, 2.2168, 2.3472, 2.4776, 2.608, 2.771, 2.934, 3.097],
    elemental_skill_dmg2: [1.336, 1.4362, 1.5364, 1.67, 1.7702, 1.8704, 2.004, 2.1376, 2.2712, 2.4048, 2.5384, 2.672, 2.839, 3.006, 3.173],
    elemental_burst_dmg1: [3.672, 3.9474, 4.2228, 4.59, 4.8654, 5.1408, 5.508, 5.8752, 6.2424, 6.6096, 6.9768, 7.344, 7.803, 8.262, 8.721],
    elemental_burst_dmg2: [0.72, 0.774, 0.828, 0.9, 0.954, 1.008, 1.08, 1.152, 1.224, 1.296, 1.368, 1.44, 1.53, 1.62, 1.71],
};

const ALBEDO_STATIC_DATA: CharacterStaticData = CharacterStaticData {
    name: CharacterName::Albedo,
    internal_name: "Albedo",
    element: Element::Geo,
    hp: [1030.0, 2671.0, 3554.0, 5317.0, 5944.0, 6839.0, 7675.0, 8579.0, 9207.0, 10119.0, 10746.0, 11669.0, 12296.0, 13226.0, 14166.0],
    atk: [20.0, 51.0, 68.0, 101.0, 113.0, 130.0, 146.0, 163.0, 175.0, 192.0, 204.0, 222.0, 233.0, 251.0, 308.0],
    def: [68.0, 177.0, 235.0, 352.0, 394.0, 453.0, 508.0, 568.0, 610.0, 670.0, 712.0, 773.0, 815.0, 876.0, 938.0],
    sub_stat: CharacterSubStatFamily::Bonus288(StatName::GeoBonus),
    weapon_type: WeaponType::Sword,
    star: 5,
    skill_name1: locale!(
        zh_cn: "普通攻击·西风剑术·白",
        en: "Normal Attack: Favonius Bladework - Weiss",
    ),
    skill_name2: locale!(
        zh_cn: "创生法·拟造阳华",
        en: "Abiogenesis: Solar Isotoma",
    ),
    skill_name3: locale!(
        zh_cn: "诞生式·大地之潮",
        en: "Rite of Progeniture: Tectonic Tide",
    ),
    name_locale: locale!(
        zh_cn: "阿贝多",
        en: "Albedo",
    )
};

#[derive(Copy, Clone, Eq, PartialEq)]
#[derive(FromPrimitive, EnumCountMacro, EnumString)]
pub enum AlbedoDamageEnum {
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
    E1,
    ETransientBlossom,
    Q1,
    QFatalBlossom
}

impl Into<usize> for AlbedoDamageEnum {
    fn into(self) -> usize {
        self as usize
    }
}

impl AlbedoDamageEnum {
    pub fn is_def_ratio(&self) -> bool {
        *self == ETransientBlossom
    }

    pub fn get_skill_type(&self) -> SkillType {
        use AlbedoDamageEnum::*;
        match *self {
            Charged11 | Charged12 => SkillType::ChargedAttack,
            Plunging1 => SkillType::PlungingAttackInAction,
            Plunging2 | Plunging3 => SkillType::PlungingAttackOnGround,
            E1 | ETransientBlossom => SkillType::ElementalSkill,
            Q1 | QFatalBlossom => SkillType::ElementalBurst,
            _ => SkillType::NormalAttack
        }
    }

    pub fn get_element(&self) -> Element {
        use AlbedoDamageEnum::*;
        match *self {
            E1 | ETransientBlossom | Q1 | QFatalBlossom => Element::Geo,
            _ => Element::Physical
        }
    }
}

pub struct Albedo;



pub struct AlbedoEffect {
    pub fatal_count: usize,
    pub magus: bool,
    pub chalk_rate: f64,
    pub enemy_le_50: bool,
    pub own_fumo: bool,
    // `c1_active` = 前端开关 && 命座>=1（在 new_effect 中计算）
    pub c1_active: bool,
    // `c4_active` = 前端开关 && 命座>=4（在 new_effect 中计算）
    // `c4_active` = 命座>=4（在 new_effect 中计算）
    pub c4_active: bool,
    pub c4_rate: f64,
    pub c6_active: bool,
    pub c6_rate: f64,
    pub has_c2: bool,
    pub isotoma_team_rate: f64,
    pub fumo_team_rate: f64,
}

impl<A: Attribute> ChangeAttribute<A> for AlbedoEffect {
    fn change_attribute(&self, attribute: &mut A) {
        // fatal_count 仍由 config 提供（没有合适的通用整数字段）
        // 将 magus/chalk/own_fumo 的效果映射到通用属性：
        if self.magus {
            if self.enemy_le_50 {
                attribute.set_value_by(AttributeName::BonusElementalSkill, "阿贝多-白垩色的威压(低血量)", 0.25 * self.chalk_rate);
            }
            if self.own_fumo {
                attribute.set_value_by(AttributeName::DEFRatioElementalSkill, "阿贝多-白垩色的威压(瑰银)", 2.4 * self.chalk_rate);
            }
        }

        // 如果存在二命，则将生灭计数的防御加成写入元素爆发专用的 DEFRatio 属性，供 damage_internal 使用
        if self.has_c2 && self.fatal_count > 0 {
            let stacks = std::cmp::min(self.fatal_count, 4);
            attribute.set_value_by(AttributeName::DEFRatioElementalBurst, "阿贝多-显生之宙(二命)", stacks as f64 * 0.3);
        }

        // 一命伊甸之花：仅在 active 且 魔导·秘仪 开启时，自身防御提升50%
        if self.c1_active && self.magus {
            attribute.add_def_percentage("阿贝多-伊甸之花-C1", 0.5);
        }

        // 四命神性之陨：下落攻击伤害提高 30%（若魔导开启则为 60%），按 user-specified `c4_rate` 缩放
        if self.c4_active && self.c4_rate > 0.0 {
            let base = if self.magus { 0.60 } else { 0.30 };
            let bonus = base * self.c4_rate;
            attribute.set_value_by(AttributeName::BonusPlungingAttack, "阿贝多-神性之陨-C4", bonus);
        }

        // 追加：炼成阳华/瑰银 后的队伍防御增伤（按阿贝多总防御计算）
        // 使用属性边（edge）将 DEF 映射到各类伤害 Bonus，这样能在属性合成阶段正确包含所有来源的 DEF。
        // 阳华：每1000点防御提高4%，最多12%，再乘以 isotoma_team_rate
        if self.isotoma_team_rate > 0.0 {
            let isotoma_rate = self.isotoma_team_rate;
            let fwd = Box::new(move |def_val: f64, _| {
                let mut v = def_val / 1000.0 * 0.04;
                if v > 0.12 { v = 0.12; }
                v * isotoma_rate
            });
            let bwd = Box::new(move |grad: f64, _x1: f64, _x2: f64| (grad * (1.0/1000.0 * 0.04 * isotoma_rate), 0.0));

            attribute.add_edge1(AttributeName::DEF, AttributeName::BonusNormalAttack, fwd.clone(), bwd.clone(), "阿贝多-炼成阳华-普攻");
            attribute.add_edge1(AttributeName::DEF, AttributeName::BonusChargedAttack, fwd.clone(), bwd.clone(), "阿贝多-炼成阳华-重击");
            attribute.add_edge1(AttributeName::DEF, AttributeName::BonusPlungingAttack, fwd.clone(), bwd.clone(), "阿贝多-炼成阳华-下落");
            attribute.add_edge1(AttributeName::DEF, AttributeName::BonusElementalSkill, fwd.clone(), bwd.clone(), "阿贝多-炼成阳华-技能");
            attribute.add_edge1(AttributeName::DEF, AttributeName::BonusElementalBurst, fwd, bwd, "阿贝多-炼成阳华-爆发");
        }

        // 瑰银：每1000点防御提高10%，最多30%，再乘以 fumo_team_rate
        if self.fumo_team_rate > 0.0 {
            let fumo_rate = self.fumo_team_rate;
            let fwd2 = Box::new(move |def_val: f64, _| {
                let mut v = def_val / 1000.0 * 0.10;
                if v > 0.30 { v = 0.30; }
                v * fumo_rate
            });
            let bwd2 = Box::new(move |grad: f64, _x1: f64, _x2: f64| (grad * (1.0/1000.0 * 0.10 * fumo_rate), 0.0));

            attribute.add_edge1(AttributeName::DEF, AttributeName::BonusNormalAttack, fwd2.clone(), bwd2.clone(), "阿贝多-炼成瑰银-普攻");
            attribute.add_edge1(AttributeName::DEF, AttributeName::BonusChargedAttack, fwd2.clone(), bwd2.clone(), "阿贝多-炼成瑰银-重击");
            attribute.add_edge1(AttributeName::DEF, AttributeName::BonusPlungingAttack, fwd2.clone(), bwd2.clone(), "阿贝多-炼成瑰银-下落");
            attribute.add_edge1(AttributeName::DEF, AttributeName::BonusElementalSkill, fwd2.clone(), bwd2.clone(), "阿贝多-炼成瑰银-技能");
            attribute.add_edge1(AttributeName::DEF, AttributeName::BonusElementalBurst, fwd2, bwd2, "阿贝多-炼成瑰银-爆发");
        }

        // 六命无垢之土：按配置应用全局增伤与生灭之花的防御固定伤害
        if self.c6_active && self.c6_rate > 0.0 {
            let mut total_bonus = 0.17 * self.c6_rate;
            if self.magus {
                total_bonus += 0.17 * self.c6_rate;
            }
            if total_bonus > 0.0 {
                attribute.set_value_by(AttributeName::BonusBase, "阿贝多-无垢之土-C6-增伤", total_bonus);
            }

            // 对于生灭之花（元素爆发），额外添加基于防御的固定伤害：250% * c6_rate
            attribute.set_value_by(AttributeName::DEFRatioElementalBurst, "阿贝多-无垢之土-C6-生灭之花防御加成", 2.5 * self.c6_rate);
        }
    }
}

#[derive(Copy, Clone, FromPrimitive)]
pub enum AlbedoRoleEnum {
    Sub
}

impl CharacterTrait for Albedo {
    const STATIC_DATA: CharacterStaticData = ALBEDO_STATIC_DATA;
    type SkillType = AlbedoSkillType;
    const SKILL: Self::SkillType = ALBEDO_SKILL;
    type DamageEnumType = AlbedoDamageEnum;
    type RoleEnum = AlbedoRoleEnum;

    #[cfg(not(target_family = "wasm"))]
    const SKILL_MAP: CharacterSkillMap = CharacterSkillMap {
        skill1: Some(&[
            CharacterSkillMapItem { index: AlbedoDamageEnum::Normal1 as usize, text: hit_n_dmg!(1) },
            CharacterSkillMapItem { index: AlbedoDamageEnum::Normal2 as usize, text: hit_n_dmg!(2) },
            CharacterSkillMapItem { index: AlbedoDamageEnum::Normal3 as usize, text: hit_n_dmg!(3) },
            CharacterSkillMapItem { index: AlbedoDamageEnum::Normal4 as usize, text: hit_n_dmg!(4) },
            CharacterSkillMapItem { index: AlbedoDamageEnum::Normal5 as usize, text: hit_n_dmg!(5) },
            CharacterSkillMapItem { index: AlbedoDamageEnum::Charged11 as usize, text: charged_dmg!(1) },
            CharacterSkillMapItem { index: AlbedoDamageEnum::Charged12 as usize, text: charged_dmg!(2) },
            CharacterSkillMapItem { index: AlbedoDamageEnum::Plunging1 as usize, text: plunging_dmg!(1) },
            CharacterSkillMapItem { index: AlbedoDamageEnum::Plunging2 as usize, text: plunging_dmg!(2) },
            CharacterSkillMapItem { index: AlbedoDamageEnum::Plunging3 as usize, text: plunging_dmg!(3) },
        ]),
        skill2: Some(&[
            CharacterSkillMapItem { index: AlbedoDamageEnum::E1 as usize, text: locale!(zh_cn: "技能伤害", en: "Skill DMG") },
            CharacterSkillMapItem { index: AlbedoDamageEnum::ETransientBlossom as usize, text: locale!(zh_cn: "刹那之花伤害", en: "Transient Blossom DMG") },
        ]),
        skill3: Some(&[
            CharacterSkillMapItem { index: AlbedoDamageEnum::Q1 as usize, text: locale!(zh_cn: "爆发伤害", en: "Burst DMG") },
            CharacterSkillMapItem { index: AlbedoDamageEnum::QFatalBlossom as usize, text: locale!(zh_cn: "生灭之花", en: "Fatal Blossom DMG") },
        ])
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG_DATA: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "magus",
            title: locale!(zh_cn: "魔导·秘仪", en: "Magus (Magical Mystery)"),
            config: ItemConfigType::Bool { default: false }
        },
        ItemConfig {
            name: "enemy_le_50",
            title: locale!(zh_cn: "敌人生命低于50%", en: "Enemy HP <= 50%"),
            config: ItemConfigType::Bool { default: false }
        },
        ItemConfig {
            name: "own_fumo",
            title: locale!(zh_cn: "存在自身瑰银", en: "Own Fumo Present"),
            config: ItemConfigType::Bool { default: false }
        },
        ItemConfig {
            name: "chalk_rate",
            title: locale!(zh_cn: "白垩色的威压 生效比例", en: "Chalk Rate"),
            config: ItemConfigType::Float { min: 0.0, max: 1.0, default: 0.0 }
        },
        ItemConfig {
            name: "isotoma_team_rate",
            title: locale!(zh_cn: "炼成阳华 增伤比例", en: "Isotoma Team DEF->DMG Rate"),
            config: ItemConfigType::Float { min: 0.0, max: 1.0, default: 0.0 }
        },
        ItemConfig {
            name: "fumo_team_rate",
            title: locale!(zh_cn: "炼成瑰银 增伤比例", en: "Fumo Team DEF->DMG Rate (Magus)"),
            config: ItemConfigType::Float { min: 0.0, max: 1.0, default: 0.0 }
        },
        ItemConfig {
            name: "c1",
            title: locale!(zh_cn: "伊甸之花(C1)", en: "Edenic Flower (C1)"),
            config: ItemConfigType::Bool { default: false }
        },
        ItemConfig {
            name: "fatal_count",
            title: locale!(zh_cn: "生灭之花数量(C2)", en: "Fatal Blossom Count (C2)"),
            config: ItemConfigType::Int { min: 0, max: 4, default: 0 }
        },
        ItemConfig {
            name: "c4_rate",
            title: locale!(zh_cn: "神性之陨(C4) 应用比例", en: "C4 Application Rate (Divine Fall)"),
            config: ItemConfigType::Float { min: 0.0, max: 1.0, default: 0.0 }
        },
        ItemConfig {
            name: "c6_rate",
            title: locale!(zh_cn: "无垢之土(C6) 应用比例", en: "C6 Application Rate (Pure Land)"),
            config: ItemConfigType::Float { min: 0.0, max: 1.0, default: 0.0 }
        }
    ]);

    fn damage_internal<D: DamageBuilder>(context: &DamageContext<'_, D::AttributeType>, s: usize, config: &CharacterSkillConfig, fumo: Option<Element>) -> D::Result {
        let s = num::FromPrimitive::from_usize(s).unwrap();
        // 优先使用通用属性（若 new_effect 已写入），否则退回到传入的 config
        let attr_bonus_skill = context.attribute.get_value(AttributeName::BonusElementalSkill);
        let attr_def_ratio_skill = context.attribute.get_value(AttributeName::DEFRatioElementalSkill);

        let (fatal_count, magus, chalk_rate, enemy_le_50, own_fumo, c6_rate) = match *config {
            CharacterSkillConfig::Albedo { fatal_count, magus, chalk_rate, enemy_le_50, own_fumo, c6_rate, .. } => {
                // 若通用属性存在，则用之（视为 magus 已开启，并根据 DEFRatio 反推 chalk_rate）
                let magus_final = magus || attr_bonus_skill > 0.0 || attr_def_ratio_skill > 0.0;
                let chalk_final = if attr_def_ratio_skill > 0.0 {
                    // attr_def_ratio_skill = 2.4 * chalk_rate => chalk_rate = attr_def_ratio_skill / 2.4
                    attr_def_ratio_skill / 2.4
                } else {
                    chalk_rate
                };
                (fatal_count, magus_final, chalk_final, enemy_le_50, own_fumo, c6_rate)
            }
            _ => (0, false, 0.0, false, false, 0.0)
        };

        // 元素爆发专用的 DEFRatio 属性（若 new_effect 已写入，则通过属性系统生效）

        let s1 = context.character_common_data.skill1;
        let s2 = context.character_common_data.skill2;
        let s3 = context.character_common_data.skill3;
        let ratio = match s {
            AlbedoDamageEnum::Normal1 => ALBEDO_SKILL.normal_dmg1[s1],
            AlbedoDamageEnum::Normal2 => ALBEDO_SKILL.normal_dmg2[s1],
            AlbedoDamageEnum::Normal3 => ALBEDO_SKILL.normal_dmg3[s1],
            AlbedoDamageEnum::Normal4 => ALBEDO_SKILL.normal_dmg4[s1],
            AlbedoDamageEnum::Normal5 => ALBEDO_SKILL.normal_dmg5[s1],
            AlbedoDamageEnum::Charged11 => ALBEDO_SKILL.charged_dmg1[s1],
            AlbedoDamageEnum::Charged12 => ALBEDO_SKILL.charged_dmg2[s1],
            AlbedoDamageEnum::Plunging1 => ALBEDO_SKILL.plunging_dmg1[s1],
            AlbedoDamageEnum::Plunging2 => ALBEDO_SKILL.plunging_dmg2[s1],
            AlbedoDamageEnum::Plunging3 => ALBEDO_SKILL.plunging_dmg3[s1],
            AlbedoDamageEnum::E1 => ALBEDO_SKILL.elemental_skill_dmg1[s2],
            AlbedoDamageEnum::ETransientBlossom => ALBEDO_SKILL.elemental_skill_dmg2[s2],
            AlbedoDamageEnum::Q1 => ALBEDO_SKILL.elemental_burst_dmg1[s3],
            AlbedoDamageEnum::QFatalBlossom => ALBEDO_SKILL.elemental_burst_dmg2[s3]
        };
        let mut builder = D::new();
        if s.is_def_ratio() {
            builder.add_def_ratio("技能倍率", ratio)
        } else {
            builder.add_atk_ratio("技能倍率", ratio)
        }
        // 二命生灭计数的防御加成由属性系统统一写入（见 AlbedoEffect::change_attribute），
        // damage_internal 不再在 builder 端重复添加，避免双重计入。

        // 当魔导·秘仪开关开启时，应用“白垩色的威压”Buffed State
        // - 对生命值低于50%的敌人：刹那之花造成伤害提高25%
        // - 若场上存在由阿贝多自身生成的瑰银，还会额外增加相当于阿贝多防御力240%的伤害
        // 上述效果均按用户设置的比例 `chalk_rate` 应用（0..1）以近似表示平均命中/生效比例
        if magus {
            if enemy_le_50 {
                builder.add_extra_independent_multiplier("白垩色的威压·低血量增伤", 0.25 * chalk_rate);
            }

            if own_fumo {
                // 额外基于防御的固定伤害部分：相当于防御的240% -> add_def_ratio 乘以 def
                builder.add_def_ratio("白垩色的威压·瑰银加成", 2.4 * chalk_rate);
            }
        }

        // C6: 无垢之土的增伤效果
        // - 若命座>=6，则按 c6_rate 应用 17% 的全局增伤
        // - 若同时魔导·秘仪开启，再额外应用 17%（按 c6_rate 缩放）
        // - 对于生灭之花（QFatalBlossom），额外添加基于防御的固定伤害，等同于阿贝多防御力的 250% * c6_rate
        if c6_rate > 0.0 && context.character_common_data.constellation >= 6 {
            builder.add_extra_independent_multiplier("无垢之土·六命增伤", 0.17 * c6_rate);
            if magus {
                builder.add_extra_independent_multiplier("无垢之土·六命·魔导加成", 0.17 * c6_rate);
            }

            if s == AlbedoDamageEnum::QFatalBlossom {
                builder.add_def_ratio("无垢之土·生灭之花防御加成", 2.5 * c6_rate);
            }
        }

        builder.damage(
            &context.attribute,
            &context.enemy,
            s.get_element(),
            s.get_skill_type(),
            90,
            fumo,
        )
    }

    fn new_effect<A: Attribute>(_common_data: &CharacterCommonData, _config: &CharacterConfig) -> Option<Box<dyn ChangeAttribute<A>>> {
        // 将 common_data 的命座信息传入 effect，以便 effect 在属性阶段写入二命相关属性
        match *_config {
            CharacterConfig::Albedo { fatal_count, c1, c4_rate, magus, chalk_rate, enemy_le_50, own_fumo, isotoma_team_rate, fumo_team_rate, c6_rate } => {
                let c1_constellation = _common_data.constellation >= 1;
                let c4_constellation = _common_data.constellation >= 4;
                let c6_constellation = _common_data.constellation >= 6;
                let has_c2 = _common_data.constellation >= 2;
                Some(Box::new(AlbedoEffect {
                    fatal_count,
                    magus,
                    chalk_rate,
                    enemy_le_50,
                    own_fumo,
                    c1_active: c1 && c1_constellation,
                    // 不再使用前端开关，C4 仅由命座（>=4）控制；前端可通过 c4_rate=0 关闭效果
                    c4_active: c4_constellation,
                    c4_rate,
                    c6_active: c6_constellation,
                    c6_rate,
                    has_c2,
                    isotoma_team_rate,
                    fumo_team_rate,
                }))
            }
            _ => None
        }
    }

    fn get_target_function_by_role(role_index: usize, _team: &TeamQuantization, _c: &CharacterCommonData, _w: &WeaponCommonData) -> Box<dyn TargetFunction> {
        let role: AlbedoRoleEnum = num::FromPrimitive::from_usize(role_index).unwrap();

        match role {
            AlbedoRoleEnum::Sub => Box::new(AlbedoDefaultTargetFunction)
        }
    }
}
