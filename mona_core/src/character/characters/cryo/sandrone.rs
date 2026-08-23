use crate::attribute::{Attribute, AttributeName, AttributeCommon};
use crate::character::character_common_data::CharacterCommonData;
use crate::character::{CharacterConfig, CharacterName, CharacterStaticData};
use crate::character::character_sub_stat::CharacterSubStatFamily;
use crate::character::skill_config::CharacterSkillConfig;
use crate::character::traits::{CharacterSkillMap, CharacterSkillMapItem, CharacterTrait};
use crate::character::macros::{damage_enum, skill_map};
use crate::common::{ChangeAttribute, Element, SkillType, StatName, WeaponType};
use crate::common::i18n::locale;
use crate::common::item_config_type::{ItemConfig, ItemConfigType};
use crate::damage::damage_builder::DamageBuilder;
use crate::damage::DamageContext;
use crate::target_functions::target_function::TargetFunctionMetaTrait;
use crate::target_functions::TargetFunction;
use crate::team::TeamQuantization;
use crate::weapon::weapon_common_data::WeaponCommonData;
use num;

pub struct SandroneSkillType {
    pub normal_dmg1: [f64; 15],
    pub normal_dmg2: [f64; 15],
    pub normal_dmg3: [f64; 15],
    pub charged_sweep: [f64; 15],
    pub charged_ray: [f64; 15],
    pub charged_ray_stellar: [f64; 15],
    pub overload: [f64; 15],
    pub plunging_dmg1: [f64; 15],
    pub plunging_dmg2: [f64; 15],
    pub plunging_dmg3: [f64; 15],

    pub prism_bomb: [f64; 15],
    pub prism_bomb_stellar: [f64; 15],

    pub burst_bombard: [f64; 15],
    pub burst_beam: [f64; 15],
    pub burst_beam_stellar: [f64; 15],
}

pub const SANDRONE_SKILL: SandroneSkillType = SandroneSkillType {
    normal_dmg1: [0.7629, 0.825, 0.8871, 0.9758, 1.0378, 1.1088, 1.2064, 1.304, 1.4015, 1.508, 1.6144, 1.7209, 1.8273, 1.9338, 2.0402],
    normal_dmg2: [0.672, 0.7267, 0.7814, 0.8595, 0.9142, 0.9767, 1.0627, 1.1486, 1.2345, 1.3283, 1.4221, 1.5158, 1.6096, 1.7034, 1.7971],
    normal_dmg3: [1.028, 1.1117, 1.1954, 1.3149, 1.3986, 1.4942, 1.6257, 1.7572, 1.8887, 2.0322, 2.1756, 2.3191, 2.4625, 2.606, 2.7494],
    charged_sweep: [0.43, 0.465, 0.5, 0.55, 0.585, 0.625, 0.68, 0.735, 0.79, 0.85, 0.91, 0.97, 1.03, 1.09, 1.15],
    charged_ray: [1.2255, 1.3253, 1.425, 1.5675, 1.6673, 1.7813, 1.938, 2.0948, 2.2515, 2.4225, 2.5935, 2.7645, 2.9355, 3.1065, 3.2775],
    charged_ray_stellar: [0.817, 0.8835, 0.95, 1.045, 1.1115, 1.1875, 1.292, 1.3965, 1.501, 1.615, 1.729, 1.843, 1.957, 2.071, 2.185],
    overload: [0.43, 0.465, 0.5, 0.55, 0.585, 0.625, 0.68, 0.735, 0.79, 0.85, 0.91, 0.97, 1.03, 1.09, 1.15],
    plunging_dmg1: [0.7459, 0.8066, 0.8673, 0.954, 1.0147, 1.0841, 1.1795, 1.2749, 1.3703, 1.4744, 1.5785, 1.6826, 1.7866, 1.8907, 1.9948],
    plunging_dmg2: [1.4914, 1.6128, 1.7342, 1.9077, 2.0291, 2.1678, 2.3586, 2.5493, 2.7401, 2.9482, 3.1563, 3.3644, 3.5725, 3.7806, 3.9887],
    plunging_dmg3: [1.8629, 2.0145, 2.1662, 2.3828, 2.5344, 2.7077, 2.946, 3.1842, 3.4225, 3.6825, 3.9424, 4.2023, 4.4623, 4.7222, 4.9821],

    prism_bomb: [0.324, 0.3483, 0.3726, 0.405, 0.4293, 0.4536, 0.486, 0.5184, 0.5508, 0.5832, 0.6156, 0.648, 0.6885, 0.729, 0.7695],
    prism_bomb_stellar: [0.216, 0.2322, 0.2484, 0.27, 0.2862, 0.3024, 0.324, 0.3456, 0.3672, 0.3888, 0.4104, 0.432, 0.459, 0.486, 0.513],

    burst_bombard: [0.8822, 0.9483, 1.0145, 1.1027, 1.1689, 1.235, 1.3232, 1.4115, 1.4997, 1.5879, 1.6761, 1.7643, 1.8746, 1.9849, 2.0951],
    burst_beam: [3.308, 3.5561, 3.8042, 4.135, 4.3831, 4.6312, 4.962, 5.2928, 5.6236, 5.9544, 6.2852, 6.616, 7.0295, 7.443, 7.8565],
    burst_beam_stellar: [2.2053, 2.3707, 2.5361, 2.7567, 2.9221, 3.0875, 3.308, 3.5285, 3.7491, 3.9696, 4.1901, 4.4107, 4.6863, 4.962, 5.2377],
};

pub const SANDRONE_STATIC_DATA: CharacterStaticData = CharacterStaticData {
    name: CharacterName::Sandrone,
    internal_name: "Sandrone",
    element: Element::Cryo,
    hp: [1030.0, 2671.0, 3554.0, 5317.0, 5944.0, 6839.0, 7675.0, 8579.0, 9207.0, 10119.0, 10746.0, 11669.0, 12296.0, 13226.0, 14166.0],
    atk: [26.63, 69.07, 91.9, 137.51, 153.73, 176.87, 198.49, 221.87, 238.09, 261.68, 277.9, 301.76, 317.98, 342.03, 418.98],
    def: [58.57, 151.94, 202.16, 302.5, 338.18, 389.08, 436.66, 488.09, 523.78, 575.67, 611.36, 663.84, 699.52, 752.41, 805.89],
    sub_stat: CharacterSubStatFamily::CriticalRate192,
    weapon_type: WeaponType::Claymore,
    star: 5,
    skill_name1: locale!(zh_cn: "事象数式·自明演绎", en: "Formula of Phenomena: Self-Evident Deduction"),
    skill_name2: locale!(zh_cn: "事象数式·游衍解析", en: "Formula of Phenomena: Derivative Analysis"),
    skill_name3: locale!(zh_cn: "事象数式·万理证毕", en: "Formula of Phenomena: Proof of All Principles"),
    name_locale: locale!(zh_cn: "桑多涅", en: "Sandrone")
};

pub struct SandroneEffect {
    pub stellar_base_bonus: f64, // 被动：星耀祝礼·唯理为光 - 星超导基础伤害提升
    pub em_bonus_rate: f64,      // 被动：淑女的行事准则 - 基于攻击力的元素精通加成比例
    pub c1_stellar_bonus: f64,   // 一命：鎏金未凋 - 星超导反应伤害提升
    pub c6_elevate: f64,         // 六命：水仙梦醒 - 所有星超导伤害擢升
}

impl<A: Attribute> ChangeAttribute<A> for SandroneEffect {
    fn change_attribute(&self, attribute: &mut A) {
        // 被动：淑女的行事准则 - 每100点攻击力提升8点元素精通，至多160点
        // 使用 ATKExcludingSecondaryConversion 避免循环依赖
        if self.em_bonus_rate > 0.0 {
            let em_bonus_rate = self.em_bonus_rate;
            attribute.add_edge1(
                AttributeName::ATKExcludingSecondaryConversion,
                AttributeName::ElementalMasteryExtra,
                Box::new(move |atk, _| (atk / 100.0 * em_bonus_rate * 100.0).min(160.0)),
                Box::new(move |grad, atk, _| {
                    let current = (atk / 100.0 * em_bonus_rate * 100.0).min(160.0);
                    let atk_grad = if current >= 160.0 { 0.0 } else { grad * em_bonus_rate };
                    (atk_grad, 0.0)
                }),
                "桑多涅被动：淑女的行事准则"
            );
        }

        // 被动：星耀祝礼·唯理为光 - 每100点攻击力提升0.7%星超导反应基础伤害，至多14%
        if self.stellar_base_bonus > 0.0 {
            attribute.add_edge1(
                AttributeName::ATK,
                AttributeName::EnhanceStellarConductBase,
                Box::new(move |atk, _| (atk / 100.0 * 0.007).min(0.14)),
                Box::new(move |grad, atk, _| {
                    let current = (atk / 100.0 * 0.007).min(0.14);
                    let atk_grad = if current >= 0.14 { 0.0 } else { grad * 0.007 / 100.0 };
                    (atk_grad, 0.0)
                }),
                "桑多涅被动：星耀祝礼·唯理为光"
            );
        }

        // 一命：鎏金未凋 - 队伍星超导反应伤害提升30%
        if self.c1_stellar_bonus > 0.0 {
            attribute.set_value_by(AttributeName::EnhanceStellarConduct, "桑多涅一命：鎏金未凋", self.c1_stellar_bonus);
        }

        // 六命：水仙梦醒 - 所有星超导伤害擢升20%
        if self.c6_elevate > 0.0 {
            attribute.set_value_by(AttributeName::ElevateStellarConduct, "桑多涅六命：水仙梦醒", self.c6_elevate);
        }
    }
}

damage_enum!(
    SandroneDamageEnum
    Normal1
    Normal2
    Normal3
    ChargedSweep
    ChargedRay
    ChargedRayStellar
    Overload
    Plunging1
    Plunging2
    Plunging3
    SkillPrism
    SkillPrismStellar
    BurstBombard
    BurstBeam
    BurstBeamStellar
    C4Resonator
    C6Cluster
    C6ClusterStellar
);

impl SandroneDamageEnum {
    pub fn get_element(&self) -> Element {
        use SandroneDamageEnum::*;
        match *self {
            Normal1 | Normal2 | Normal3 | Plunging1 | Plunging2 | Plunging3 => Element::Physical,
            ChargedSweep | ChargedRay | ChargedRayStellar | Overload
            | SkillPrism | SkillPrismStellar | BurstBombard | BurstBeam | BurstBeamStellar
            | C4Resonator | C6Cluster | C6ClusterStellar => Element::Cryo,
        }
    }

    pub fn get_skill_type(&self) -> SkillType {
        use SandroneDamageEnum::*;
        match *self {
            Normal1 | Normal2 | Normal3 => SkillType::NormalAttack,
            ChargedSweep | ChargedRay | ChargedRayStellar | Overload | C6Cluster | C6ClusterStellar => SkillType::ChargedAttack,
            Plunging1 => SkillType::PlungingAttackInAction,
            Plunging2 | Plunging3 => SkillType::PlungingAttackOnGround,
            SkillPrism | SkillPrismStellar => SkillType::ElementalSkill,
            BurstBombard | BurstBeam | BurstBeamStellar => SkillType::ElementalBurst,
            C4Resonator => SkillType::NoneType,
        }
    }
}

pub struct Sandrone;

impl CharacterTrait for Sandrone {
    const STATIC_DATA: CharacterStaticData = SANDRONE_STATIC_DATA;
    type SkillType = SandroneSkillType;
    const SKILL: Self::SkillType = SANDRONE_SKILL;
    type DamageEnumType = SandroneDamageEnum;
    type RoleEnum = ();

    #[cfg(not(target_family = "wasm"))]
    const SKILL_MAP: CharacterSkillMap = CharacterSkillMap {
        skill1: skill_map!(
            SandroneDamageEnum
            Normal1 locale!(zh_cn: "一段伤害", en: "1-Hit DMG")
            Normal2 locale!(zh_cn: "二段伤害", en: "2-Hit DMG")
            Normal3 locale!(zh_cn: "三段伤害", en: "3-Hit DMG")
            ChargedSweep locale!(zh_cn: "重击扫射伤害", en: "Charged Sweep DMG")
            ChargedRay locale!(zh_cn: "重击冷凝射线伤害", en: "Charged Condensed Ray DMG")
            ChargedRayStellar locale!(zh_cn: "重击冷凝射线·星超导伤害", en: "Charged Condensed Ray Stellar Conduct DMG")
            Overload locale!(zh_cn: "功率过载伤害", en: "Overload DMG")
            Plunging1 locale!(zh_cn: "下坠期间伤害", en: "Plunging DMG")
            Plunging2 locale!(zh_cn: "低空坠地冲击伤害", en: "Low Plunging DMG")
            Plunging3 locale!(zh_cn: "高空坠地冲击伤害", en: "High Plunging DMG")
        ),
        skill2: skill_map!(
            SandroneDamageEnum
            SkillPrism locale!(zh_cn: "棱晶弹伤害", en: "Prism Bomb DMG")
            SkillPrismStellar locale!(zh_cn: "棱晶弹·星超导伤害", en: "Prism Bomb Stellar Conduct DMG")
            C4Resonator locale!(zh_cn: "棱晶谐振炮伤害", en: "Prism Resonator DMG")
        ),
        skill3: skill_map!(
            SandroneDamageEnum
            BurstBombard locale!(zh_cn: "轰炸伤害", en: "Bombardment DMG")
            BurstBeam locale!(zh_cn: "聚能光束伤害", en: "Focused Beam DMG")
            BurstBeamStellar locale!(zh_cn: "聚能光束·星超导伤害", en: "Focused Beam Stellar Conduct DMG")
            C6Cluster locale!(zh_cn: "六命：集束型冷凝射线伤害（单段）", en: "C6: Cluster Condensed Ray DMG (Per Hit)")
            C6ClusterStellar locale!(zh_cn: "六命：集束型冷凝射线·星超导伤害（单段）", en: "C6: Cluster Condensed Ray Stellar Conduct DMG (Per Hit)")
        )
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG_DATA: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "stellar_base_active",
            title: locale!(
                zh_cn: "星耀祝礼·唯理为光生效",
                en: "Stellar Blessing Active"
            ),
            config: ItemConfigType::Bool { default: true }
        },
        ItemConfig {
            name: "em_conversion_active",
            title: locale!(
                zh_cn: "淑女的行事准则生效",
                en: "Lady's Code Active"
            ),
            config: ItemConfigType::Bool { default: true }
        },
        ItemConfig {
            name: "c1_team_stellar",
            title: locale!(
                zh_cn: "一命：队伍星超导反应+30%（解算模式）",
                en: "C1: Team Stellar Conduct +30% (Calc Mode)"
            ),
            config: ItemConfigType::Bool { default: true }
        },
        ItemConfig {
            name: "c6_elevate_active",
            title: locale!(
                zh_cn: "六命：所有星超导伤害擢升20%",
                en: "C6: All Stellar Conduct DMG Elevated 20%"
            ),
            config: ItemConfigType::Bool { default: true }
        }
    ]);

    #[cfg(not(target_family = "wasm"))]
    const CONFIG_SKILL: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "c2_ray_stacks",
            title: locale!(
                zh_cn: "二命：冷凝射线暴伤层数",
                en: "C2: Condensed Ray CRIT DMG Stacks"
            ),
            config: ItemConfigType::Float { min: 0.0, max: 3.0, default: 0.0 }
        },
        ItemConfig {
            name: "prism_overcharge",
            title: locale!(
                zh_cn: "悠久的演算机关：解算功率>50（棱晶弹400%）",
                en: "Enduring Mechanism: Power>50 (Prism Bomb 400%)"
            ),
            config: ItemConfigType::Bool { default: false }
        },
        ItemConfig {
            name: "burst_tactics_stacks",
            title: locale!(
                zh_cn: "改进战术层数（聚能光束增伤）",
                en: "Improved Tactics Stacks (Beam DMG)"
            ),
            config: ItemConfigType::Float { min: 0.0, max: 10.0, default: 0.0 }
        },
        ItemConfig {
            name: "stellarconduct_hits",
            title: locale!(
                zh_cn: "星超导伤害次数",
                en: "Stellar Conduct DMG Count"
            ),
            config: ItemConfigType::Float { min: 0.0, max: 12.0, default: 0.0 }
        },
    ]);

    fn damage_internal<D: DamageBuilder>(context: &DamageContext<'_, D::AttributeType>, s: usize, config: &CharacterSkillConfig, fumo: Option<Element>) -> D::Result {
        let s: SandroneDamageEnum = num::FromPrimitive::from_usize(s).unwrap();
        let (s1, s2, s3) = context.character_common_data.get_3_skill();
        let constellation = context.character_common_data.constellation;

        let c2_ray_stacks = match *config {
            CharacterSkillConfig::Sandrone { c2_ray_stacks, .. } => c2_ray_stacks,
            _ => 0.0,
        };
        let prism_overcharge = match *config {
            CharacterSkillConfig::Sandrone { prism_overcharge, .. } => prism_overcharge,
            _ => false,
        };
        let burst_tactics_stacks = match *config {
            CharacterSkillConfig::Sandrone { burst_tactics_stacks, .. } => burst_tactics_stacks,
            _ => 0.0,
        };
        let stellarconduct_hits = match *config {
            CharacterSkillConfig::Sandrone { stellarconduct_hits, .. } => stellarconduct_hits,
            _ => 0.0,
        };
        // 二命：回望镜中 - 冷凝射线暴击伤害提升40%，每次发射额外20%，至多3层
        let c2_ray_crit_dmg = if constellation >= 2 {
            0.4 + 0.2 * c2_ray_stacks.min(3.0)
        } else {
            0.0
        };
        // 悠久的演算机关 - 解算功率>50时，第二枚棱晶弹（星超导）造成原本400%伤害
        let prism_stellar_mult = if prism_overcharge { 4.0 } else { 1.0 };
        // 悠久的演算机关 - 聚能光束造成原本 100% + 层数*10% 的伤害（至多+100%）
        let beam_tactics_mult = 1.0 + 0.1 * burst_tactics_stacks.min(10.0);
        // 星超导基础倍率与星超导伤害次数相关：0/1/2/.../12 -> 1.00/1.45/1.50/.../2.00
        let stellarconduct_base = match stellarconduct_hits.round().clamp(0.0, 12.0) as usize {
            0 => 1.00,
            1 => 1.45,
            2 => 1.50,
            3 => 1.54,
            4 => 1.60,
            5 => 1.64,
            6 => 1.70,
            7 => 1.75,
            8 => 1.79,
            9 => 1.85,
            10 => 1.89,
            11 => 1.95,
            _ => 2.00,
        };
        use SandroneDamageEnum::*;
        let mut builder = D::new();

        match s {
            Normal1 => { builder.add_atk_ratio("一段伤害", SANDRONE_SKILL.normal_dmg1[s1]); },
            Normal2 => { builder.add_atk_ratio("二段伤害", SANDRONE_SKILL.normal_dmg2[s1]); },
            Normal3 => { builder.add_atk_ratio("三段伤害", SANDRONE_SKILL.normal_dmg3[s1]); },
            ChargedSweep => { builder.add_atk_ratio("重击扫射伤害", SANDRONE_SKILL.charged_sweep[s1]); },
            ChargedRay => {
                builder.add_atk_ratio("重击冷凝射线伤害", SANDRONE_SKILL.charged_ray[s1]);
                if c2_ray_crit_dmg > 0.0 {
                    builder.add_extra_critical_damage("二命：回望镜中", c2_ray_crit_dmg);
                }
            },
            ChargedRayStellar => {
                builder.add_direct_stellarconduct_base_bonus("星超导伤害次数", stellarconduct_base - 1.0);
                builder.add_direct_stellarconduct_ratio("重击冷凝射线·星超导伤害", SANDRONE_SKILL.charged_ray_stellar[s1]);
                if c2_ray_crit_dmg > 0.0 {
                    builder.add_extra_critical_damage_stellarconduct("二命：回望镜中", c2_ray_crit_dmg);
                }
            },
            Overload => { builder.add_atk_ratio("功率过载伤害", SANDRONE_SKILL.overload[s1]); },
            Plunging1 => { builder.add_atk_ratio("下坠期间伤害", SANDRONE_SKILL.plunging_dmg1[s1]); },
            Plunging2 => { builder.add_atk_ratio("低空坠地冲击伤害", SANDRONE_SKILL.plunging_dmg2[s1]); },
            Plunging3 => { builder.add_atk_ratio("高空坠地冲击伤害", SANDRONE_SKILL.plunging_dmg3[s1]); },
            SkillPrism => { builder.add_atk_ratio("棱晶弹伤害", SANDRONE_SKILL.prism_bomb[s2]); },
            SkillPrismStellar => {
                builder.add_direct_stellarconduct_base_bonus("星超导伤害次数", stellarconduct_base - 1.0);
                builder.add_direct_stellarconduct_ratio("棱晶弹·星超导伤害", SANDRONE_SKILL.prism_bomb_stellar[s2] * prism_stellar_mult);
            },
            BurstBombard => { builder.add_atk_ratio("轰炸伤害（3段）", SANDRONE_SKILL.burst_bombard[s3] * 3.0); },
            BurstBeam => { builder.add_atk_ratio("聚能光束伤害", SANDRONE_SKILL.burst_beam[s3] * beam_tactics_mult); },
            BurstBeamStellar => {
                builder.add_direct_stellarconduct_base_bonus("星超导伤害次数", stellarconduct_base - 1.0);
                builder.add_direct_stellarconduct_ratio("聚能光束·星超导伤害", SANDRONE_SKILL.burst_beam_stellar[s3] * beam_tactics_mult);
            },
            C4Resonator => {
                builder.add_direct_stellarconduct_base_bonus("星超导伤害次数", stellarconduct_base - 1.0);
                builder.add_direct_stellarconduct_ratio("四命：棱晶谐振炮", 1.25);
            },
            C6Cluster => { builder.add_atk_ratio("六命：集束型冷凝射线（单段）", 1.0); },
            C6ClusterStellar => {
                builder.add_direct_stellarconduct_base_bonus("星超导伤害次数", stellarconduct_base - 1.0);
                builder.add_direct_stellarconduct_ratio("六命：集束型冷凝射线·星超导（单段）", 0.80);
            },
        }

        let skill_type = s.get_skill_type();
        let element = s.get_element();
        builder.damage(
            &context.attribute,
            &context.enemy,
            element,
            skill_type,
            context.character_common_data.level,
            fumo,
        )
    }

    fn new_effect<A: Attribute>(common_data: &CharacterCommonData, config: &CharacterConfig) -> Option<Box<dyn ChangeAttribute<A>>> {
        let (stellar_base_active, em_conversion_active, c1_team_stellar, c6_elevate_active) = match config {
            CharacterConfig::Sandrone { stellar_base_active, em_conversion_active, c1_team_stellar, c6_elevate_active }
                => (*stellar_base_active, *em_conversion_active, *c1_team_stellar, *c6_elevate_active),
            _ => (true, true, true, true),
        };

        let em_bonus_rate = if em_conversion_active { 0.08 } else { 0.0 };
        let stellar_base_bonus = if stellar_base_active { 1.0 } else { 0.0 };
        let c1_stellar_bonus = if common_data.constellation >= 1 && c1_team_stellar { 0.30 } else { 0.0 };
        let c6_elevate = if common_data.constellation >= 6 && c6_elevate_active { 0.20 } else { 0.0 };

        Some(Box::new(SandroneEffect {
            stellar_base_bonus,
            em_bonus_rate,
            c1_stellar_bonus,
            c6_elevate,
        }))
    }

    fn get_target_function_by_role(_role_index: usize, _team: &TeamQuantization, _c: &CharacterCommonData, _w: &WeaponCommonData) -> Box<dyn TargetFunction> {
        Box::new(crate::target_functions::target_functions::cryo::sandrone_default::SandroneDefaultTargetFunction)
    }
}
