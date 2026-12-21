use std::collections::HashMap;
use crate::attribute::{Attribute, AttributeName, ComplicatedAttributeGraph, AttributeCommon};
use crate::common::{DamageResult, Element, SkillType};
use crate::damage::damage_analysis::DamageAnalysis;
use crate::enemies::Enemy;
use crate::common::EntryType;
use crate::damage::damage_builder::{DamageBuilder};
use crate::damage::level_coefficient::LEVEL_MULTIPLIER;
use crate::damage::reaction::Reaction;
use crate::damage::SimpleDamageBuilder;

#[derive(Default)]
pub struct ComplicatedDamageBuilder {
    pub extra_critical_damage: EntryType,
    pub extra_critical_rate: EntryType,
    pub extra_bonus: EntryType,
    pub extra_damage: EntryType,
    pub extra_atk: EntryType,
    pub extra_def: EntryType,
    pub extra_hp: EntryType,
    pub extra_healing_bonus: EntryType,

    pub extra_enhance_melt: EntryType,
    pub extra_enhance_vaporize: EntryType,
    pub extra_enhance_direct_mooncrystallize: EntryType,
    pub extra_em: EntryType,

    pub extra_def_minus: EntryType,
    pub extra_def_penetration: EntryType,
    pub extra_res_minus: EntryType,
    pub extra_independent_multiplier: EntryType,

    pub ratio_atk: EntryType,
    pub ratio_def: EntryType,
    pub ratio_hp: EntryType,
    pub ratio_em: EntryType,

    // 直伤月感电倍率设置
    pub direct_moonelectro_ratio: EntryType,
    // 直伤月绽放倍率设置
    pub direct_moonbloom_ratio: EntryType,
    // 直伤月绽放额外提升：基于EM的百分比（从属性中读取）
    pub direct_moonbloom_extra_em_ratio: EntryType,
    // 直伤月结晶倍率设置
    pub direct_mooncrystallize_ratio: EntryType,
    // 直伤月结晶额外提升：基于EM的百分比
    pub direct_mooncrystallize_extra_em_ratio: EntryType,
    // 直伤月结晶额外提升：基于DEF的百分比
    pub direct_mooncrystallize_extra_def_ratio: EntryType,
    // 月结晶额外固定伤害（builder层级，应用于直伤和反应）
    pub extra_mooncrystallize_fixed: EntryType,
    // 直伤月结晶专属暴击伤害（builder层级，仅影响直伤月结晶）
    pub extra_direct_mooncrystallize_critical_damage: EntryType,
    // 直伤星超导倍率设置
    pub direct_stellarconduct_ratio: EntryType,
    pub extra_direct_stellarconduct_damage: EntryType,
    // 额外直伤星超导增伤
    pub extra_enhance_direct_stellarconduct: EntryType,
    // 直伤星超导专属暴击率（builder层级，仅影响当前直伤星超导）
    pub extra_critical_stellarconduct: EntryType,
    // 直伤星超导专属暴击伤害（builder层级，仅影响当前直伤星超导）
    pub extra_critical_damage_stellarconduct: EntryType,
    // 星超导基础倍率（hit数相关，默认1.0）
    pub direct_stellarconduct_base: f64,
    pub direct_stellarconduct_base_bonus: EntryType,
    // 直伤星扩散倍率设置
    pub direct_stellarswirl_ratio: EntryType,
    pub extra_direct_stellarswirl_damage: EntryType,
    // 额外直伤星扩散增伤
    pub extra_enhance_direct_stellarswirl: EntryType,
    // 直伤星扩散专属暴击伤害（builder层级，仅影响当前直伤星扩散）
    pub extra_critical_damage_stellarswirl: EntryType,
    // 星扩散基础倍率（默认1.0）
    pub direct_stellarswirl_base: f64,
    // 反应星扩散风涡系数（1~6）
    pub stellarswirl_vortex_coefficient: f64,
    pub stellarswirl_reaction_cryo_base_bonus: EntryType,
    // 草露数（默认1）
    pub grass_count: f64,
}

impl DamageBuilder for ComplicatedDamageBuilder {
    type Result = DamageAnalysis;
    type AttributeType = ComplicatedAttributeGraph;

    fn new() -> Self {
        let mut builder = ComplicatedDamageBuilder::default();
        builder.grass_count = 1.0;  // 默认草露数为1
        builder.direct_stellarconduct_base = 1.0;  // 默认星超导基础倍率为1
        builder.direct_stellarswirl_base = 1.0;  // 默认星扩散基础倍率为1
        builder.stellarswirl_vortex_coefficient = 1.0;
        builder
    }

    fn add_em_ratio(&mut self, key: &str, value: f64) {
        *self.ratio_em.0.entry(String::from(key)).or_insert(0.0) += value;
    }
    
    fn add_atk_ratio(&mut self, key: &str, value: f64) {
        *self.ratio_atk.0.entry(String::from(key)).or_insert(0.0) += value;
    }

    fn add_def_ratio(&mut self, key: &str, value: f64) {
        *self.ratio_def.0.entry(String::from(key)).or_insert(0.0) += value;
    }

    fn add_hp_ratio(&mut self, key: &str, value: f64) {
        *self.ratio_hp.0.entry(String::from(key)).or_insert(0.0) += value;
    }

    fn add_extra_em(&mut self, key: &str, value: f64) {
        *self.extra_em.0.entry(String::from(key)).or_insert(0.0) += value;
    }

    fn add_extra_atk(&mut self, key: &str, value: f64) {
        *self.extra_atk.0.entry(String::from(key)).or_insert(0.0) += value;
    }

    fn add_extra_def(&mut self, key: &str, value: f64) {
        *self.extra_def.0.entry(String::from(key)).or_insert(0.0) += value;
    }

    fn add_extra_hp(&mut self, key: &str, value: f64) {
        *self.extra_hp.0.entry(String::from(key)).or_insert(0.0) += value;
    }

    fn add_extra_damage(&mut self, key: &str, value: f64) {
        *self.extra_damage.0.entry(String::from(key)).or_insert(0.0) += value;
    }

    fn add_extra_critical(&mut self, key: &str, value: f64) {
        *self.extra_critical_rate.0.entry(String::from(key)).or_insert(0.0) += value;
    }

    fn add_extra_critical_damage(&mut self, key: &str, value: f64) {
        *self.extra_critical_damage.0.entry(String::from(key)).or_insert(0.0) += value;
    }

    fn add_extra_bonus(&mut self, key: &str, value: f64) {
        *self.extra_bonus.0.entry(String::from(key)).or_insert(0.0) += value;
    }

    fn add_extra_enhance_melt(&mut self, key: &str, value: f64) {
        *self.extra_enhance_melt.0.entry(String::from(key)).or_insert(0.0) += value;
    }

    fn add_extra_enhance_vaporize(&mut self, key: &str, value: f64) {
        *self.extra_enhance_vaporize.0.entry(String::from(key)).or_insert(0.0) += value;
    }

    fn add_extra_def_minus(&mut self, key: &str, value: f64) {
        *self.extra_def_minus.0.entry(String::from(key)).or_insert(0.0) += value;
    }

    fn add_extra_def_penetration(&mut self, key: &str, value: f64) {
        *self.extra_def_penetration.0.entry(String::from(key)).or_insert(0.0) += value;
    }

    fn add_extra_res_minus(&mut self, key: &str, value: f64) {
        *self.extra_res_minus.0.entry(String::from(key)).or_insert(0.0) += value;
    }

    fn add_extra_independent_multiplier(&mut self, key: &str, value: f64) {
        *self.extra_independent_multiplier.0.entry(String::from(key)).or_insert(0.0) += value;
    }

    fn add_direct_moonelectro_ratio(&mut self, key: &str, value: f64) {
        *self.direct_moonelectro_ratio.0.entry(String::from(key)).or_insert(0.0) += value;
    }

    fn add_direct_moonbloom_ratio(&mut self, key: &str, value: f64) {
        *self.direct_moonbloom_ratio.0.entry(String::from(key)).or_insert(0.0) += value;
    }

    fn add_direct_moonbloom_extra_em_ratio(&mut self, key: &str, value: f64) {
        *self.direct_moonbloom_extra_em_ratio.0.entry(String::from(key)).or_insert(0.0) += value;
    }

    fn add_direct_stellarconduct_ratio(&mut self, key: &str, value: f64) {
        *self.direct_stellarconduct_ratio.0.entry(String::from(key)).or_insert(0.0) += value;
    }

    fn add_extra_direct_stellarconduct_damage(&mut self, key: &str, value: f64) {
        *self.extra_direct_stellarconduct_damage.0.entry(String::from(key)).or_insert(0.0) += value;
    }

    fn add_extra_enhance_direct_stellarconduct(&mut self, key: &str, value: f64) {
        *self.extra_enhance_direct_stellarconduct.0.entry(String::from(key)).or_insert(0.0) += value;
    }

    fn add_extra_critical_stellarconduct(&mut self, key: &str, value: f64) {
        *self.extra_critical_stellarconduct.0.entry(String::from(key)).or_insert(0.0) += value;
    }

    fn add_extra_critical_damage_stellarconduct(&mut self, key: &str, value: f64) {
        *self.extra_critical_damage_stellarconduct.0.entry(String::from(key)).or_insert(0.0) += value;
    }

    fn set_direct_stellarconduct_base(&mut self, value: f64) {
        self.direct_stellarconduct_base = value;
    }

    fn add_direct_stellarconduct_base_bonus(&mut self, key: &str, value: f64) {
        *self.direct_stellarconduct_base_bonus.0.entry(String::from(key)).or_insert(0.0) += value;
    }

    fn add_direct_stellarswirl_ratio(&mut self, key: &str, value: f64) {
        *self.direct_stellarswirl_ratio.0.entry(String::from(key)).or_insert(0.0) += value;
    }

    fn add_extra_direct_stellarswirl_damage(&mut self, key: &str, value: f64) {
        *self.extra_direct_stellarswirl_damage.0.entry(String::from(key)).or_insert(0.0) += value;
    }

    fn add_extra_enhance_direct_stellarswirl(&mut self, key: &str, value: f64) {
        *self.extra_enhance_direct_stellarswirl.0.entry(String::from(key)).or_insert(0.0) += value;
    }

    fn add_extra_critical_damage_stellarswirl(&mut self, key: &str, value: f64) {
        *self.extra_critical_damage_stellarswirl.0.entry(String::from(key)).or_insert(0.0) += value;
    }

    fn set_direct_stellarswirl_base(&mut self, value: f64) {
        self.direct_stellarswirl_base = value;
    }

    fn set_stellarswirl_vortex_coefficient(&mut self, value: f64) {
        self.stellarswirl_vortex_coefficient = value.clamp(1.0, 6.0);
    }

    fn add_stellarswirl_reaction_cryo_base_bonus(&mut self, key: &str, value: f64) {
        *self.stellarswirl_reaction_cryo_base_bonus.0.entry(String::from(key)).or_insert(0.0) += value;
    }

    fn add_direct_mooncrystallize_ratio(&mut self, key: &str, value: f64) {
        *self.direct_mooncrystallize_ratio.0.entry(String::from(key)).or_insert(0.0) += value;
    }

    fn add_extra_enhance_direct_mooncrystallize(&mut self, key: &str, value: f64) {
        *self.extra_enhance_direct_mooncrystallize.0.entry(String::from(key)).or_insert(0.0) += value;
    }

    fn add_direct_mooncrystallize_extra_em_ratio(&mut self, key: &str, value: f64) {
        *self.direct_mooncrystallize_extra_em_ratio.0.entry(String::from(key)).or_insert(0.0) += value;
    }

    fn add_direct_mooncrystallize_extra_def_ratio(&mut self, key: &str, value: f64) {
        *self.direct_mooncrystallize_extra_def_ratio.0.entry(String::from(key)).or_insert(0.0) += value;
    }

    fn add_extra_mooncrystallize_fixed(&mut self, key: &str, value: f64) {
        *self.extra_mooncrystallize_fixed.0.entry(String::from(key)).or_insert(0.0) += value;
    }

    fn add_extra_direct_mooncrystallize_critical_damage(&mut self, key: &str, value: f64) {
        *self.extra_direct_mooncrystallize_critical_damage.0.entry(String::from(key)).or_insert(0.0) += value;
    }

    fn set_grass_count(&mut self, count: f64) {
        self.grass_count = count.clamp(1.0, 3.0);  // 限制在1-3之间
    }

    fn damage(
        &self,
        attribute:
        &Self::AttributeType,
        enemy: &Enemy,
        element: Element,
        skill: SkillType,
        character_level: usize,
        fumo: Option<Element>
    ) -> Self::Result {
        let element = if skill == SkillType::NormalAttack || skill == SkillType::ChargedAttack || skill.is_plunging() {
            if let Some(x) = fumo {
                x
            } else {
                element
            }
        } else {
            element
        };

        let atk_comp = self.get_atk_composition(attribute);
        let atk = atk_comp.sum();
        let atk_ratio_comp = self.get_atk_ratio_composition(attribute, element, skill);
        let atk_ratio = atk_ratio_comp.sum();

        let def_comp = self.get_def_composition(attribute);
        let def = def_comp.sum();
        let def_ratio_comp = self.get_def_ratio_composition(attribute, element, skill);
        let def_ratio = def_ratio_comp.sum();

        let hp_comp = self.get_hp_composition(attribute);
        let hp = hp_comp.sum();
        let hp_ratio_comp = self.get_hp_ratio_composition(attribute, element, skill);
        let hp_ratio = hp_ratio_comp.sum();

        let em_comp = self.get_em_composition(attribute);
        let em = em_comp.sum();
        let em_ratio_comp = self.get_em_ratio_composition(attribute, element, skill);
        let em_ratio = em_ratio_comp.sum();

        let mut extra_damage_comp = self.get_extra_damage_composition(attribute, element, skill);
        let plunging_extra_damage = match skill {
            SkillType::PlungingAttackOnGround => attribute.get_attribute_composition(AttributeName::ExtraDmgPlungingAttackLowHigh),
            _ => Default::default()
        };
        extra_damage_comp.merge(&plunging_extra_damage);
        let extra_damage = extra_damage_comp.sum();

        let independent_dmg_mul = 1.0 + attribute.get_value(AttributeName::IndependentDamageMultiplier);
        let base_damage = (atk * atk_ratio + def * def_ratio + hp * hp_ratio + em * em_ratio)
            * independent_dmg_mul
            + extra_damage;

        let bonus_comp = self.get_bonus_composition(attribute, element, skill);
        let bonus = bonus_comp.sum();

        let critical_comp = self.get_critical_composition(attribute, element, skill);
        let critical = critical_comp.sum().clamp(0.0, 1.0);

        let critical_damage_comp = self.get_critical_damage_composition(attribute, element, skill);
        let critical_damage = critical_damage_comp.sum();

        let def_minus_comp = self.get_def_minus_composition(attribute);
        let def_minus = def_minus_comp.sum();
        let def_penetration_comp = self.get_def_penetration_composition(attribute);
        let def_penetration = def_penetration_comp.sum();
        let res_minus_comp = self.get_res_minus_composition(attribute, element);
        let res_minus = res_minus_comp.sum();
        let independent_multiplier_comp = self.extra_independent_multiplier.clone();
        let independent_multiplier = 1.0 + independent_multiplier_comp.sum();
        let defensive_ratio = enemy.get_defensive_ratio(character_level, def_minus, def_penetration);
        let resistance_ratio = enemy.get_resistance_ratio(element, res_minus);

        let melt_enhance_comp = self.get_enhance_melt_composition(attribute);
        let melt_enhance = melt_enhance_comp.sum();
        let vaporize_enhance_comp = self.get_enhance_vaporize_composition(attribute);
        let vaporize_enhance = vaporize_enhance_comp.sum();
        let spread_enhance_comp = self.get_enhance_spread_composition(attribute);
        let spread_enhance = spread_enhance_comp.sum();
        let aggravate_enhance_comp = self.get_enhance_aggravate_composition(attribute);
        let aggravate_enhance = aggravate_enhance_comp.sum();
        let enhance_moon_reaction_comp = self.get_enhance_moon_reaction_composition(attribute);
        let enhance_moon_reaction = enhance_moon_reaction_comp.sum();
        let moonelectro_enhance_comp = self.get_enhance_moonelectro_composition(attribute);
        let moonelectro_enhance = moonelectro_enhance_comp.sum();
        let moonelectro_base_enhance_comp = self.get_enhance_moonelectro_base_composition(attribute);
        let moonelectro_base_enhance = moonelectro_base_enhance_comp.sum();
        let direct_moonelectro_enhance_comp = self.get_enhance_direct_moonelectro_composition(attribute);
        let direct_moonelectro_enhance = direct_moonelectro_enhance_comp.sum();
        let moonbloom_enhance_comp = self.get_enhance_moonbloom_composition(attribute);
        let moonbloom_enhance = moonbloom_enhance_comp.sum();
        let moonbloom_base_enhance_comp = self.get_enhance_moonbloom_base_composition(attribute);
        let moonbloom_base_enhance = moonbloom_base_enhance_comp.sum();
        let moonbloom_veil_enhance_comp = self.get_enhance_moonbloom_veil_composition(attribute);
        let moonbloom_veil_enhance = moonbloom_veil_enhance_comp.sum();
        let direct_moonbloom_enhance_comp = self.get_enhance_direct_moonbloom_composition(attribute);
        let direct_moonbloom_enhance = direct_moonbloom_enhance_comp.sum();
        let mooncrystallize_enhance_comp = self.get_enhance_mooncrystallize_composition(attribute);
        let mooncrystallize_enhance = mooncrystallize_enhance_comp.sum();
        let mooncrystallize_base_enhance_comp = self.get_enhance_mooncrystallize_base_composition(attribute);
        let mooncrystallize_base_enhance = mooncrystallize_base_enhance_comp.sum();

        let elevate_moonelectro_comp = self.get_elevate_moonelectro_composition(attribute);
        let elevate_moonelectro = elevate_moonelectro_comp.sum();
        let elevate_moonbloom_comp = self.get_elevate_moonbloom_composition(attribute);
        let elevate_moonbloom = elevate_moonbloom_comp.sum();
        let elevate_mooncrystallize_comp = self.get_elevate_mooncrystallize_composition(attribute);
        let elevate_mooncrystallize = elevate_mooncrystallize_comp.sum();
        let elevate_moon_reaction_comp = self.get_elevate_moon_reaction_composition(attribute);
        let elevate_moon_reaction = elevate_moon_reaction_comp.sum();

        let stellarconduct_enhance_comp = self.get_enhance_stellarconduct_composition(attribute);
        let stellarconduct_enhance = stellarconduct_enhance_comp.sum();
        let direct_stellarconduct_enhance_comp = self.get_enhance_direct_stellarconduct_composition(attribute);
        let stellarconduct_base_enhance_comp = self.get_enhance_stellarconduct_base_composition(attribute);
        let stellarconduct_base_enhance = stellarconduct_base_enhance_comp.sum();
        let elevate_stellarconduct_comp = self.get_elevate_stellarconduct_composition(attribute);
        let elevate_stellarconduct = elevate_stellarconduct_comp.sum();

        let stellarswirl_enhance_comp = self.get_enhance_stellarswirl_composition(attribute);
        let stellarswirl_enhance = stellarswirl_enhance_comp.sum();
        let direct_stellarswirl_enhance_comp = self.get_enhance_direct_stellarswirl_composition(attribute);
        let stellarswirl_base_enhance_comp = self.get_enhance_stellarswirl_base_composition(attribute);
        let stellarswirl_base_enhance = stellarswirl_base_enhance_comp.sum();
        let elevate_stellarswirl_comp = self.get_elevate_stellarswirl_composition(attribute);
        let elevate_stellarswirl = elevate_stellarswirl_comp.sum();
        let elevate_stellar_glimmer_reaction_comp = self.get_elevate_stellar_glimmer_reaction_composition(attribute);
        let elevate_stellar_glimmer_reaction = elevate_stellar_glimmer_reaction_comp.sum();
        let stellar_glimmer_reaction_damage_multiplier_comp =
            attribute.get_attribute_composition(AttributeName::StellarGlimmerReactionDamageMultiplier);
        let stellar_glimmer_reaction_damage_multiplier =
            1.0 + stellar_glimmer_reaction_damage_multiplier_comp.sum();

        // 月曜反应-造成原本伤害%
        let moon_reaction_dmg_mul = 1.0 + attribute.get_value(AttributeName::MoonReactionDamageMultiplier);

        let melt_ratio = if element == Element::Pyro { 2.0 } else { 1.5 };
        let vaporize_ratio = if element == Element::Hydro { 2.0 } else { 1.5 };

        let damage_normal = DamageResult {
            expectation: base_damage * (1.0 + bonus) * (1.0 + critical * critical_damage),
            critical: base_damage * (1.0 + bonus) * (1.0 + critical_damage),
            non_critical: base_damage * (1.0 + bonus),
            is_heal: false,
            is_shield: false
        } * (defensive_ratio * resistance_ratio * independent_multiplier);

        let damage_melt = if element == Element::Pyro || element == Element::Cryo {
            Some(damage_normal * melt_ratio * (1.0 + melt_enhance))
        } else {
            None
        };
        let damage_vaporize = if element == Element::Pyro || element == Element::Hydro {
            Some(damage_normal * vaporize_ratio * (1.0 + vaporize_enhance))
        } else {
            None
        };

        let damage_spread = if element != Element::Dendro {
            None
        } else {
            let spread_base_damage = {
                let reaction_ratio = 1.25;
                base_damage + LEVEL_MULTIPLIER[character_level - 1] * reaction_ratio * (1.0 + spread_enhance)
            };

            let dmg = DamageResult {
                critical: spread_base_damage * (1.0 + bonus) * (1.0 + critical_damage),
                non_critical: spread_base_damage * (1.0 + bonus),
                expectation: spread_base_damage * (1.0 + bonus) * (1.0 + critical_damage * critical),
                is_heal: false,
                is_shield: false
            } * (defensive_ratio * resistance_ratio * independent_multiplier);
            Some(dmg)
        };

        let damage_aggravate = if element != Element::Electro {
            None
        } else {
            let aggravate_base_damage = {
                let reaction_ratio = 1.15;
                base_damage + LEVEL_MULTIPLIER[character_level - 1] * reaction_ratio * (1.0 + aggravate_enhance)
            };

            let dmg = DamageResult {
                critical: aggravate_base_damage * (1.0 + bonus) * (1.0 + critical_damage),
                non_critical: aggravate_base_damage * (1.0 + bonus),
                expectation: aggravate_base_damage * (1.0 + bonus) * (1.0 + critical_damage * critical),
                is_heal: false,
                is_shield: false
            } * (defensive_ratio * resistance_ratio * independent_multiplier);
            Some(dmg)
        };

        // 反应星扩散
        // 本结果表示当前角色按自身属性贡献的未加权反应伤害；队伍伤害排序与 3/5、3/10、1/20、1/20 权重由队伍目标函数处理。
        let vortex = self.stellarswirl_vortex_coefficient.clamp(1.0, 6.0);
        let stellar_swirl_base_bonus = attribute.get_value(AttributeName::StellarSwirlBaseMultiplier);
        let stellarswirl_reaction_cryo_base = 2.0
            + if vortex > 2.0 { 1.0 } else { 0.0 };
        let stellarswirl_reaction_cryo_base_multiplier = stellarswirl_reaction_cryo_base
            + self.stellarswirl_reaction_cryo_base_bonus.sum()
            + stellar_swirl_base_bonus;
        let stellarswirl_reaction_anemo_base_multiplier = 0.75 + stellar_swirl_base_bonus;

        let (damage_stellarswirl_anemo, damage_stellarswirl_cryo) = if element == Element::Anemo || element == Element::Cryo {
            let ss_crit_rate = attribute.get_value(AttributeName::CriticalStellarSwirl);
            let ss_crit_dmg = attribute.get_value(AttributeName::CriticalDamageStellarSwirl);
            let ss_extra_damage = attribute.get_value(AttributeName::StellarSwirlExtraFixedDmg);
            let total_crit_rate = (critical + ss_crit_rate).min(1.0);
            let total_crit_dmg = critical_damage + ss_crit_dmg + self.extra_critical_damage_stellarswirl.sum();

            let make_damage = |base_multiplier: f64, reaction_element: Element| {
                let base_damage = LEVEL_MULTIPLIER[character_level - 1]
                    * base_multiplier
                    * (1.0 + stellarswirl_base_enhance)
                    * (1.0 + stellarswirl_enhance)
                    * stellar_glimmer_reaction_damage_multiplier
                    + ss_extra_damage;
                let reaction_res_minus = self.extra_res_minus.sum()
                    + attribute.get_enemy_res_minus(reaction_element, skill);
                let resistance = enemy.get_resistance_ratio(reaction_element, reaction_res_minus);
                DamageResult {
                    critical: base_damage * (1.0 + total_crit_dmg),
                    non_critical: base_damage,
                    expectation: base_damage * (1.0 + total_crit_rate * total_crit_dmg),
                    is_heal: false,
                    is_shield: false,
                } * resistance * (1.0 + elevate_stellarswirl + elevate_stellar_glimmer_reaction)
            };

            (Some(make_damage(stellarswirl_reaction_anemo_base_multiplier, Element::Anemo)), Some(make_damage(stellarswirl_reaction_cryo_base_multiplier, Element::Cryo)))
        } else {
            (None, None)
        };

        // 月感电反应：基于等级的反应伤害，无视防御，可以暴击，只受月感电专属增伤影响
        let damage_moonelectro = if element == Element::Electro || element == Element::Hydro {
            let base_multiplier = 1.8; // 月感电基础倍率
            // 叠加通用月曜反应增伤
            let enhance_moon_reaction_comp = self.get_enhance_moon_reaction_composition(attribute);
            let enhance_moon_reaction = enhance_moon_reaction_comp.sum();
            // 应用基础伤害提升（被动天赋：月兆祝赐·象拟中继）
            let enhanced_base_multiplier = base_multiplier * (1.0 + moonelectro_base_enhance);
            
            let moonelectro_base_damage = LEVEL_MULTIPLIER[character_level - 1] * enhanced_base_multiplier * (1.0 + moonelectro_enhance + enhance_moon_reaction) * moon_reaction_dmg_mul;

            // 月感电同时受益于通用月曜反应暴击
            let moon_reaction_crit_rate = attribute.get_value(AttributeName::CriticalMoonReaction);
            let moon_reaction_crit_dmg = attribute.get_value(AttributeName::CriticalDamageMoonReaction);

            let total_crit_rate = (critical + moon_reaction_crit_rate).min(1.0);
            let total_crit_dmg = critical_damage + moon_reaction_crit_dmg;

            // 月感电使用雷元素抗性
            let moonelectro_resistance_ratio = enemy.get_resistance_ratio(Element::Electro, res_minus);

            let dmg = DamageResult {
                critical: moonelectro_base_damage * (1.0 + total_crit_dmg),
                non_critical: moonelectro_base_damage,
                expectation: moonelectro_base_damage * (1.0 + total_crit_rate * total_crit_dmg),
                is_heal: false,
                is_shield: false
            } * moonelectro_resistance_ratio * (1.0 + elevate_moonelectro + elevate_moon_reaction); // 只应用雷元素抗性系数，无视防御，不受普通增伤影响，最后应用月感电及通用月曜反应擢升效果
            Some(dmg)
        } else {
            None
        };

        // 直伤月感电：无视防御力，不受益于常规增伤/减伤，但受益于元素精通，且有额外系数3×
        // 公式：直伤月感电 = 3 × 基础数值 × (1+基础提升%) × (1+精通加成+月感电增伤%) × 抗性系数 × 暴击区 × (1+擢升%)
        let damage_direct_moonelectro = {
            let total_ratio = self.direct_moonelectro_ratio.sum();
            if total_ratio > 0.0 {
                let atk_value = atk_comp.sum();
                let def_value = def_comp.sum();
                let hp_value = hp_comp.sum();
                let em_value = em_comp.sum();

                let multiplier_3x = 3.0; // 额外系数3×

                // 基础数值计算：如果有显式指定的攻击力/生命值等倍率，则优先使用（适配哥伦比娅等HP缩放角色）
                let stat_base = self.ratio_atk.sum() * atk_value + self.ratio_def.sum() * def_value + self.ratio_hp.sum() * hp_value + self.ratio_em.sum() * em_value;
                let final_stat_base = if stat_base > 0.0 { stat_base } else { total_ratio * atk_value };

                // 应用基础伤害提升（如果有的话）
                let enhanced_base = final_stat_base * (1.0 + moonelectro_base_enhance);

                // 叠加通用月曜反应增伤
                let enhance_moon_reaction_comp = self.get_enhance_moon_reaction_composition(attribute);
                let enhance_moon_reaction = enhance_moon_reaction_comp.sum();

                // 直伤月感电基础伤害 = 3 × 基础数值 × (1+基础提升%) × (1 + 月感电增伤% + 通用月曜反应增伤%) × 月曜造成原本伤害%
                // direct_moonelectro_enhance 已经包含了精通加成
                let direct_moonelectro_base_damage = multiplier_3x * enhanced_base * (1.0 + direct_moonelectro_enhance + enhance_moon_reaction) * moon_reaction_dmg_mul;

                let extra_fixed_damage_comp = self.get_moonelectro_extra_fixed_composition(attribute);
                let extra_fixed_damage = extra_fixed_damage_comp.sum();

                let final_damage = direct_moonelectro_base_damage + extra_fixed_damage;

                // 通用月曜反应暴击
                let moon_reaction_crit_rate = attribute.get_value(AttributeName::CriticalMoonReaction);
                let moon_reaction_crit_dmg = attribute.get_value(AttributeName::CriticalDamageMoonReaction);

                let total_crit_rate = (critical + moon_reaction_crit_rate).min(1.0);
                let total_crit_dmg = critical_damage + moon_reaction_crit_dmg;

                // 直伤月感电使用雷元素抗性
                let direct_moonelectro_resistance_ratio = enemy.get_resistance_ratio(Element::Electro, res_minus);

                let dmg = DamageResult {
                    critical: final_damage * (1.0 + total_crit_dmg),
                    non_critical: final_damage,
                    expectation: final_damage * (1.0 + total_crit_rate * total_crit_dmg),
                    is_heal: false,
                    is_shield: false
                } * direct_moonelectro_resistance_ratio * (1.0 + elevate_moonelectro + elevate_moon_reaction); // 只应用雷元素抗性系数，无视防御，不受普通增伤影响，最后应用月感电及通用月曜反应擢升效果
                Some(dmg)
            } else {
                None
            }
        };

        // 直伤月绽放：基于元素精通的直接伤害，无视防御力，不受益于常规增伤/减伤，但受益于元素精通
        // 公式：直伤月绽放 = [(精通×技能倍率×草露数+基础伤害提升)×(1+基础提升%)×(1+总反应提升%)+额外提升]×抗性区×(1+暴伤)×(1+擢升%)
        // 暴击系统：使用角色暴击 + 月绽放专属暴击（叠加）
        let damage_direct_moonbloom = {
            let total_ratio = self.direct_moonbloom_ratio.sum();
            if total_ratio > 0.0 {
                let em_value = em_comp.sum();

                // direct_moonbloom_enhance 包含了: (б×元素精通)/(元素精通+2000) + 月绽放增伤%
                // 还需要添加通用月曜反应增伤
                let enhance_moon_reaction_comp = self.get_enhance_moon_reaction_composition(attribute);
                let enhance_moon_reaction = enhance_moon_reaction_comp.sum();
                
                // 反应提升 = direct_moonbloom_enhance + 月曜反应增伤%
                let reaction_enhance = direct_moonbloom_enhance + enhance_moon_reaction;
                
                // 基础伤害提升（一命等固定加成，在乘法区之前）
                let base_damage_bonus = attribute.get_value(AttributeName::MoonbloomExtraDmg);
                
                // 伪秘之帷增伤（独立乘区）
                let veil_enhance = attribute.get_value(AttributeName::EnhanceMoonbloomVeil);
                
                // 基础数值计算：如果有显式指定的攻击力/生命值等倍率，则优先使用（适配哥伦比娅等HP缩放角色）
                let atk_value = atk_comp.sum();
                let def_value = def_comp.sum();
                let hp_value = hp_comp.sum();
                let stat_base = self.ratio_atk.sum() * atk_value + self.ratio_def.sum() * def_value + self.ratio_hp.sum() * hp_value + self.ratio_em.sum() * em_value;
                let final_stat_base = if stat_base > 0.0 { stat_base } else { total_ratio * em_value };

                // 直伤基础 = (计算所得基础 × 草露数 + 基础伤害提升) × (1+基础提升%) × (1+反应提升%) × (1+伪秘之帷%) × 月曜造成原本伤害%
                let direct_moonbloom_base = (final_stat_base * self.grass_count + base_damage_bonus) * 
                    (1.0 + moonbloom_base_enhance) * (1.0 + reaction_enhance) * (1.0 + veil_enhance) * moon_reaction_dmg_mul;
                
                // 额外提升：基于元素精通的百分比（如菈乌玛苍色祷歌提供的 EM × 倍率）
                let extra_em_ratio = attribute.get_value(AttributeName::ExtraDmgMoonbloomRatioEM);
                let extra_em_damage = em_value * extra_em_ratio;
                
                // 额外固定伤害（如菈乌玛苍色祷歌：基于菈乌玛EM计算的固定值）
                let extra_fixed_damage = attribute.get_value(AttributeName::MoonbloomExtraFixedDmg);
                
                // 最终直伤 = 直伤基础 + EM倍率额外伤害 + 固定额外伤害
                let direct_moonbloom_damage = direct_moonbloom_base + extra_em_damage + extra_fixed_damage;

                // 通用月曜反应暴击
                let moon_reaction_crit_rate = attribute.get_value(AttributeName::CriticalMoonReaction);
                let moon_reaction_crit_dmg = attribute.get_value(AttributeName::CriticalDamageMoonReaction);

                // 月绽放专属暴击属性（可与角色暴击叠加）
                let moonbloom_crit_rate = attribute.get_value(AttributeName::CriticalMoonbloom);
                let moonbloom_crit_dmg = attribute.get_value(AttributeName::CriticalDamageMoonbloom);
                
                // 总暴击率 = 角色暴击率 + 通用月曜反应暴击率 + 月绽放专属暴击率
                let total_crit_rate = (critical + moon_reaction_crit_rate + moonbloom_crit_rate).min(1.0);
                // 总暴击伤害 = 角色暴击伤害 + 通用月曜反应暴击伤害 + 月绽放专属暴击伤害
                let total_crit_dmg = critical_damage + moon_reaction_crit_dmg + moonbloom_crit_dmg;

                // 直伤月绽放使用草元素抗性
                let direct_moonbloom_resistance_ratio = enemy.get_resistance_ratio(Element::Dendro, res_minus);

                let dmg = DamageResult {
                    critical: direct_moonbloom_damage * (1.0 + total_crit_dmg),
                    non_critical: direct_moonbloom_damage,
                    expectation: direct_moonbloom_damage * (1.0 + total_crit_rate * total_crit_dmg),
                    is_heal: false,
                    is_shield: false
                } * direct_moonbloom_resistance_ratio * (1.0 + elevate_moonbloom + elevate_moon_reaction); // 只应用草元素抗性系数，无视防御，不受普通增伤影响，最后应用月绽放及通用月曜反应擢升效果
                Some(dmg)
            } else {
                None
            }
        };

        // 月结晶反应：基于等级的转化反应伤害，无视防御，可以暴击，受月结晶专属增伤影响
        let damage_mooncrystallize = if element == Element::Geo {
            let base_multiplier = 0.96; // 月结晶基础倍率
            
            let mooncrystallize_base_damage = LEVEL_MULTIPLIER[character_level - 1] * base_multiplier * (1.0 + mooncrystallize_base_enhance) * (1.0 + mooncrystallize_enhance + enhance_moon_reaction) * moon_reaction_dmg_mul;

            // 固定额外伤害
            let extra_fixed_damage_comp = self.get_mooncrystallize_extra_fixed_composition(attribute);
            let extra_fixed_damage = extra_fixed_damage_comp.sum();

            // builder层级额外固定伤害
            let builder_extra_fixed = self.extra_mooncrystallize_fixed.sum();

            // 最终伤害 = 反应基础伤害 + 固定额外伤害 + builder层级额外固定伤害
            let final_damage = mooncrystallize_base_damage + extra_fixed_damage + builder_extra_fixed;

            // 月结晶同时受益于通用月曜反应暴击 + 月结晶专属暴击
            let moon_reaction_crit_rate = attribute.get_value(AttributeName::CriticalMoonReaction);
            let moon_reaction_crit_dmg = attribute.get_value(AttributeName::CriticalDamageMoonReaction);
            let mc_crit_rate = attribute.get_value(AttributeName::CriticalMoonCrystallize);
            let mc_crit_dmg = attribute.get_value(AttributeName::CriticalDamageMoonCrystallize);

            let total_crit_rate = (critical + moon_reaction_crit_rate + mc_crit_rate).min(1.0);
            let total_crit_dmg = critical_damage + moon_reaction_crit_dmg + mc_crit_dmg;

            // 月结晶只使用岩元素抗性
            let resistance_ratio = enemy.get_resistance_ratio(Element::Geo, res_minus);

            let dmg = DamageResult {
                critical: final_damage * (1.0 + total_crit_dmg),
                non_critical: final_damage,
                expectation: final_damage * (1.0 + total_crit_rate * total_crit_dmg),
                is_heal: false,
                is_shield: false
            } * resistance_ratio * (1.0 + elevate_mooncrystallize + elevate_moon_reaction);
            Some(dmg)
        } else {
            None
        };

        // 直伤月结晶：基于攻击力的直接伤害，无视防御力，不受益于常规增伤/减伤，但受益于元素精通，且有额外系数1.6×
        // 公式：直伤月结晶 = [(1.6 * ATK * 倍率 + 基础伤害提升) * (1+基础提升%) * (1+精通加成+月结晶增伤%+月曜反应增伤%) + 额外提升 + 固定额外伤害] * 抗性区 * 暴击区 * (1+擢升)
        let damage_direct_mooncrystallize = {
            let total_ratio = self.direct_mooncrystallize_ratio.sum();
            if total_ratio > 0.0 {
                let multiplier_1_6x = 1.6;

                // 叠加通用月曜反应增伤
                let enhance_moon_reaction_comp = self.get_enhance_moon_reaction_composition(attribute);
                let enhance_moon_reaction = enhance_moon_reaction_comp.sum();

                // 基础伤害提升（在乘法区之前）
                let mooncrystallize_base_damage_bonus_comp = self.get_mooncrystallize_base_damage_composition(attribute);
                let mooncrystallize_base_damage_bonus = mooncrystallize_base_damage_bonus_comp.sum();

                let mooncrystallize_enhance_comp = self.get_enhance_direct_mooncrystallize_composition(attribute);
                let mooncrystallize_enhance = mooncrystallize_enhance_comp.sum();

                // 基础数值计算：如果有显式指定的攻击力/生命值等倍率，则优先使用
                let atk_value = atk_comp.sum();
                let def_value = def_comp.sum();
                let hp_value = hp_comp.sum();
                let em_value = em_comp.sum();
                let stat_base = self.ratio_atk.sum() * atk_value + self.ratio_def.sum() * def_value + self.ratio_hp.sum() * hp_value + self.ratio_em.sum() * em_value;
                let final_stat_base = if stat_base > 0.0 { stat_base } else { total_ratio * atk_value };

                // 直伤月结晶基础 = (1.6 * 基础数值 + 基础伤害提升) * (1+基础提升%) * (1+精通加成+月结晶增伤%+月曜反应增伤%) * 月曜造成原本伤害%
                // mooncrystallize_enhance 已经包含了精通加成 (6*EM)/(EM+2000)
                let direct_mooncrystallize_base = (multiplier_1_6x * final_stat_base + mooncrystallize_base_damage_bonus) * 
                    (1.0 + mooncrystallize_base_enhance) * (1.0 + mooncrystallize_enhance + enhance_moon_reaction) * moon_reaction_dmg_mul;

                // 额外提升：基于元素精通的百分比（如 EM × 倍率）
                let extra_em_ratio_comp = self.get_mooncrystallize_extra_em_ratio_composition(attribute);
                let extra_em_ratio = extra_em_ratio_comp.sum();
                let extra_em_damage = em_value * extra_em_ratio;

                // 额外提升：基于防御力的百分比（如 DEF × 倍率）
                let extra_def_ratio_comp = self.get_mooncrystallize_extra_def_ratio_composition(attribute);
                let extra_def_ratio = extra_def_ratio_comp.sum();
                let extra_def_damage = def_value * extra_def_ratio;

                // 额外固定伤害
                let extra_fixed_damage_comp = self.get_mooncrystallize_extra_fixed_composition(attribute);
                let extra_fixed_damage = extra_fixed_damage_comp.sum();

                // builder层级额外固定伤害
                let builder_extra_fixed = self.extra_mooncrystallize_fixed.sum();

                // 最终直伤 = 直伤基础 + EM倍率额外伤害 + DEF倍率额外伤害 + 固定额外伤害 + builder层级额外固定伤害
                let final_damage = direct_mooncrystallize_base + extra_em_damage + extra_def_damage + extra_fixed_damage + builder_extra_fixed;

                // 通用月曜反应暴击 + 月结晶专属暴击
                let moon_reaction_crit_rate = attribute.get_value(AttributeName::CriticalMoonReaction);
                let moon_reaction_crit_dmg = attribute.get_value(AttributeName::CriticalDamageMoonReaction);
                let mc_crit_rate = attribute.get_value(AttributeName::CriticalMoonCrystallize);
                let mc_crit_dmg = attribute.get_value(AttributeName::CriticalDamageMoonCrystallize);

                let total_crit_rate = (critical + moon_reaction_crit_rate + mc_crit_rate).min(1.0);
                let total_crit_dmg = critical_damage + moon_reaction_crit_dmg + mc_crit_dmg + self.extra_direct_mooncrystallize_critical_damage.sum();

                let resistance_ratio = enemy.get_resistance_ratio(Element::Geo, res_minus);

                let dmg = DamageResult {
                    critical: final_damage * (1.0 + total_crit_dmg),
                    non_critical: final_damage,
                    expectation: final_damage * (1.0 + total_crit_rate * total_crit_dmg),
                    is_heal: false,
                    is_shield: false
                } * resistance_ratio * (1.0 + elevate_mooncrystallize + elevate_moon_reaction);
                Some(dmg)
            } else {
                None
            }
        };

        // 直伤星超导（星超导反应）：无视防御，受益于元素精通，使用专属增伤/暴击/擢升属性。
        // direct_stellarconduct_enhance_comp 已包含精通加成、星超导增伤及星烁反应通用增伤。
        // 公式：[(星超导基础倍率 × 基础数值 + 基础额外伤害) × (1+基础提升%) ×
        //        (1+精通加成+星超导增伤+星烁反应增伤) ×
        //        (1+星烁反应-造成原本伤害%) + 固定额外伤害] × 抗性区 × 暴击区 × (1+擢升%)
        // 伤害元素：雷元素技能用雷抗，否则用冰抗（默认冰）
        let damage_direct_stellarconduct = {
            let total_ratio = self.direct_stellarconduct_ratio.sum();
            if total_ratio > 0.0 {
                let atk_value = atk_comp.sum();
                let def_value = def_comp.sum();
                let hp_value = hp_comp.sum();
                let em_value = em_comp.sum();

                // 基础数值计算：如有显式指定的倍率则优先使用，否则退回攻击力缩放
                let stat_base = self.ratio_atk.sum() * atk_value + self.ratio_def.sum() * def_value + self.ratio_hp.sum() * hp_value + self.ratio_em.sum() * em_value;
                let final_stat_base = if stat_base > 0.0 { stat_base } else { total_ratio * atk_value };

                // direct_stellarconduct_enhance_comp 已包含精通加成、星超导增伤和星烁反应通用增伤
                let stellarconduct_base_multiplier = self.direct_stellarconduct_base
                    + self.direct_stellarconduct_base_bonus.sum()
                    + attribute.get_value(AttributeName::StellarConductBaseMultiplier);
                let direct_stellarconduct_base_damage = (stellarconduct_base_multiplier
                    * final_stat_base
                    + self.extra_direct_stellarconduct_damage.sum())
                    * (1.0 + stellarconduct_base_enhance) * (1.0 + direct_stellarconduct_enhance_comp.sum())
                    * stellar_glimmer_reaction_damage_multiplier;

                let extra_fixed_damage = self.get_stellarconduct_extra_fixed_composition(attribute).sum();
                let final_damage = direct_stellarconduct_base_damage + extra_fixed_damage;

                // 星超导专属暴击
                let sc_crit_rate = attribute.get_value(AttributeName::CriticalStellarConduct);
                let sc_crit_dmg = attribute.get_value(AttributeName::CriticalDamageStellarConduct);
                let total_crit_rate = (critical + sc_crit_rate + self.extra_critical_stellarconduct.sum()).min(1.0);
                let total_crit_dmg = critical_damage + sc_crit_dmg + self.extra_critical_damage_stellarconduct.sum();

                // 伤害元素：雷元素技能用雷抗，否则用冰抗
                let sc_element = if element == Element::Electro { Element::Electro } else { Element::Cryo };
                let sc_resistance_ratio = enemy.get_resistance_ratio(sc_element, res_minus);

                let dmg = DamageResult {
                    critical: final_damage * (1.0 + total_crit_dmg),
                    non_critical: final_damage,
                    expectation: final_damage * (1.0 + total_crit_rate * total_crit_dmg),
                    is_heal: false,
                    is_shield: false
                } * sc_resistance_ratio * (1.0 + elevate_stellarconduct + elevate_stellar_glimmer_reaction);
                Some(dmg)
            } else {
                None
            }
        };

        // 直伤星扩散：无视防御，受益于元素精通，使用专属增伤/暴击/擢升属性；不包含反应星扩散·风或反应星扩散·冰。
        // direct_stellarswirl_enhance_comp 已包含精通加成、星扩散增伤及星烁反应通用增伤。
        // 公式：[(星扩散基础倍率 × 基础数值 + 基础额外伤害) × (1+基础提升%) ×
        //        (1+精通加成+星扩散增伤+星烁反应增伤) ×
        //        (1+星烁反应-造成原本伤害%) + 固定额外伤害] × 抗性区 × 暴击区 × (1+擢升%)
        // 伤害元素：暂沿用造成该直伤的技能元素；反应星扩散的风伤与冰伤需由独立分支计算
        let damage_direct_stellarswirl = {
            let total_ratio = self.direct_stellarswirl_ratio.sum();
            if total_ratio > 0.0 {
                let atk_value = atk_comp.sum();
                let def_value = def_comp.sum();
                let hp_value = hp_comp.sum();
                let em_value = em_comp.sum();

                // 基础数值计算：如有显式指定的倍率则优先使用，否则退回攻击力缩放
                let stat_base = self.ratio_atk.sum() * atk_value + self.ratio_def.sum() * def_value + self.ratio_hp.sum() * hp_value + self.ratio_em.sum() * em_value;
                let final_stat_base = if stat_base > 0.0 { stat_base } else { total_ratio * atk_value };

                // stellarswirl_enhance 已包含精通加成 (6×EM)/(EM+2000)
                let direct_stellarswirl_base = self.direct_stellarswirl_base
                    + attribute.get_value(AttributeName::StellarSwirlBaseMultiplier);
                let direct_stellarswirl_base_damage = (direct_stellarswirl_base
                    * final_stat_base
                    + self.extra_direct_stellarswirl_damage.sum())
                    * (1.0 + stellarswirl_base_enhance) * (1.0 + direct_stellarswirl_enhance_comp.sum())
                    * stellar_glimmer_reaction_damage_multiplier;

                let extra_fixed_damage = self.get_stellarswirl_extra_fixed_composition(attribute).sum();
                let final_damage = direct_stellarswirl_base_damage + extra_fixed_damage;

                // 星扩散专属暴击
                let ss_crit_rate = attribute.get_value(AttributeName::CriticalStellarSwirl);
                let ss_crit_dmg = attribute.get_value(AttributeName::CriticalDamageStellarSwirl);
                let total_crit_rate = (critical + ss_crit_rate).min(1.0);
                let total_crit_dmg = critical_damage + ss_crit_dmg + self.extra_critical_damage_stellarswirl.sum();

                // 伤害元素：沿用触发技能自身的元素属性
                let ss_resistance_ratio = enemy.get_resistance_ratio(element, res_minus);

                let dmg = DamageResult {
                    critical: final_damage * (1.0 + total_crit_dmg),
                    non_critical: final_damage,
                    expectation: final_damage * (1.0 + total_crit_rate * total_crit_dmg),
                    is_heal: false,
                    is_shield: false
                } * ss_resistance_ratio * (1.0 + elevate_stellarswirl + elevate_stellar_glimmer_reaction);
                Some(dmg)
            } else {
                None
            }
        };

        DamageAnalysis {
            atk: atk_comp.0,
            atk_ratio: atk_ratio_comp.0,
            hp: hp_comp.0,
            hp_ratio: hp_ratio_comp.0,
            def: def_comp.0,
            def_ratio: def_ratio_comp.0,
            em: em_comp.0,
            em_ratio: em_ratio_comp.0,
            extra_damage: extra_damage_comp.0,
            bonus: bonus_comp.0,
            critical: critical_comp.0,
            critical_damage: critical_damage_comp.0,
            spread_compose: spread_enhance_comp.0,
            aggravate_compose: aggravate_enhance_comp.0,
            moonelectro_compose: moonelectro_enhance_comp.0,
            moonelectro_base_compose: moonelectro_base_enhance_comp.0,
            direct_moonelectro_compose: direct_moonelectro_enhance_comp.0,
            direct_moonelectro_ratio: self.direct_moonelectro_ratio.0.clone(),
            direct_moonelectro_extra_fixed: self.get_moonelectro_extra_fixed_composition(attribute).0,
            direct_stellarconduct_compose: direct_stellarconduct_enhance_comp.0,
            direct_stellarconduct_base_compose: stellarconduct_base_enhance_comp.0,
            direct_stellarconduct_base_multiplier: self.direct_stellarconduct_base
                + self.direct_stellarconduct_base_bonus.sum()
                + attribute.get_value(AttributeName::StellarConductBaseMultiplier),
            direct_stellarconduct_ratio: self.direct_stellarconduct_ratio.0.clone(),
            direct_stellarconduct_extra_damage: self.extra_direct_stellarconduct_damage.0.clone(),
            direct_stellarconduct_extra_fixed: self.get_stellarconduct_extra_fixed_composition(attribute).0,
            critical_stellarconduct: {
                let mut comp = attribute.get_attribute_composition(AttributeName::CriticalStellarConduct);
                comp.merge(&self.extra_critical_stellarconduct);
                comp.0
            },
            critical_damage_stellarconduct: {
                let mut comp = attribute.get_attribute_composition(AttributeName::CriticalDamageStellarConduct);
                comp.merge(&self.extra_critical_damage_stellarconduct);
                comp.0
            },
            elevate_stellarconduct_compose: elevate_stellarconduct_comp.0,
            direct_stellarswirl_compose: direct_stellarswirl_enhance_comp.0,
            direct_stellarswirl_base_compose: stellarswirl_base_enhance_comp.0,
            direct_stellarswirl_base_multiplier: self.direct_stellarswirl_base
                + attribute.get_value(AttributeName::StellarSwirlBaseMultiplier),
            direct_stellarswirl_ratio: self.direct_stellarswirl_ratio.0.clone(),
            direct_stellarswirl_extra_damage: self.extra_direct_stellarswirl_damage.0.clone(),
            direct_stellarswirl_extra_fixed: self.get_stellarswirl_extra_fixed_composition(attribute).0,
            stellarswirl_reaction_extra_fixed: self.get_stellarswirl_extra_fixed_composition(attribute).0,
            critical_stellarswirl: attribute.get_attribute_composition(AttributeName::CriticalStellarSwirl).0,
            critical_damage_stellarswirl: {
                let mut comp = attribute.get_attribute_composition(AttributeName::CriticalDamageStellarSwirl);
                comp.merge(&self.extra_critical_damage_stellarswirl);
                comp.0
            },
            elevate_stellarswirl_compose: elevate_stellarswirl_comp.0,
            elevate_stellar_glimmer_reaction_compose: elevate_stellar_glimmer_reaction_comp.0,
            stellarswirl_vortex_coefficient: self.stellarswirl_vortex_coefficient,
            stellarswirl_reaction_anemo_base_multiplier,
            stellarswirl_reaction_cryo_base_multiplier,
            stellarswirl_anemo_res_minus: self.get_res_minus_composition(attribute, Element::Anemo).0,
            stellarswirl_cryo_res_minus: self.get_res_minus_composition(attribute, Element::Cryo).0,
            moonbloom_compose: moonbloom_enhance_comp.0,
            moonbloom_base_compose: moonbloom_base_enhance_comp.0,
            moonbloom_veil_compose: moonbloom_veil_enhance_comp.0,
            direct_moonbloom_compose: direct_moonbloom_enhance_comp.0,
            direct_moonbloom_ratio: self.direct_moonbloom_ratio.0.clone(),
            direct_moonbloom_extra_em_ratio: self.get_moonbloom_extra_em_ratio_composition(attribute).0,
            moonbloom_base_damage: self.get_moonbloom_base_damage_composition(attribute).0,
            direct_moonbloom_extra_fixed: self.get_moonbloom_extra_fixed_composition(attribute).0,
            critical_moonbloom: attribute.get_attribute_composition(AttributeName::CriticalMoonbloom).0,
            critical_damage_moonbloom: attribute.get_attribute_composition(AttributeName::CriticalDamageMoonbloom).0,
            critical_moon_reaction: attribute.get_attribute_composition(AttributeName::CriticalMoonReaction).0,
            critical_damage_moon_reaction: attribute.get_attribute_composition(AttributeName::CriticalDamageMoonReaction).0,
            enhance_moon_reaction_compose: enhance_moon_reaction_comp.0,
            elevate_moonelectro_compose: elevate_moonelectro_comp.0,
            elevate_moonbloom_compose: elevate_moonbloom_comp.0,
            elevate_mooncrystallize_compose: elevate_mooncrystallize_comp.0,
            elevate_moon_reaction_compose: elevate_moon_reaction_comp.0,
            mooncrystallize_compose: mooncrystallize_enhance_comp.0.clone(),
            mooncrystallize_base_compose: mooncrystallize_base_enhance_comp.0,
            direct_mooncrystallize_compose: self.get_enhance_direct_mooncrystallize_composition(attribute).0,
            direct_mooncrystallize_ratio: self.direct_mooncrystallize_ratio.0.clone(),
            direct_mooncrystallize_extra_em_ratio: self.get_mooncrystallize_extra_em_ratio_composition(attribute).0,
            direct_mooncrystallize_extra_def_ratio: self.get_mooncrystallize_extra_def_ratio_composition(attribute).0,
            mooncrystallize_base_damage: self.get_mooncrystallize_base_damage_composition(attribute).0,
            direct_mooncrystallize_extra_fixed: self.get_mooncrystallize_extra_fixed_composition(attribute).0,
            direct_mooncrystallize_critical_damage: self.extra_direct_mooncrystallize_critical_damage.0.clone(),
            critical_mooncrystallize: attribute.get_attribute_composition(AttributeName::CriticalMoonCrystallize).0,
            independent_multiplier: independent_multiplier_comp.0,
            independent_damage_multiplier: attribute.get_attribute_composition(AttributeName::IndependentDamageMultiplier).0,
            moon_reaction_damage_multiplier: attribute.get_attribute_composition(AttributeName::MoonReactionDamageMultiplier).0,
            stellar_glimmer_reaction_damage_multiplier: stellar_glimmer_reaction_damage_multiplier_comp.0,

            melt_enhance: melt_enhance_comp.0,
            vaporize_enhance: vaporize_enhance_comp.0,

            healing_bonus: HashMap::new(),
            shield_strength: HashMap::new(),
            def_minus: def_minus_comp.0,
            def_penetration: def_penetration_comp.0,
            res_minus: res_minus_comp.0,

            element,
            is_heal: false,
            is_shield: false,

            normal: damage_normal,
            melt: damage_melt,
            vaporize: damage_vaporize,
            spread: damage_spread,
            aggravate: damage_aggravate,
            moonelectro: damage_moonelectro,
            mooncrystallize: damage_mooncrystallize,
            direct_moonelectro: damage_direct_moonelectro,
            direct_mooncrystallize: damage_direct_mooncrystallize,
            direct_moonbloom: damage_direct_moonbloom,
            direct_stellarconduct: damage_direct_stellarconduct,
            direct_stellarswirl: damage_direct_stellarswirl,
            stellarswirl_anemo: damage_stellarswirl_anemo,
            stellarswirl_cryo: damage_stellarswirl_cryo,
        }
    }

    fn heal(&self, attribute: &Self::AttributeType) -> Self::Result {
        let atk_comp = self.get_atk_composition(attribute);
        let atk = atk_comp.sum();
        let def_comp = self.get_def_composition(attribute);
        let def = def_comp.sum();
        let hp_comp = self.get_hp_composition(attribute);
        let hp = hp_comp.sum();
        let em_comp = self.get_em_composition(attribute);
        let em = em_comp.sum();

        let healing_bonus_comp = self.get_healing_bonus_composition(attribute);
        let healing_bonus = healing_bonus_comp.sum();

        let base = atk * self.ratio_atk.sum() + hp * self.ratio_hp.sum() + def * self.ratio_def.sum() + em * self.ratio_em.sum() + self.extra_damage.sum();

        let heal_value = base * (1.0 + healing_bonus);
        let damage_normal = DamageResult {
            expectation: heal_value,
            critical: heal_value,
            non_critical: heal_value,
            is_heal: true,
            is_shield: false
        };

        return DamageAnalysis {
            atk: atk_comp.0,
            atk_ratio: self.ratio_atk.0.clone(),
            hp: hp_comp.0,
            hp_ratio: self.ratio_hp.0.clone(),
            def: def_comp.0,
            def_ratio: self.ratio_def.0.clone(),
            em: em_comp.0,
            em_ratio: self.ratio_em.0.clone(),
            extra_damage: self.extra_damage.0.clone(),
            spread_compose: HashMap::new(),
            aggravate_compose: HashMap::new(),
            moonelectro_compose: HashMap::new(),
            moonelectro_base_compose: HashMap::new(),
            direct_moonelectro_compose: HashMap::new(),
            direct_moonelectro_ratio: HashMap::new(),
            direct_moonelectro_extra_fixed: HashMap::new(),
            moonbloom_compose: HashMap::new(),
            moonbloom_base_compose: HashMap::new(),
            moonbloom_veil_compose: HashMap::new(),
            direct_moonbloom_compose: HashMap::new(),
            direct_moonbloom_ratio: HashMap::new(),
            direct_moonbloom_extra_em_ratio: HashMap::new(),
            moonbloom_base_damage: HashMap::new(),
            direct_moonbloom_extra_fixed: HashMap::new(),
            critical_moonbloom: HashMap::new(),
            critical_damage_moonbloom: HashMap::new(),
            critical_moon_reaction: HashMap::new(),
            critical_damage_moon_reaction: HashMap::new(),
            enhance_moon_reaction_compose: HashMap::new(),
            elevate_moonelectro_compose: HashMap::new(),
            elevate_moonbloom_compose: HashMap::new(),
            elevate_mooncrystallize_compose: HashMap::new(),
            elevate_moon_reaction_compose: HashMap::new(),
            mooncrystallize_compose: HashMap::new(),
            mooncrystallize_base_compose: HashMap::new(),
            direct_mooncrystallize_compose: HashMap::new(),
            direct_mooncrystallize_ratio: HashMap::new(),
            direct_mooncrystallize_extra_em_ratio: HashMap::new(),
            direct_mooncrystallize_extra_def_ratio: HashMap::new(),
            mooncrystallize_base_damage: HashMap::new(),
            direct_mooncrystallize_extra_fixed: HashMap::new(),
            direct_mooncrystallize_critical_damage: HashMap::new(),
            critical_mooncrystallize: HashMap::new(),
            direct_stellarconduct_compose: HashMap::new(),
            direct_stellarconduct_base_compose: HashMap::new(),
            direct_stellarconduct_base_multiplier: 1.0,
            direct_stellarconduct_ratio: HashMap::new(),
            direct_stellarconduct_extra_damage: HashMap::new(),
            direct_stellarconduct_extra_fixed: HashMap::new(),
            critical_stellarconduct: HashMap::new(),
            critical_damage_stellarconduct: HashMap::new(),
            elevate_stellarconduct_compose: HashMap::new(),
            direct_stellarswirl_compose: HashMap::new(),
            direct_stellarswirl_base_compose: HashMap::new(),
            direct_stellarswirl_base_multiplier: 1.0,
            direct_stellarswirl_ratio: HashMap::new(),
            direct_stellarswirl_extra_damage: HashMap::new(),
            direct_stellarswirl_extra_fixed: HashMap::new(),
            stellarswirl_reaction_extra_fixed: HashMap::new(),
            critical_stellarswirl: HashMap::new(),
            critical_damage_stellarswirl: HashMap::new(),
            elevate_stellarswirl_compose: HashMap::new(),
            elevate_stellar_glimmer_reaction_compose: HashMap::new(),
            stellarswirl_vortex_coefficient: 1.0,
            stellarswirl_reaction_anemo_base_multiplier: 0.0,
            stellarswirl_reaction_cryo_base_multiplier: 0.0,
            stellarswirl_anemo_res_minus: HashMap::new(),
            stellarswirl_cryo_res_minus: HashMap::new(),
            independent_multiplier: HashMap::new(),
            independent_damage_multiplier: HashMap::new(),
            moon_reaction_damage_multiplier: HashMap::new(),
            stellar_glimmer_reaction_damage_multiplier: HashMap::new(),

            bonus: HashMap::new(),
            critical: HashMap::new(),
            critical_damage: HashMap::new(),

            melt_enhance: HashMap::new(),
            vaporize_enhance: HashMap::new(),

            healing_bonus: healing_bonus_comp.0,
            shield_strength: HashMap::new(),
            def_minus: HashMap::new(),
            def_penetration: HashMap::new(),
            res_minus: HashMap::new(),

            element: Element::Pyro,
            is_heal: true,
            is_shield: false,

            normal: damage_normal,
            melt: None,
            vaporize: None,
            spread: None,
            aggravate: None,
            moonelectro: None,
            mooncrystallize: None,
            direct_moonelectro: None,
            direct_mooncrystallize: None,
            direct_moonbloom: None,
            direct_stellarconduct: None,
            direct_stellarswirl: None,
            stellarswirl_anemo: None,
            stellarswirl_cryo: None,
        }
    }

    fn shield(&self, attribute: &Self::AttributeType, element: Element) -> Self::Result {
        let atk_comp = self.get_atk_composition(attribute);
        let atk = atk_comp.sum();
        let def_comp = self.get_def_composition(attribute);
        let def = def_comp.sum();
        let hp_comp = self.get_hp_composition(attribute);
        let hp = hp_comp.sum();
        let em_comp = self.get_em_composition(attribute);
        let em = em_comp.sum();

        let shield_strength_comp = self.get_shield_strength_composition(attribute);
        let shield_strength = shield_strength_comp.sum();

        let base = atk * self.ratio_atk.sum() + hp * self.ratio_hp.sum() + def * self.ratio_def.sum() + em * self.ratio_em.sum() + self.extra_damage.sum();
        let independent_multiplier_comp = self.extra_independent_multiplier.clone();
        let independent_multiplier = 1.0 + independent_multiplier_comp.sum();

        let absorption_effect = if element == Element::Geo { 1.5 } else { 1.0 };

        let shield_value = base * (1.0 + shield_strength) * independent_multiplier * absorption_effect;
        let damage_normal = DamageResult {
            expectation: shield_value,
            critical: 0.0,
            non_critical: 0.0,
            is_heal: false,
            is_shield: true
        };

        return DamageAnalysis {
            atk: atk_comp.0,
            atk_ratio: self.ratio_atk.0.clone(),
            hp: hp_comp.0,
            hp_ratio: self.ratio_hp.0.clone(),
            def: def_comp.0,
            def_ratio: self.ratio_def.0.clone(),
            em: em_comp.0,
            em_ratio: self.ratio_em.0.clone(),
            extra_damage: self.extra_damage.0.clone(),
            spread_compose: HashMap::new(),
            aggravate_compose: HashMap::new(),
            moonelectro_compose: HashMap::new(),
            moonelectro_base_compose: HashMap::new(),
            direct_moonelectro_compose: HashMap::new(),
            direct_moonelectro_ratio: HashMap::new(),
            direct_moonelectro_extra_fixed: HashMap::new(),
            moonbloom_compose: HashMap::new(),
            moonbloom_base_compose: HashMap::new(),
            moonbloom_veil_compose: HashMap::new(),
            direct_moonbloom_compose: HashMap::new(),
            direct_moonbloom_ratio: HashMap::new(),
            direct_moonbloom_extra_em_ratio: HashMap::new(),
            moonbloom_base_damage: HashMap::new(),
            direct_moonbloom_extra_fixed: HashMap::new(),
            critical_moonbloom: HashMap::new(),
            critical_damage_moonbloom: HashMap::new(),
            critical_moon_reaction: HashMap::new(),
            critical_damage_moon_reaction: HashMap::new(),
            enhance_moon_reaction_compose: HashMap::new(),
            elevate_moonelectro_compose: HashMap::new(),
            elevate_moonbloom_compose: HashMap::new(),
            elevate_mooncrystallize_compose: HashMap::new(),
            elevate_moon_reaction_compose: HashMap::new(),
            mooncrystallize_compose: HashMap::new(),
            mooncrystallize_base_compose: HashMap::new(),
            direct_mooncrystallize_compose: HashMap::new(),
            direct_mooncrystallize_ratio: HashMap::new(),
            direct_mooncrystallize_extra_em_ratio: HashMap::new(),
            direct_mooncrystallize_extra_def_ratio: HashMap::new(),
            mooncrystallize_base_damage: HashMap::new(),
            direct_mooncrystallize_extra_fixed: HashMap::new(),
            direct_mooncrystallize_critical_damage: HashMap::new(),
            critical_mooncrystallize: HashMap::new(),
            direct_stellarconduct_compose: HashMap::new(),
            direct_stellarconduct_base_compose: HashMap::new(),
            direct_stellarconduct_base_multiplier: 1.0,
            direct_stellarconduct_ratio: HashMap::new(),
            direct_stellarconduct_extra_damage: HashMap::new(),
            direct_stellarconduct_extra_fixed: HashMap::new(),
            critical_stellarconduct: HashMap::new(),
            critical_damage_stellarconduct: HashMap::new(),
            elevate_stellarconduct_compose: HashMap::new(),
            direct_stellarswirl_compose: HashMap::new(),
            direct_stellarswirl_base_compose: HashMap::new(),
            direct_stellarswirl_base_multiplier: 1.0,
            direct_stellarswirl_ratio: HashMap::new(),
            direct_stellarswirl_extra_damage: HashMap::new(),
            direct_stellarswirl_extra_fixed: HashMap::new(),
            stellarswirl_reaction_extra_fixed: HashMap::new(),
            critical_stellarswirl: HashMap::new(),
            critical_damage_stellarswirl: HashMap::new(),
            elevate_stellarswirl_compose: HashMap::new(),
            elevate_stellar_glimmer_reaction_compose: HashMap::new(),
            stellarswirl_vortex_coefficient: 1.0,
            stellarswirl_reaction_anemo_base_multiplier: 0.0,
            stellarswirl_reaction_cryo_base_multiplier: 0.0,
            stellarswirl_anemo_res_minus: HashMap::new(),
            stellarswirl_cryo_res_minus: HashMap::new(),
            independent_multiplier: independent_multiplier_comp.0,
            independent_damage_multiplier: HashMap::new(),
            moon_reaction_damage_multiplier: HashMap::new(),
            stellar_glimmer_reaction_damage_multiplier: HashMap::new(),

            bonus: HashMap::new(),
            critical: HashMap::new(),
            critical_damage: HashMap::new(),

            melt_enhance: HashMap::new(),
            vaporize_enhance: HashMap::new(),

            healing_bonus: HashMap::new(),
            shield_strength: shield_strength_comp.0,
            def_minus: HashMap::new(),
            def_penetration: HashMap::new(),
            res_minus: HashMap::new(),

            element,
            is_heal: false,
            is_shield: true,

            normal: damage_normal,
            melt: None,
            vaporize: None,
            spread: None,
            aggravate: None,
            moonelectro: None,
            mooncrystallize: None,
            direct_moonelectro: None,
            direct_mooncrystallize: None,
            direct_moonbloom: None,
            direct_stellarconduct: None,
            direct_stellarswirl: None,
            stellarswirl_anemo: None,
            stellarswirl_cryo: None,
        }
    }
}

impl ComplicatedDamageBuilder {

    fn get_enhance_moon_reaction_composition(&self, attribute: &ComplicatedAttributeGraph) -> EntryType {
        attribute.get_attribute_composition(AttributeName::EnhanceMoonReaction)
    }

    /// 星超导增伤组成（包含精通加成 6EM/(EM+2000)）
    fn get_enhance_stellarconduct_composition(&self, attribute: &ComplicatedAttributeGraph) -> EntryType {
        let mut comp = attribute.get_attribute_composition(AttributeName::EnhanceStellarConduct);
        comp.merge(&attribute.get_attribute_composition(AttributeName::EnhanceStellarGlimmerReaction));
        let em = self.extra_em.sum() + attribute.get_em_all();
        if em > 0.0 {
            comp.add_value("精通", 6.0 * em / (em + 2000.0));
        }
        comp
    }

    fn get_enhance_stellarconduct_base_composition(&self, attribute: &ComplicatedAttributeGraph) -> EntryType {
        attribute.get_attribute_composition(AttributeName::EnhanceStellarConductBase)
    }

    fn get_enhance_direct_stellarconduct_composition(&self, attribute: &ComplicatedAttributeGraph) -> EntryType {
        let mut comp = self.get_enhance_stellarconduct_composition(attribute);
        comp.merge(&self.extra_enhance_direct_stellarconduct);
        comp
    }

    fn get_elevate_stellarconduct_composition(&self, attribute: &ComplicatedAttributeGraph) -> EntryType {
        attribute.get_attribute_composition(AttributeName::ElevateStellarConduct)
    }

    fn get_stellarconduct_extra_fixed_composition(&self, attribute: &ComplicatedAttributeGraph) -> EntryType {
        attribute.get_attribute_composition(AttributeName::StellarConductExtraFixedDmg)
    }

    /// 星扩散增伤组成（包含精通加成 6EM/(EM+2000)）
    fn get_enhance_stellarswirl_composition(&self, attribute: &ComplicatedAttributeGraph) -> EntryType {
        let mut comp = attribute.get_attribute_composition(AttributeName::EnhanceStellarSwirl);
        comp.merge(&attribute.get_attribute_composition(AttributeName::EnhanceStellarGlimmerReaction));
        let em = self.extra_em.sum() + attribute.get_em_all();
        if em > 0.0 {
            comp.add_value("精通", 6.0 * em / (em + 2000.0));
        }
        comp
    }

    fn get_enhance_stellarswirl_base_composition(&self, attribute: &ComplicatedAttributeGraph) -> EntryType {
        attribute.get_attribute_composition(AttributeName::EnhanceStellarSwirlBase)
    }

    fn get_enhance_direct_stellarswirl_composition(&self, attribute: &ComplicatedAttributeGraph) -> EntryType {
        let mut comp = self.get_enhance_stellarswirl_composition(attribute);
        comp.merge(&self.extra_enhance_direct_stellarswirl);
        comp
    }

    fn get_elevate_stellarswirl_composition(&self, attribute: &ComplicatedAttributeGraph) -> EntryType {
        attribute.get_attribute_composition(AttributeName::ElevateStellarSwirl)
    }

    fn get_elevate_stellar_glimmer_reaction_composition(&self, attribute: &ComplicatedAttributeGraph) -> EntryType {
        attribute.get_attribute_composition(AttributeName::ElevateStellarGlimmerReaction)
    }

    fn get_stellarswirl_extra_fixed_composition(&self, attribute: &ComplicatedAttributeGraph) -> EntryType {
        attribute.get_attribute_composition(AttributeName::StellarSwirlExtraFixedDmg)
    }

    /// 添加直伤月感电倍率
    /// key: 来源描述，例如 "天赋：频率超限回路" 或 "二命：辅助清理模块"
    /// value: 倍率，例如 0.65 (65%) 或 3.0 (300%)
    pub fn add_direct_moonelectro_ratio(&mut self, key: &str, value: f64) {
        *self.direct_moonelectro_ratio.0.entry(String::from(key)).or_insert(0.0) += value;
    }

    /// 添加直伤月绽放倍率
    /// key: 来源描述，例如 "一命：幻戏月绽放" 或 "六命：幻戏结束"
    /// value: 倍率，例如 0.60 (60%) 或 1.20 (120%)
    pub fn add_direct_moonbloom_ratio(&mut self, key: &str, value: f64) {
        *self.direct_moonbloom_ratio.0.entry(String::from(key)).or_insert(0.0) += value;
    }

    fn get_def_minus_composition(&self, attribute: &ComplicatedAttributeGraph) -> EntryType {
        let mut comp = attribute.get_attribute_composition(AttributeName::DefMinus);
        comp.merge(&self.extra_def_minus);
        comp
    }

    fn get_def_penetration_composition(&self, attribute: &ComplicatedAttributeGraph) -> EntryType {
        let mut comp = attribute.get_attribute_composition(AttributeName::DefPenetration);
        comp.merge(&self.extra_def_penetration);
        comp
    }

    fn get_res_minus_composition(&self, attribute: &ComplicatedAttributeGraph, element: Element) -> EntryType {
        let mut comp = attribute.get_composition_merge(&vec![
            AttributeName::ResMinusBase,
            AttributeName::res_minus_name_by_element(element)
        ]);
        comp.merge(&self.extra_res_minus);
        comp
    }

    fn get_extra_damage_composition(&self, attribute: &ComplicatedAttributeGraph, element: Element, skill: SkillType) -> EntryType {
        let mut names = vec![
            AttributeName::ExtraDmgBase,
            AttributeName::extra_dmg_name_by_element(element),
        ];
        if let Some(name) = AttributeName::extra_dmg_name_by_skill_type(skill) {
            names.push(name);
        }
        let mut comp = attribute.get_composition_merge(&names);
        comp.merge(&self.extra_damage);
        comp
    }

    fn get_healing_bonus_composition(&self, attribute: &ComplicatedAttributeGraph) -> EntryType {
        let mut comp = attribute.get_attribute_composition(AttributeName::HealingBonus);
        comp.merge(&self.extra_healing_bonus);
        comp
    }

    fn get_shield_strength_composition(&self, attribute: &ComplicatedAttributeGraph) -> EntryType {
        let mut comp = attribute.get_attribute_composition(AttributeName::ShieldStrength);
        // todo, for now there is no extra shield strength
        comp
    }

    fn get_enhance_melt_composition(&self, attribute: &ComplicatedAttributeGraph) -> EntryType {
        let mut comp = attribute.get_attribute_composition(AttributeName::EnhanceMelt);
        comp.merge(&self.extra_enhance_melt);
        let em = self.extra_em.sum() + attribute.get_em_all();
        if em > 0.0 {
            comp.add_value("精通", Reaction::amp(em));
        }
        comp
    }

    fn get_enhance_vaporize_composition(&self, attribute: &ComplicatedAttributeGraph) -> EntryType {
        let mut comp = attribute.get_attribute_composition(AttributeName::EnhanceVaporize);
        comp.merge(&self.extra_enhance_vaporize);
        let em = self.extra_em.sum() + attribute.get_em_all();
        if em > 0.0 {
            comp.add_value("精通", Reaction::amp(em));
        }
        comp
    }

    fn get_enhance_spread_composition(&self, attribute: &ComplicatedAttributeGraph) -> EntryType {
        let mut comp = attribute.get_attribute_composition(AttributeName::EnhanceSpread);
        let em = &self.extra_em.sum() + attribute.get_em_all();
        if em > 0.0 {
            comp.add_value("精通", Reaction::catalyze(em));
        }
        comp
    }

    fn get_enhance_aggravate_composition(&self, attribute: &ComplicatedAttributeGraph) -> EntryType {
        let mut comp = attribute.get_attribute_composition(AttributeName::EnhanceAggravate);
        let em = &self.extra_em.sum() + attribute.get_em_all();
        if em > 0.0 {
            comp.add_value("精通", Reaction::catalyze(em));
        }
        comp
    }

    fn get_enhance_moonelectro_composition(&self, attribute: &ComplicatedAttributeGraph) -> EntryType {
        let mut comp = attribute.get_attribute_composition(AttributeName::EnhanceMoonelectro);
        let em = &self.extra_em.sum() + attribute.get_em_all();
        if em > 0.0 {
            // 月感电元素精通公式: (6×元素精通)/(元素精通+2000)
            comp.add_value("精通", 6.0 * em / (em + 2000.0));
        }
        comp
    }

    fn get_enhance_moonelectro_base_composition(&self, attribute: &ComplicatedAttributeGraph) -> EntryType {
        attribute.get_attribute_composition(AttributeName::EnhanceMoonelectroBase)
    }

    fn get_enhance_direct_moonelectro_composition(&self, attribute: &ComplicatedAttributeGraph) -> EntryType {
        let mut comp = attribute.get_attribute_composition(AttributeName::EnhanceMoonelectro);
        let em = &self.extra_em.sum() + attribute.get_em_all();
        if em > 0.0 {
            // 直伤月感电元素精通公式: (б×元素精通)/(元素精通+2000)，б系数为6
            comp.add_value("精通", 6.0 * em / (em + 2000.0));
        }
        comp
    }

    fn get_moonelectro_extra_fixed_composition(&self, attribute: &ComplicatedAttributeGraph) -> EntryType {
        attribute.get_attribute_composition(AttributeName::MoonelectroExtraFixedDmg)
    }

    fn get_enhance_moonbloom_composition(&self, attribute: &ComplicatedAttributeGraph) -> EntryType {
        let mut comp = attribute.get_attribute_composition(AttributeName::EnhanceMoonbloom);
        let em = &self.extra_em.sum() + attribute.get_em_all();
        if em > 0.0 {
            // 月绽放元素精通公式: (б×元素精通)/(元素精通+2000)，б系数待确定，暂用6
            comp.add_value("精通", 6.0 * em / (em + 2000.0));
        }
        comp
    }

    fn get_enhance_moonbloom_base_composition(&self, attribute: &ComplicatedAttributeGraph) -> EntryType {
        attribute.get_attribute_composition(AttributeName::EnhanceMoonbloomBase)
    }

    fn get_enhance_moonbloom_veil_composition(&self, attribute: &ComplicatedAttributeGraph) -> EntryType {
        attribute.get_attribute_composition(AttributeName::EnhanceMoonbloomVeil)
    }

    fn get_enhance_direct_moonbloom_composition(&self, attribute: &ComplicatedAttributeGraph) -> EntryType {
        let mut comp = attribute.get_attribute_composition(AttributeName::EnhanceMoonbloom);
        let em = &self.extra_em.sum() + attribute.get_em_all();
        if em > 0.0 {
            // 直伤月绽放元素精通公式: (б×元素精通)/(元素精通+2000)，б系数待确定，暂用6
            comp.add_value("精通", 6.0 * em / (em + 2000.0));
        }
        comp
    }

    fn get_enhance_mooncrystallize_composition(&self, attribute: &ComplicatedAttributeGraph) -> EntryType {
        let mut comp = attribute.get_attribute_composition(AttributeName::EnhanceMoonCrystallize);
        let em = &self.extra_em.sum() + attribute.get_em_all();
        if em > 0.0 {
            comp.add_value("精通", 6.0 * em / (em + 2000.0));
        }
        comp
    }

    fn get_enhance_direct_mooncrystallize_composition(&self, attribute: &ComplicatedAttributeGraph) -> EntryType {
        let mut comp = self.get_enhance_mooncrystallize_composition(attribute);
        comp.merge(&self.extra_enhance_direct_mooncrystallize);
        comp
    }

    fn get_enhance_mooncrystallize_base_composition(&self, attribute: &ComplicatedAttributeGraph) -> EntryType {
        attribute.get_attribute_composition(AttributeName::EnhanceMoonCrystallizeBase)
    }

    fn get_moonbloom_base_damage_composition(&self, attribute: &ComplicatedAttributeGraph) -> EntryType {
        attribute.get_attribute_composition(AttributeName::MoonbloomExtraDmg)
    }

    fn get_moonbloom_extra_fixed_composition(&self, attribute: &ComplicatedAttributeGraph) -> EntryType {
        attribute.get_attribute_composition(AttributeName::MoonbloomExtraFixedDmg)
    }

    fn get_moonbloom_extra_em_ratio_composition(&self, attribute: &ComplicatedAttributeGraph) -> EntryType {
        let mut comp = attribute.get_attribute_composition(AttributeName::ExtraDmgMoonbloomRatioEM);
        comp.merge(&self.direct_moonbloom_extra_em_ratio);
        comp
    }

    fn get_mooncrystallize_base_damage_composition(&self, attribute: &ComplicatedAttributeGraph) -> EntryType {
        attribute.get_attribute_composition(AttributeName::MoonCrystallizeExtraDmg)
    }

    fn get_mooncrystallize_extra_fixed_composition(&self, attribute: &ComplicatedAttributeGraph) -> EntryType {
        attribute.get_attribute_composition(AttributeName::MoonCrystallizeExtraFixedDmg)
    }

    fn get_mooncrystallize_extra_em_ratio_composition(&self, attribute: &ComplicatedAttributeGraph) -> EntryType {
        let mut comp = attribute.get_attribute_composition(AttributeName::ExtraDmgMoonCrystallizeRatioEM);
        comp.merge(&self.direct_mooncrystallize_extra_em_ratio);
        comp
    }

    fn get_mooncrystallize_extra_def_ratio_composition(&self, attribute: &ComplicatedAttributeGraph) -> EntryType {
        let mut comp = attribute.get_attribute_composition(AttributeName::ExtraDmgMoonCrystallizeRatioDEF);
        comp.merge(&self.direct_mooncrystallize_extra_def_ratio);
        comp
    }

    fn get_elevate_moonelectro_composition(&self, attribute: &ComplicatedAttributeGraph) -> EntryType {
        attribute.get_attribute_composition(AttributeName::ElevateMoonelectro)
    }

    fn get_elevate_moonbloom_composition(&self, attribute: &ComplicatedAttributeGraph) -> EntryType {
        attribute.get_attribute_composition(AttributeName::ElevateMoonbloom)
    }

    fn get_elevate_mooncrystallize_composition(&self, attribute: &ComplicatedAttributeGraph) -> EntryType {
        attribute.get_attribute_composition(AttributeName::ElevateMoonCrystallize)
    }

    fn get_elevate_moon_reaction_composition(&self, attribute: &ComplicatedAttributeGraph) -> EntryType {
        attribute.get_attribute_composition(AttributeName::ElevateMoonReaction)
    }

    /// 添加直伤月结晶倍率
    pub fn add_direct_mooncrystallize_ratio(&mut self, key: &str, value: f64) {
        *self.direct_mooncrystallize_ratio.0.entry(String::from(key)).or_insert(0.0) += value;
    }

    fn get_critical_damage_composition(&self, attribute: &ComplicatedAttributeGraph, element: Element, skill: SkillType) -> EntryType {
        let mut names = vec![
            AttributeName::CriticalDamageBase,
            AttributeName::critical_damage_name_by_element(element),
        ];
        if let Some(name) = AttributeName::critical_damage_name_by_skill_name(skill) {
            names.push(name);
        }
        let mut comp = attribute.get_composition_merge(&names);
        comp.merge(&self.extra_critical_damage);
        comp
    }

    fn get_critical_composition(&self, attribute: &ComplicatedAttributeGraph, element: Element, skill: SkillType) -> EntryType {
        let mut comp = attribute.get_critical_composition(element, skill);
        comp.merge(&self.extra_critical_rate);
        comp
    }

    fn get_bonus_composition(&self, attribute: &ComplicatedAttributeGraph, element: Element, skill: SkillType) -> EntryType {
        let mut names = vec![
            AttributeName::BonusBase,
            AttributeName::bonus_name_by_element(element),
        ];
        if let Some(name) = AttributeName::bonus_name_by_skill_type(skill) {
            names.push(name);
        }
        let mut comp = attribute.get_composition_merge(&names);
        if element != Element::Physical && skill == SkillType::NormalAttack {
            // todo refactor
            comp.merge(&attribute.get_attribute_composition(AttributeName::BonusNormalAndElemental));
        }
        comp.merge(&self.extra_bonus);
        comp
    }

    fn get_atk_composition(&self, attribute: &ComplicatedAttributeGraph) -> EntryType {
        let mut atk_comp =
            attribute.get_composition_merge(&vec![AttributeName::ATKBase, AttributeName::ATKPercentage, AttributeName::ATKFixed, AttributeName::ATKFromSecondaryConversion]);
        atk_comp.merge(&self.extra_atk);

        atk_comp
    }

    fn get_atk_ratio_composition(&self, attribute: &ComplicatedAttributeGraph, element: Element, skill: SkillType) -> EntryType {
        let mut names = vec![
            AttributeName::ATKRatioBase,
            AttributeName::atk_ratio_name_by_element(element),
        ];
        if let Some(name) = AttributeName::atk_ratio_name_by_skill_type(skill) {
            names.push(name)
        }
        let mut atk_ratio_comp = attribute.get_composition_merge(&names);
        atk_ratio_comp.merge(&self.ratio_atk);

        atk_ratio_comp
    }

    fn get_def_composition(&self, attribute: &ComplicatedAttributeGraph) -> EntryType {
        let mut def_comp = attribute.get_composition_merge(&vec![
            AttributeName::DEFBase,
            AttributeName::DEFPercentage,
            AttributeName::DEFFixed
        ]);
        def_comp.merge(&self.extra_def);

        def_comp
    }

    fn get_def_ratio_composition(&self, attribute: &ComplicatedAttributeGraph, element: Element, skill: SkillType) -> EntryType {
        let mut names = vec![
            AttributeName::DEFRatioBase,
            AttributeName::def_ratio_name_by_element(element),
        ];
        if let Some(name) = AttributeName::def_ratio_name_by_skill_type(skill) {
            names.push(name);
        }
        let mut def_ratio_comp = attribute.get_composition_merge(&names);
        def_ratio_comp.merge(&self.ratio_def);

        def_ratio_comp
    }

    fn get_hp_composition(&self, attribute: &ComplicatedAttributeGraph) -> EntryType {
        let mut hp_comp = attribute.get_composition_merge(&vec![
            AttributeName::HPBase,
            AttributeName::HPPercentage,
            AttributeName::HPFixed
        ]);
        hp_comp.merge(&self.extra_hp);

        hp_comp
    }

    fn get_em_composition(&self, attribute: &ComplicatedAttributeGraph) -> EntryType {
        let mut em_comp = attribute.get_composition_merge(&vec![
            AttributeName::ElementalMastery,
            AttributeName::ElementalMasteryExtra,
        ]);
        em_comp.merge(&self.extra_em);
        em_comp
    }

    fn get_hp_ratio_composition(&self, attribute: &ComplicatedAttributeGraph, element: Element, skill: SkillType) -> EntryType {
        let mut names = vec![
            AttributeName::HPRatioBase,
            AttributeName::hp_ratio_name_by_element(element),
        ];
        if let Some(name) = AttributeName::hp_ratio_name_by_skill_type(skill) {
            names.push(name)
        }
        let mut hp_ratio_comp = attribute.get_composition_merge(&names);
        hp_ratio_comp.merge(&self.ratio_hp);

        hp_ratio_comp
    }

    fn get_em_ratio_composition(&self, attribute: &ComplicatedAttributeGraph, element: Element, skill: SkillType) -> EntryType {
        let mut em_ratio_comp = attribute.get_composition_merge(&vec![
            // todo
        ]);
        em_ratio_comp.merge(&self.ratio_em);
        em_ratio_comp
    }
}