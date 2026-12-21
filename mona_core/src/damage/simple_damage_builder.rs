use crate::attribute::{Attribute, AttributeCommon, AttributeName, SimpleAttributeGraph2};
use crate::common::{DamageResult, Element, SkillType};
use crate::damage::damage_builder::DamageBuilder;
use crate::damage::damage_result::SimpleDamageResult;
use crate::damage::level_coefficient::LEVEL_MULTIPLIER;
use crate::damage::reaction::Reaction;
use crate::enemies::Enemy;

pub struct SimpleDamageBuilder {
    pub extra_critical_damage: f64,
    pub extra_critical_rate: f64,
    pub extra_bonus: f64,
    pub extra_damage: f64,
    pub extra_atk: f64,
    pub extra_def: f64,
    pub extra_hp: f64,

    pub extra_def_minus: f64,
    pub extra_res_minus: f64,
    pub extra_def_penetration: f64,
    pub extra_independent_multiplier: f64,

    pub ratio_atk: f64,
    pub ratio_def: f64,
    pub ratio_hp: f64,
    pub ratio_em: f64,

    pub extra_enhance_melt: f64,
    pub extra_enhance_vaporize: f64,
    pub extra_enhance_direct_mooncrystallize: f64,
    pub enhance_melt: f64,
    pub enhance_vaporize: f64,
    pub extra_em: f64,

    pub direct_moonelectro_ratio: f64,
    pub direct_moonbloom_ratio: f64,
    pub direct_mooncrystallize_ratio: f64,
    pub direct_mooncrystallize_extra_em_ratio: f64, // 月结晶额外提升：基于EM的百分比
    pub direct_mooncrystallize_extra_def_ratio: f64, // 月结晶额外提升：基于DEF的百分比
    pub extra_mooncrystallize_fixed: f64, // 月结晶额外固定伤害（builder层级，应用于直伤和反应）
    pub extra_direct_mooncrystallize_critical_damage: f64, // 直伤月结晶专属暴击伤害
    pub direct_moonbloom_extra_em_ratio: f64,  // 月绽放额外提升：基于EM的百分比（如 2.2224 表示 222.24%）
    pub grass_count: f64,  // 草露数，默认为1，用于直伤月绽放计算

    pub direct_stellarconduct_ratio: f64,  // 直伤星超导技能倍率
    pub extra_direct_stellarconduct_damage: f64,  // 直伤星超导基础额外伤害
    pub extra_enhance_direct_stellarconduct: f64,  // 额外直伤星超导增伤
    pub direct_stellarconduct_base: f64,   // 星超导基础倍率（hit数相关，默认1.0）
    pub direct_stellarconduct_base_bonus: f64, // 技能提供的星超导基础倍率增量
    pub extra_critical_stellarconduct: f64,  // 直伤星超导专属暴击率
    pub extra_critical_damage_stellarconduct: f64,

    pub direct_stellarswirl_ratio: f64,  // 直伤星扩散技能倍率
    pub extra_direct_stellarswirl_damage: f64,  // 直伤星扩散基础额外伤害
    pub extra_enhance_direct_stellarswirl: f64,  // 额外直伤星扩散增伤
    pub direct_stellarswirl_base: f64,   // 星扩散基础倍率（默认1.0）
    pub extra_critical_damage_stellarswirl: f64,  // 直伤星扩散专属暴击伤害
    pub stellarswirl_vortex_coefficient: f64, // 反应星扩散风涡系数（1~6）
    pub stellarswirl_reaction_cryo_base_bonus: f64, // 技能提供的反应星扩散·冰基础倍率增量
}

impl DamageBuilder for SimpleDamageBuilder {
    type Result = SimpleDamageResult;
    type AttributeType = SimpleAttributeGraph2;

    fn new() -> Self {
        Self::new(0.0, 0.0, 0.0)
    }

    fn add_em_ratio(&mut self, _key: &str, value: f64) {
        self.ratio_em += value;
    }

    fn add_atk_ratio(&mut self, _key: &str, value: f64) {
        self.ratio_atk += value
    }

    fn add_def_ratio(&mut self, _key: &str, value: f64) {
        self.ratio_def += value
    }

    fn add_hp_ratio(&mut self, _key: &str, value: f64) {
        self.ratio_hp += value
    }

    fn add_extra_em(&mut self, _key: &str, value: f64) {
        self.extra_em += value;
    }

    fn add_extra_atk(&mut self, _key: &str, value: f64) {
        self.extra_atk += value
    }

    fn add_extra_def(&mut self, _key: &str, value: f64) {
        self.extra_def += value
    }

    fn add_extra_hp(&mut self, _key: &str, value: f64) {
        self.extra_hp += value
    }

    fn add_extra_damage(&mut self, _key: &str, value: f64) {
        self.extra_damage += value
    }

    fn add_extra_critical(&mut self, _key: &str, value: f64) {
        self.extra_critical_rate += value
    }

    fn add_extra_critical_damage(&mut self, _key: &str, value: f64) {
        self.extra_critical_damage += value
    }

    fn add_extra_bonus(&mut self, _key: &str, value: f64) {
        self.extra_bonus += value
    }

    fn add_extra_enhance_melt(&mut self, _key: &str, value: f64) {
        self.extra_enhance_melt += value
    }

    fn add_extra_enhance_vaporize(&mut self, _key: &str, value: f64) {
        self.extra_enhance_vaporize += value
    }

    fn add_extra_def_minus(&mut self, _key: &str, value: f64) {
        self.extra_def_minus += value
    }

    fn add_extra_def_penetration(&mut self, _key: &str, value: f64) {
        self.extra_def_penetration += value;
    }

    fn add_extra_res_minus(&mut self, _key: &str, value: f64) {
        self.extra_res_minus += value
    }

    fn add_extra_independent_multiplier(&mut self, _key: &str, value: f64) {
        self.extra_independent_multiplier += value;
    }

    fn add_direct_moonelectro_ratio(&mut self, _key: &str, value: f64) {
        self.direct_moonelectro_ratio += value
    }

    fn add_direct_mooncrystallize_ratio(&mut self, _key: &str, value: f64) {
        self.direct_mooncrystallize_ratio += value
    }

    fn add_extra_enhance_direct_mooncrystallize(&mut self, _key: &str, value: f64) {
        self.extra_enhance_direct_mooncrystallize += value;
    }

    fn add_direct_mooncrystallize_extra_em_ratio(&mut self, _key: &str, value: f64) {
        self.direct_mooncrystallize_extra_em_ratio += value
    }

    fn add_direct_mooncrystallize_extra_def_ratio(&mut self, _key: &str, value: f64) {
        self.direct_mooncrystallize_extra_def_ratio += value
    }

    fn add_extra_mooncrystallize_fixed(&mut self, _key: &str, value: f64) {
        self.extra_mooncrystallize_fixed += value
    }

    fn add_extra_direct_mooncrystallize_critical_damage(&mut self, _key: &str, value: f64) {
        self.extra_direct_mooncrystallize_critical_damage += value
    }

    fn add_direct_moonbloom_ratio(&mut self, _key: &str, value: f64) {
        self.direct_moonbloom_ratio += value
    }

    fn add_direct_moonbloom_extra_em_ratio(&mut self, _key: &str, value: f64) {
        self.direct_moonbloom_extra_em_ratio += value
    }

    fn add_direct_stellarconduct_ratio(&mut self, _key: &str, value: f64) {
        self.direct_stellarconduct_ratio += value
    }

    fn add_extra_direct_stellarconduct_damage(&mut self, _key: &str, value: f64) {
        self.extra_direct_stellarconduct_damage += value
    }

    fn add_extra_enhance_direct_stellarconduct(&mut self, _key: &str, value: f64) {
        self.extra_enhance_direct_stellarconduct += value
    }

    fn add_extra_critical_stellarconduct(&mut self, _key: &str, value: f64) {
        self.extra_critical_stellarconduct += value
    }

    fn add_extra_critical_damage_stellarconduct(&mut self, _key: &str, value: f64) {
        self.extra_critical_damage_stellarconduct += value
    }

    fn set_direct_stellarconduct_base(&mut self, value: f64) {
        self.direct_stellarconduct_base = value
    }

    fn add_direct_stellarconduct_base_bonus(&mut self, _key: &str, value: f64) {
        self.direct_stellarconduct_base_bonus += value;
    }

    fn add_direct_stellarswirl_ratio(&mut self, _key: &str, value: f64) {
        self.direct_stellarswirl_ratio += value
    }

    fn add_extra_direct_stellarswirl_damage(&mut self, _key: &str, value: f64) {
        self.extra_direct_stellarswirl_damage += value
    }

    fn add_extra_enhance_direct_stellarswirl(&mut self, _key: &str, value: f64) {
        self.extra_enhance_direct_stellarswirl += value
    }

    fn add_extra_critical_damage_stellarswirl(&mut self, _key: &str, value: f64) {
        self.extra_critical_damage_stellarswirl += value
    }

    fn set_direct_stellarswirl_base(&mut self, value: f64) {
        self.direct_stellarswirl_base = value
    }

    fn set_stellarswirl_vortex_coefficient(&mut self, value: f64) {
        self.stellarswirl_vortex_coefficient = value.clamp(1.0, 6.0)
    }

    fn add_stellarswirl_reaction_cryo_base_bonus(&mut self, _key: &str, value: f64) {
        self.stellarswirl_reaction_cryo_base_bonus += value;
    }

    fn set_grass_count(&mut self, count: f64) {
        self.grass_count = count.clamp(1.0, 3.0);  // 限制在1-3之间
    }

    fn damage(&self, attribute: &Self::AttributeType, enemy: &Enemy, element: Element, skill: SkillType, character_level: usize, fumo: Option<Element>) -> Self::Result {
        let atk = attribute.get_atk() + self.extra_atk;
        let def = attribute.get_def() + self.extra_def;
        let hp = attribute.get_hp() + self.extra_hp;
        let em = self.extra_em + attribute.get_em_all();

        let element = if skill == SkillType::NormalAttack || skill == SkillType::ChargedAttack || skill.is_plunging() {
            if let Some(x) = fumo {
                x
            } else {
                element
            }
        } else {
            element
        };

        let element = if element == Element::Physical {
            if let Some(x) = fumo {
                x
            } else {
                element
            }
        } else {
            element
        };

        let base_plunging = match skill {
            SkillType::PlungingAttackOnGround => attribute.get_value(AttributeName::ExtraDmgPlungingAttackLowHigh),
            _ => 0.0
        };
        let independent_dmg_mul = 1.0 + attribute.get_value(AttributeName::IndependentDamageMultiplier);
        let base
            = ((attribute.get_def_ratio(element, skill) + self.ratio_def) * def
            + (attribute.get_hp_ratio(element, skill) + self.ratio_hp) * hp
            + (attribute.get_atk_ratio(element, skill) + self.ratio_atk) * atk
            + em * self.ratio_em)
            * independent_dmg_mul
            + attribute.get_extra_damage(element, skill)
            + self.extra_damage
            + base_plunging;

        let bonus
            = attribute.get_bonus(element, skill)
            + self.extra_bonus;

        let critical_rate
            = attribute.get_critical_rate(element, skill)
            + self.extra_critical_rate;
        let critical_rate = critical_rate.clamp(0.0, 1.0);

        let critical_damage
            = attribute.get_critical_damage(element, skill)
            + self.extra_critical_damage;


        let defensive_ratio = {
            let def_minus = self.extra_def_minus + attribute.get_enemy_def_minus(element, skill);
            let def_penetration = self.extra_def_penetration + attribute.get_value(AttributeName::DefPenetration);
            enemy.get_defensive_ratio(character_level, def_minus, def_penetration)
        };
        let resistance_ratio = {
            let res_minus = self.extra_res_minus + attribute.get_enemy_res_minus(element, skill);
            enemy.get_resistance_ratio(element, res_minus)
        };

        let independent_multiplier = 1.0 + self.extra_independent_multiplier;

        // 月曜反应专用暴击属性
        let moon_reaction_crit_rate = attribute.get_value(AttributeName::CriticalMoonReaction);
        let moon_reaction_crit_dmg = attribute.get_value(AttributeName::CriticalDamageMoonReaction);
        // 月曜反应-造成原本伤害%
        let moon_reaction_dmg_mul = 1.0 + attribute.get_value(AttributeName::MoonReactionDamageMultiplier);

        let normal_damage = DamageResult {
            critical: base * (1.0 + bonus) * (1.0 + critical_damage),
            non_critical: base * (1.0 + bonus),
            expectation: base * (1.0 + bonus) * (1.0 + critical_damage * critical_rate),
            is_heal: false,
            is_shield: false
        } * (defensive_ratio * resistance_ratio * independent_multiplier);

        let em_amp = Reaction::amp(em);

        let melt_damage = if element != Element::Pyro && element != Element::Cryo {
            None
        } else {
            let reaction_ratio = if element == Element::Pyro { 2.0 } else { 1.5 };
            let enhance = em_amp + self.extra_enhance_melt + attribute.get_value(AttributeName::EnhanceMelt);
            Some(normal_damage * (reaction_ratio * (1.0 + enhance)))
        };

        let vaporize_damage = if element != Element::Pyro && element != Element::Hydro {
            None
        } else {
            let reaction_ratio = if element == Element::Pyro { 1.5 } else { 2.0 };
            let enhance = em_amp + self.extra_enhance_vaporize + attribute.get_value(AttributeName::EnhanceVaporize);
            Some(normal_damage * (reaction_ratio * (1.0 + enhance)))
        };

        let spread_damage = if element != Element::Dendro {
            None
        } else {
            let spread_base_damage = {
                let reaction_ratio = 1.25;
                let bonus = Reaction::catalyze(em);
                let enhance_spread = attribute.get_value(AttributeName::EnhanceSpread);
                base + LEVEL_MULTIPLIER[character_level - 1] * reaction_ratio * (1.0 + bonus + enhance_spread)
            };

            let dmg = DamageResult {
                critical: spread_base_damage * (1.0 + bonus) * (1.0 + critical_damage),
                non_critical: spread_base_damage * (1.0 + bonus),
                expectation: spread_base_damage * (1.0 + bonus) * (1.0 + critical_damage * critical_rate),
                is_heal: false,
                is_shield: false
            } * (defensive_ratio * resistance_ratio * independent_multiplier);
            Some(dmg)
        };

        let aggravate_damage = if element != Element::Electro {
            None
        } else {
            let aggravate_base_damage = {
                let reaction_ratio = 1.15;
                let bonus = Reaction::catalyze(em);
                let enhance_aggravate = attribute.get_value(AttributeName::EnhanceAggravate);
                base + LEVEL_MULTIPLIER[character_level - 1] * reaction_ratio * (1.0 + bonus + enhance_aggravate)
            };

            let dmg = DamageResult {
                critical: aggravate_base_damage * (1.0 + bonus) * (1.0 + critical_damage),
                non_critical: aggravate_base_damage * (1.0 + bonus),
                expectation: aggravate_base_damage * (1.0 + bonus) * (1.0 + critical_damage * critical_rate),
                is_heal: false,
                is_shield: false
            } * (defensive_ratio * resistance_ratio * independent_multiplier);
            Some(dmg)
        };

        // 反应星扩散
        // 此处返回单个角色按自身属性计算的反应伤害，队伍 3/5、3/10、1/20、1/20 加权由队伍目标函数负责。
        let (stellarswirl_anemo_damage, stellarswirl_cryo_damage) = if element == Element::Anemo || element == Element::Cryo {
            let ss_base_enhance = attribute.get_value(AttributeName::EnhanceStellarSwirlBase);
            let ss_enhance = attribute.get_value(AttributeName::EnhanceStellarSwirl)
                + attribute.get_value(AttributeName::EnhanceStellarGlimmerReaction);
            let elevate_ss = attribute.get_value(AttributeName::ElevateStellarSwirl);
            let elevate_stellar_glimmer = attribute.get_value(AttributeName::ElevateStellarGlimmerReaction);
            let stellar_glimmer_damage_multiplier = 1.0
                + attribute.get_value(AttributeName::StellarGlimmerReactionDamageMultiplier);
            let ss_crit_rate = attribute.get_value(AttributeName::CriticalStellarSwirl);
            let ss_crit_dmg = attribute.get_value(AttributeName::CriticalDamageStellarSwirl);
            let ss_extra_damage = attribute.get_value(AttributeName::StellarSwirlExtraFixedDmg);
            let em_multiplier = if em > 0.0 { 6.0 * em / (em + 2000.0) } else { 0.0 };
            let total_crit_rate = (critical_rate + ss_crit_rate).min(1.0);
            let total_crit_dmg = critical_damage + ss_crit_dmg + self.extra_critical_damage_stellarswirl;

            let make_damage = |base_multiplier: f64, reaction_element: Element| {
                let base_damage = LEVEL_MULTIPLIER[character_level - 1]
                    * base_multiplier
                    * (1.0 + ss_base_enhance)
                    * (1.0 + em_multiplier + ss_enhance)
                    * stellar_glimmer_damage_multiplier
                    + ss_extra_damage;
                let res_minus = self.extra_res_minus + attribute.get_enemy_res_minus(reaction_element, skill);
                let resistance = enemy.get_resistance_ratio(reaction_element, res_minus);
                DamageResult {
                    critical: base_damage * (1.0 + total_crit_dmg),
                    non_critical: base_damage,
                    expectation: base_damage * (1.0 + total_crit_rate * total_crit_dmg),
                    is_heal: false,
                    is_shield: false,
                } * resistance * (1.0 + elevate_ss + elevate_stellar_glimmer)
            };

            let vortex = self.stellarswirl_vortex_coefficient.clamp(1.0, 6.0);
            let stellar_swirl_base_bonus = attribute.get_value(AttributeName::StellarSwirlBaseMultiplier);
            let cryo_base_multiplier = 2.0
                + if vortex > 2.0 { 1.0 } else { 0.0 };
            let cryo_multiplier = cryo_base_multiplier
                + self.stellarswirl_reaction_cryo_base_bonus
                + stellar_swirl_base_bonus;
            let anemo_multiplier = 0.75 + stellar_swirl_base_bonus;
            (Some(make_damage(anemo_multiplier, Element::Anemo)), Some(make_damage(cryo_multiplier, Element::Cryo)))
        } else {
            (None, None)
        };

        // 直伤月感电（月曜反应）
        let direct_moonelectro_damage = if self.direct_moonelectro_ratio > 0.0 {
            let moonelectro_base_enhance = attribute.get_value(AttributeName::EnhanceMoonelectroBase);
            let moonelectro_enhance = attribute.get_value(AttributeName::EnhanceMoonelectro);
            let moon_reaction_enhance = attribute.get_value(AttributeName::EnhanceMoonReaction);
            let elevate_moonelectro = attribute.get_value(AttributeName::ElevateMoonelectro);
            let elevate_moon_reaction = attribute.get_value(AttributeName::ElevateMoonReaction);
            let moonelectro_extra_fixed_damage = attribute.get_value(AttributeName::MoonelectroExtraFixedDmg);
            
            // EM公式: (6×EM)/(EM+2000)
            let em_multiplier = if em > 0.0 { 6.0 * em / (em + 2000.0) } else { 0.0 };

            // 基础数值计算：如果有显式指定的攻击力/生命值等倍率，则优先使用（适配哥伦比娅等HP缩放角色）
            // 否则退回到默认的攻击力缩放逻辑
            let stat_base = self.ratio_atk * atk + self.ratio_def * def + self.ratio_hp * hp + self.ratio_em * em;
            let final_stat_base = if stat_base > 0.0 { stat_base } else { self.direct_moonelectro_ratio * atk };

            // 直伤月感电 = 3 × final_stat_base × (1+基础提升%) × (1+精通加成+月感电增伤%+月曜反应增伤%) × 月曜造成原本伤害%
            let base_damage = 3.0 * final_stat_base * (1.0 + moonelectro_base_enhance) * (1.0 + em_multiplier + moonelectro_enhance + moon_reaction_enhance) * moon_reaction_dmg_mul;
            let final_damage = base_damage + moonelectro_extra_fixed_damage;
            
            // 使用雷元素抗性
            let electro_res_minus = self.extra_res_minus + attribute.get_enemy_res_minus(Element::Electro, skill);
            let electro_resistance = enemy.get_resistance_ratio(Element::Electro, electro_res_minus);
            
            let total_crit_rate = (critical_rate + moon_reaction_crit_rate).min(1.0);
            let total_crit_dmg = critical_damage + moon_reaction_crit_dmg;

            let dmg = DamageResult {
                critical: final_damage * (1.0 + total_crit_dmg),
                non_critical: final_damage,
                expectation: final_damage * (1.0 + total_crit_dmg * total_crit_rate),
                is_heal: false,
                is_shield: false
            } * electro_resistance * (1.0 + elevate_moonelectro + elevate_moon_reaction);
            Some(dmg)
        } else {
            None
        };

        // 月感电反应（Reaction）
        let moonelectro_damage = if element != Element::Electro && element != Element::Hydro {
            None
        } else {
            let base_multiplier = 1.8;
            let moonelectro_base_enhance = attribute.get_value(AttributeName::EnhanceMoonelectroBase);
            let moonelectro_enhance = attribute.get_value(AttributeName::EnhanceMoonelectro);
            let moon_reaction_enhance = attribute.get_value(AttributeName::EnhanceMoonReaction);
            let elevate_moonelectro = attribute.get_value(AttributeName::ElevateMoonelectro);
            let elevate_moon_reaction = attribute.get_value(AttributeName::ElevateMoonReaction);
            let em_multiplier = if em > 0.0 { (6.0 * em) / (em + 2000.0) } else { 0.0 };
            
            let moonelectro_base_damage = LEVEL_MULTIPLIER[character_level - 1] * base_multiplier * (1.0 + moonelectro_base_enhance) * (1.0 + em_multiplier + moonelectro_enhance + moon_reaction_enhance) * moon_reaction_dmg_mul;
            
            let electro_res_minus = self.extra_res_minus + attribute.get_enemy_res_minus(Element::Electro, skill);
            let electro_resistance = enemy.get_resistance_ratio(Element::Electro, electro_res_minus);
            
            let total_crit_rate = (critical_rate + moon_reaction_crit_rate).min(1.0);
            let total_crit_dmg = critical_damage + moon_reaction_crit_dmg;
            
            let dmg = DamageResult {
                critical: moonelectro_base_damage * (1.0 + total_crit_dmg),
                non_critical: moonelectro_base_damage,
                expectation: moonelectro_base_damage * (1.0 + total_crit_dmg * total_crit_rate),
                is_heal: false,
                is_shield: false
            } * electro_resistance * (1.0 + elevate_moonelectro + elevate_moon_reaction);
            Some(dmg)
        };

        // 直伤月绽放（月曜反应）
        // 公式：直伤月绽放 = [(精通×技能倍率×草露数+基础伤害加成)×(1+基础提升)×(1+反应提升)×(1+伪秘之帷)+额外提升+固定额外伤害]×抗性区×(1+暴伤)×(1+擢升)
        // 暴击系统：使用角色暴击 + 月绽放专属暴击（叠加）
        let direct_moonbloom_damage = if self.direct_moonbloom_ratio > 0.0 {
            let moonbloom_base_enhance = attribute.get_value(AttributeName::EnhanceMoonbloomBase);
            let moonbloom_enhance = attribute.get_value(AttributeName::EnhanceMoonbloom);
            let moon_reaction_enhance = attribute.get_value(AttributeName::EnhanceMoonReaction);
            let moonbloom_veil_enhance = attribute.get_value(AttributeName::EnhanceMoonbloomVeil);
            let moonbloom_base_damage_bonus = attribute.get_value(AttributeName::MoonbloomExtraDmg);
            let moonbloom_extra_fixed_damage = attribute.get_value(AttributeName::MoonbloomExtraFixedDmg);
            let elevate_moonbloom = attribute.get_value(AttributeName::ElevateMoonbloom);
            let elevate_moon_reaction = attribute.get_value(AttributeName::ElevateMoonReaction);
            
            // 月绽放专属暴击属性（可与角色暴击叠加）
            let moonbloom_crit_rate = attribute.get_value(AttributeName::CriticalMoonbloom);
            let moonbloom_crit_dmg = attribute.get_value(AttributeName::CriticalDamageMoonbloom);
            
            // 总暴击率 = 角色暴击率 + 通用月曜反应暴击率 + 月绽放专属暴击率
            let total_crit_rate = (critical_rate + moon_reaction_crit_rate + moonbloom_crit_rate).min(1.0);
            // 总暴击伤害 = 角色暴击伤害 + 通用月曜反应暴击伤害 + 月绽放专属暴击伤害
            let total_crit_dmg = critical_damage + moon_reaction_crit_dmg + moonbloom_crit_dmg;
            
            // EM公式: (6×EM)/(EM+2000)
            let em_formula = if em > 0.0 { 6.0 * em / (em + 2000.0) } else { 0.0 };
            
            // 反应提升 = EM公式 + 月绽放增伤% + 月曜反应增伤%
            let reaction_enhance = em_formula + moonbloom_enhance + moon_reaction_enhance;
            
            // 基础数值计算：如果有显式指定的攻击力/生命值等倍率，则优先使用
            let stat_base = self.ratio_atk * atk + self.ratio_def * def + self.ratio_hp * hp + self.ratio_em * em;
            let final_stat_base = if stat_base > 0.0 { stat_base } else { em * self.direct_moonbloom_ratio };

            // 直伤月绽放基础 = (计算所得基础 × 草露数 + 基础伤害加成) × (1+基础提升%) × (1+反应提升%) × (1+伪秘之帷%) × 月曜造成原本伤害%
            let direct_moonbloom_base = (final_stat_base * self.grass_count + moonbloom_base_damage_bonus) * 
                (1.0 + moonbloom_base_enhance) * (1.0 + reaction_enhance) * (1.0 + moonbloom_veil_enhance) * moon_reaction_dmg_mul;
            
            // 额外提升：基于元素精通的百分比（如新角色技能提供的 222.24% EM）
            let extra_damage = em * self.direct_moonbloom_extra_em_ratio;
            
            // 最终直伤 = (直伤基础+额外提升+固定额外伤害)
            let final_damage = direct_moonbloom_base + extra_damage + moonbloom_extra_fixed_damage;
            
            // 使用草元素抗性
            let dendro_res_minus = self.extra_res_minus + attribute.get_enemy_res_minus(Element::Dendro, skill);
            let dendro_resistance = enemy.get_resistance_ratio(Element::Dendro, dendro_res_minus);
            
            let dmg = DamageResult {
                critical: final_damage * (1.0 + total_crit_dmg),
                non_critical: final_damage,
                expectation: final_damage * (1.0 + total_crit_dmg * total_crit_rate),
                is_heal: false,
                is_shield: false
            } * dendro_resistance * (1.0 + elevate_moonbloom + elevate_moon_reaction);
            
            Some(dmg)
        } else {
            None
        };

        // 直伤月结晶
        let direct_mooncrystallize_damage = if self.direct_mooncrystallize_ratio > 0.0 {
            let mooncrystallize_base_enhance = attribute.get_value(AttributeName::EnhanceMoonCrystallizeBase);
            let mooncrystallize_enhance = attribute.get_value(AttributeName::EnhanceMoonCrystallize);
            let moon_reaction_enhance = attribute.get_value(AttributeName::EnhanceMoonReaction);
            let mooncrystallize_extra_base = attribute.get_value(AttributeName::MoonCrystallizeExtraDmg);
            let mooncrystallize_extra_fixed = attribute.get_value(AttributeName::MoonCrystallizeExtraFixedDmg);
            let elevate_mooncrystallize = attribute.get_value(AttributeName::ElevateMoonCrystallize);
            let elevate_moon_reaction = attribute.get_value(AttributeName::ElevateMoonReaction);

            let em_multiplier = if em > 0.0 { 6.0 * em / (em + 2000.0) } else { 0.0 };

            // 基础数值计算
            let stat_base = self.ratio_atk * atk + self.ratio_def * def + self.ratio_hp * hp + self.ratio_em * em;
            let final_stat_base = if stat_base > 0.0 { stat_base } else { self.direct_mooncrystallize_ratio * atk };

            // 额外提升：基于元素精通的百分比
            let extra_em_ratio = attribute.get_value(AttributeName::ExtraDmgMoonCrystallizeRatioEM);
            let extra_em_damage = em * (extra_em_ratio + self.direct_mooncrystallize_extra_em_ratio);

            // 额外提升：基于防御力的百分比
            let extra_def_ratio = attribute.get_value(AttributeName::ExtraDmgMoonCrystallizeRatioDEF);
            let extra_def_damage = def * (extra_def_ratio + self.direct_mooncrystallize_extra_def_ratio);

            // 直伤月结晶基础 = (1.6 * final_stat_base + 额外基础) * (1+基础提升%) * (1+精通加成+月结晶增伤%+月曜反应增伤% + 技能特有月结晶增伤%) * 月曜造成原本伤害%
            let direct_mooncrystallize_base = (1.6 * final_stat_base + mooncrystallize_extra_base) * 
                (1.0 + mooncrystallize_base_enhance) * (1.0 + em_multiplier + mooncrystallize_enhance + moon_reaction_enhance + self.extra_enhance_direct_mooncrystallize) * moon_reaction_dmg_mul;

            // 最终直伤 = 直伤基础 + EM倍率额外伤害 + DEF倍率额外伤害 + 固定额外伤害 + builder层级额外固定伤害
            let final_damage = direct_mooncrystallize_base + extra_em_damage + extra_def_damage + mooncrystallize_extra_fixed + self.extra_mooncrystallize_fixed;

            let geo_res_minus = self.extra_res_minus + attribute.get_enemy_res_minus(Element::Geo, skill);
            let geo_resistance = enemy.get_resistance_ratio(Element::Geo, geo_res_minus);

            let mooncrystallize_crit_rate = attribute.get_value(AttributeName::CriticalMoonCrystallize);
            let mooncrystallize_crit_dmg = attribute.get_value(AttributeName::CriticalDamageMoonCrystallize);
            let total_crit_rate = (critical_rate + moon_reaction_crit_rate + mooncrystallize_crit_rate).min(1.0);
            let total_crit_dmg = critical_damage + moon_reaction_crit_dmg + mooncrystallize_crit_dmg + self.extra_direct_mooncrystallize_critical_damage;

            let dmg = DamageResult {
                critical: final_damage * (1.0 + total_crit_dmg),
                non_critical: final_damage,
                expectation: final_damage * (1.0 + total_crit_dmg * total_crit_rate),
                is_heal: false,
                is_shield: false
            } * geo_resistance * (1.0 + elevate_mooncrystallize + elevate_moon_reaction);
            Some(dmg)
        } else {
            None
        };

        // 月结晶反应
        let mooncrystallize_damage = if element != Element::Geo {
            None
        } else {
            let base_multiplier = 0.96;
            let mooncrystallize_base_enhance = attribute.get_value(AttributeName::EnhanceMoonCrystallizeBase);
            let mooncrystallize_enhance = attribute.get_value(AttributeName::EnhanceMoonCrystallize);
            let moon_reaction_enhance = attribute.get_value(AttributeName::EnhanceMoonReaction);
            let mooncrystallize_extra_fixed = attribute.get_value(AttributeName::MoonCrystallizeExtraFixedDmg);
            let elevate_mooncrystallize = attribute.get_value(AttributeName::ElevateMoonCrystallize);
            let elevate_moon_reaction = attribute.get_value(AttributeName::ElevateMoonReaction);
            let em_multiplier = if em > 0.0 { (6.0 * em) / (em + 2000.0) } else { 0.0 };

            let mooncrystallize_base_damage = LEVEL_MULTIPLIER[character_level - 1] * base_multiplier * (1.0 + mooncrystallize_base_enhance) * (1.0 + em_multiplier + mooncrystallize_enhance + moon_reaction_enhance) * moon_reaction_dmg_mul;

            // 最终伤害 = 反应基础伤害 + 固定额外伤害 + builder层级额外固定伤害
            let final_damage = mooncrystallize_base_damage + mooncrystallize_extra_fixed + self.extra_mooncrystallize_fixed;

            let geo_res_minus = self.extra_res_minus + attribute.get_enemy_res_minus(Element::Geo, skill);
            let geo_resistance = enemy.get_resistance_ratio(Element::Geo, geo_res_minus);

            let mooncrystallize_crit_rate = attribute.get_value(AttributeName::CriticalMoonCrystallize);
            let mooncrystallize_crit_dmg = attribute.get_value(AttributeName::CriticalDamageMoonCrystallize);
            let total_crit_rate = (critical_rate + moon_reaction_crit_rate + mooncrystallize_crit_rate).min(1.0);
            let total_crit_dmg = critical_damage + moon_reaction_crit_dmg + mooncrystallize_crit_dmg;

            let dmg = DamageResult {
                critical: final_damage * (1.0 + total_crit_dmg),
                non_critical: final_damage,
                expectation: final_damage * (1.0 + total_crit_dmg * total_crit_rate),
                is_heal: false,
                is_shield: false
            } * geo_resistance * (1.0 + elevate_mooncrystallize + elevate_moon_reaction);
            Some(dmg)
        };

        // 直伤星超导（星超导反应）
        // 公式：直伤星超导 = 星超导基础倍率 × 基础数值 × (1+基础提升%) × [1 + (6×EM/(EM+2000)) + 星超导增伤%] × 抗性系数 × 暴击区 × (1+擢升%)
        // 伤害元素由触发技能决定：雷元素技能用雷抗，否则用冰抗（默认冰）
        let direct_stellarconduct_damage = if self.direct_stellarconduct_ratio > 0.0 {
            let sc_base_enhance = attribute.get_value(AttributeName::EnhanceStellarConductBase);
            let sc_enhance = attribute.get_value(AttributeName::EnhanceStellarConduct)
                + attribute.get_value(AttributeName::EnhanceStellarGlimmerReaction);
            let elevate_sc = attribute.get_value(AttributeName::ElevateStellarConduct);
            let elevate_stellar_glimmer = attribute.get_value(AttributeName::ElevateStellarGlimmerReaction);
            let stellar_glimmer_damage_multiplier = 1.0
                + attribute.get_value(AttributeName::StellarGlimmerReactionDamageMultiplier);
            let sc_extra_fixed_damage = attribute.get_value(AttributeName::StellarConductExtraFixedDmg);
            let sc_crit_rate = attribute.get_value(AttributeName::CriticalStellarConduct);
            let sc_crit_dmg = attribute.get_value(AttributeName::CriticalDamageStellarConduct);

            // EM公式: (6×EM)/(EM+2000)
            let em_multiplier = if em > 0.0 { 6.0 * em / (em + 2000.0) } else { 0.0 };

            // 基础数值计算：如有显式指定的攻击力/生命/防御/精通倍率则优先使用，否则退回攻击力缩放
            let stat_base = self.ratio_atk * atk + self.ratio_def * def + self.ratio_hp * hp + self.ratio_em * em;
            let final_stat_base = if stat_base > 0.0 { stat_base } else { self.direct_stellarconduct_ratio * atk };

            let base_multiplier = self.direct_stellarconduct_base
                + self.direct_stellarconduct_base_bonus
                + attribute.get_value(AttributeName::StellarConductBaseMultiplier);
            let base_damage = (base_multiplier * final_stat_base + self.extra_direct_stellarconduct_damage) * (1.0 + sc_base_enhance)
                * (1.0 + em_multiplier + sc_enhance + self.extra_enhance_direct_stellarconduct) * stellar_glimmer_damage_multiplier;
            let final_damage = base_damage + sc_extra_fixed_damage;

            // 伤害元素：雷元素技能用雷抗，否则用冰抗（默认冰）
            let sc_element = if element == Element::Electro { Element::Electro } else { Element::Cryo };
            let sc_res_minus = self.extra_res_minus + attribute.get_enemy_res_minus(sc_element, skill);
            let sc_resistance = enemy.get_resistance_ratio(sc_element, sc_res_minus);

            let total_crit_rate = (critical_rate + sc_crit_rate + self.extra_critical_stellarconduct).min(1.0);
            let total_crit_dmg = critical_damage + sc_crit_dmg + self.extra_critical_damage_stellarconduct;

            let dmg = DamageResult {
                critical: final_damage * (1.0 + total_crit_dmg),
                non_critical: final_damage,
                expectation: final_damage * (1.0 + total_crit_dmg * total_crit_rate),
                is_heal: false,
                is_shield: false
            } * sc_resistance * (1.0 + elevate_sc + elevate_stellar_glimmer);
            Some(dmg)
        } else {
            None
        };

        // 直伤星扩散；此分支不计算反应星扩散·风或反应星扩散·冰
        // 公式：直伤星扩散 = 星扩散基础倍率 × 基础数值 × (1+基础提升%) × [1 + (6×EM/(EM+2000)) + 星扩散增伤%] × 抗性系数 × 暴击区 × (1+擢升%)
        // 伤害元素：暂沿用造成该直伤的技能元素；反应星扩散的风伤与冰伤需由独立分支计算
        let direct_stellarswirl_damage = if self.direct_stellarswirl_ratio > 0.0 {
            let ss_base_enhance = attribute.get_value(AttributeName::EnhanceStellarSwirlBase);
            let ss_enhance = attribute.get_value(AttributeName::EnhanceStellarSwirl)
                + attribute.get_value(AttributeName::EnhanceStellarGlimmerReaction);
            let elevate_ss = attribute.get_value(AttributeName::ElevateStellarSwirl);
            let elevate_stellar_glimmer = attribute.get_value(AttributeName::ElevateStellarGlimmerReaction);
            let stellar_glimmer_damage_multiplier = 1.0
                + attribute.get_value(AttributeName::StellarGlimmerReactionDamageMultiplier);
            let ss_extra_fixed_damage = attribute.get_value(AttributeName::StellarSwirlExtraFixedDmg);
            let ss_crit_rate = attribute.get_value(AttributeName::CriticalStellarSwirl);
            let ss_crit_dmg = attribute.get_value(AttributeName::CriticalDamageStellarSwirl);

            // EM公式: (6×EM)/(EM+2000)
            let em_multiplier = if em > 0.0 { 6.0 * em / (em + 2000.0) } else { 0.0 };

            // 基础数值计算：如有显式指定的攻击力/生命/防御/精通倍率则优先使用，否则退回攻击力缩放
            let stat_base = self.ratio_atk * atk + self.ratio_def * def + self.ratio_hp * hp + self.ratio_em * em;
            let final_stat_base = if stat_base > 0.0 { stat_base } else { self.direct_stellarswirl_ratio * atk };

            let direct_stellarswirl_base = self.direct_stellarswirl_base
                + attribute.get_value(AttributeName::StellarSwirlBaseMultiplier);
            let base_damage = (direct_stellarswirl_base * final_stat_base + self.extra_direct_stellarswirl_damage) * (1.0 + ss_base_enhance)
                * (1.0 + em_multiplier + ss_enhance + self.extra_enhance_direct_stellarswirl) * stellar_glimmer_damage_multiplier;
            let final_damage = base_damage + ss_extra_fixed_damage;

            // 伤害元素：沿用触发技能自身的元素属性
            let ss_element = element;
            let ss_res_minus = self.extra_res_minus + attribute.get_enemy_res_minus(ss_element, skill);
            let ss_resistance = enemy.get_resistance_ratio(ss_element, ss_res_minus);

            let total_crit_rate = (critical_rate + ss_crit_rate).min(1.0);
            let total_crit_dmg = critical_damage + ss_crit_dmg + self.extra_critical_damage_stellarswirl;

            let dmg = DamageResult {
                critical: final_damage * (1.0 + total_crit_dmg),
                non_critical: final_damage,
                expectation: final_damage * (1.0 + total_crit_dmg * total_crit_rate),
                is_heal: false,
                is_shield: false
            } * ss_resistance * (1.0 + elevate_ss + elevate_stellar_glimmer);
            Some(dmg)
        } else {
            None
        };

        SimpleDamageResult {
            normal: normal_damage,
            melt: melt_damage,
            vaporize: vaporize_damage,
            spread: spread_damage,
            aggravate: aggravate_damage,
            direct_moonelectro: direct_moonelectro_damage,
            direct_moonbloom: direct_moonbloom_damage,
            direct_mooncrystallize: direct_mooncrystallize_damage,
            direct_stellarconduct: direct_stellarconduct_damage,
            direct_stellarswirl: direct_stellarswirl_damage,
            stellarswirl_anemo: stellarswirl_anemo_damage,
            stellarswirl_cryo: stellarswirl_cryo_damage,
            moonelectro: moonelectro_damage,
            mooncrystallize: mooncrystallize_damage,
            is_shield: false,
            is_heal: false,
        }
    }

    fn heal(&self, attribute: &Self::AttributeType) -> Self::Result {
        let atk = attribute.get_atk() + self.extra_atk;
        let def = attribute.get_def() + self.extra_def;
        let hp = attribute.get_hp() + self.extra_hp;

        let base = self.ratio_def * def + self.ratio_hp * hp + self.ratio_atk * atk + self.extra_damage;

        let healing_bonus = attribute.get_value(AttributeName::HealingBonus);
        let heal_value = base * (1.0 + healing_bonus);
        let result = {
            DamageResult {
                critical: heal_value,
                non_critical: heal_value,
                expectation: heal_value,
                is_heal: true,
                is_shield: false
            }
        };
        return SimpleDamageResult {
            normal: result,
            melt: None,
            vaporize: None,
            spread: None,
            aggravate: None,
            direct_moonelectro: None,
            direct_moonbloom: None,
            direct_mooncrystallize: None,
            direct_stellarconduct: None,
            direct_stellarswirl: None,
            stellarswirl_anemo: None,
            stellarswirl_cryo: None,
            moonelectro: None,
            mooncrystallize: None,
            is_heal: true,
            is_shield: false,
        };
    }

    fn shield(&self, attribute: &Self::AttributeType, element: Element) -> Self::Result {
        let atk = attribute.get_atk() + self.extra_atk;
        let def = attribute.get_def() + self.extra_def;
        let hp = attribute.get_hp() + self.extra_hp;

        let base = self.ratio_def * def + self.ratio_hp * hp + self.ratio_atk * atk + self.extra_damage;

        let shield_strength = attribute.get_value(AttributeName::ShieldStrength);
        let absorption_effect = if element == Element::Geo { 1.5 } else { 1.0 };
        let shield_value = base * (1.0 + shield_strength) * (1.0 + self.extra_independent_multiplier) * absorption_effect;
        let result = {
            DamageResult {
                critical: shield_value,
                non_critical: shield_value,
                expectation: shield_value,
                is_heal: false,
                is_shield: true
            }
        };
        return SimpleDamageResult {
            normal: result,
            melt: None,
            vaporize: None,
            spread: None,
            aggravate: None,
            direct_moonelectro: None,
            direct_moonbloom: None,
            direct_mooncrystallize: None,
            direct_stellarconduct: None,
            direct_stellarswirl: None,
            stellarswirl_anemo: None,
            stellarswirl_cryo: None,
            moonelectro: None,
            mooncrystallize: None,
            is_shield: true,
            is_heal: false,
        };
    }
}

impl SimpleDamageBuilder {
    pub fn new(ratio_atk: f64, ratio_def: f64, ratio_hp: f64) -> SimpleDamageBuilder {
        SimpleDamageBuilder {
            extra_damage: 0.0,
            extra_critical_rate: 0.0,
            extra_critical_damage: 0.0,
            extra_bonus: 0.0,
            ratio_atk,
            ratio_hp,
            extra_enhance_melt: 0.0,
            ratio_def,
            ratio_em: 0.0,
            extra_atk: 0.0,

            extra_def: 0.0,
            extra_hp: 0.0,
            extra_def_minus: 0.0,
            extra_def_penetration: 0.0,
            extra_res_minus: 0.0,
            extra_independent_multiplier: 0.0,

            enhance_melt: 0.0,
            enhance_vaporize: 0.0,
            extra_enhance_vaporize: 0.0,
            extra_enhance_direct_mooncrystallize: 0.0,
            extra_em: 0.0,

            direct_moonelectro_ratio: 0.0,
            direct_moonbloom_ratio: 0.0,
            direct_mooncrystallize_ratio: 0.0,
            direct_mooncrystallize_extra_em_ratio: 0.0,
            direct_mooncrystallize_extra_def_ratio: 0.0,
            extra_mooncrystallize_fixed: 0.0,
            extra_direct_mooncrystallize_critical_damage: 0.0,
            direct_moonbloom_extra_em_ratio: 0.0,
            grass_count: 1.0,  // 默认草露数为1

            direct_stellarconduct_ratio: 0.0,
            extra_direct_stellarconduct_damage: 0.0,
            extra_enhance_direct_stellarconduct: 0.0,
            direct_stellarconduct_base: 1.0,
            direct_stellarconduct_base_bonus: 0.0,
            extra_critical_stellarconduct: 0.0,
            extra_critical_damage_stellarconduct: 0.0,

            direct_stellarswirl_ratio: 0.0,
            extra_direct_stellarswirl_damage: 0.0,
            extra_enhance_direct_stellarswirl: 0.0,
            direct_stellarswirl_base: 1.0,
            stellarswirl_reaction_cryo_base_bonus: 0.0,
            extra_critical_damage_stellarswirl: 0.0,
            stellarswirl_vortex_coefficient: 1.0,
        }
    }

    // pub fn damage_without_attribute(&self, enemy: &Enemy) -> <SimpleDamageBuilder as DamageBuilder>::Result {
    //     let atk = self.extra_atk;
    //     let def = self.extra_def;
    //     let hp = self.extra_hp;
    //
    //     let base
    //         = self.ratio_def * def
    //         + self.ratio_hp * hp
    //         + self.ratio_atk * atk
    //         + self.extra_damage;
    //
    //     let bonus = self.extra_bonus;
    //
    //     let critical_rate = self.extra_critical_rate;
    //     let critical_rate = critical_rate.clamp(0.0, 1.0);
    //
    //     let critical_damage = self.extra_critical_damage;
    //
    //     let def_minus = self.extra_def_minus;
    //     let def_penetration = self.extra_def_penetration;
    //     let defensive_ratio = enemy.get_defensive_ratio(character_level, def_minus, def_penetration);
    //     let res_minus = self.extra_res_minus;
    //     let resistance_ratio = enemy.get_resistance_ratio(element, res_minus);
    //
    //     let normal_damage = DamageResult {
    //         critical: base * (1.0 + bonus) * (1.0 + critical_damage),
    //         non_critical: base * (1.0 + bonus),
    //         expectation: base * (1.0 + bonus) * (1.0 + critical_damage * critical_rate),
    //         is_heal: false,
    //         is_shield: false
    //     } * (defensive_ratio * resistance_ratio);
    //
    //     let em = self.extra_em;
    //     let em_amp = Reaction::amp(em);
    //
    //     let melt_damage = if element != Element::Pyro && element != Element::Cryo {
    //         None
    //     } else {
    //         let reaction_ratio = if element == Element::Pyro { 2.0 } else { 1.5 };
    //         let enhance = em_amp + self.extra_enhance_melt;
    //         Some(normal_damage * (reaction_ratio * (1.0 + enhance)))
    //     };
    //
    //     let vaporize_damage = if element != Element::Pyro && element != Element::Hydro {
    //         None
    //     } else {
    //         let reaction_ratio = if element == Element::Pyro { 1.5 } else { 2.0 };
    //         let enhance = em_amp + self.extra_enhance_vaporize;
    //         Some(normal_damage * (reaction_ratio * (1.0 + enhance)))
    //     };
    //
    //     SimpleDamageResult {
    //         normal: normal_damage,
    //         melt: melt_damage,
    //         vaporize: vaporize_damage,
    //         is_shield: false,
    //         is_heal: false,
    //     }
    // }
}
