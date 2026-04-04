use wasm_bindgen::prelude::*;
use std::collections::HashMap;
use serde::{Serialize, Deserialize};
use crate::attribute::{Attribute, AttributeName, AttributeCommon};
use crate::attribute::complicated_attribute_graph::ComplicatedAttributeGraph;
use crate::common::{Element, SkillType};
use crate::common::reaction_type::TransformativeType;
use crate::enemies::Enemy;
use crate::damage::level_coefficient::{LEVEL_MULTIPLIER, CRYSTALLIZE_BASE};

#[wasm_bindgen]
pub struct TransformativeDamage {
    pub swirl_cryo: f64,
    pub swirl_hydro: f64,
    pub swirl_pyro: f64,
    pub swirl_electro: f64,
    pub overload: f64,
    pub electro_charged: f64,
    pub shatter: f64,
    pub superconduct: f64,
    pub bloom: f64,
    pub hyperbloom: f64,
    pub burgeon: f64,
    pub burning: f64,
    pub crystallize: f64,
    pub moonelectro: f64,
    pub moonbloom: f64,
    pub mooncrystallize: f64,
    pub direct_moonelectro: f64,
    pub direct_moonbloom: f64,
    pub direct_mooncrystallize: f64,
}

/// 绽放反应伤害详细构成(用于前端显示)
#[derive(Debug, Serialize, Deserialize)]
pub struct BloomDamageDetail {
    pub bloom: f64,                                    // 绽放最终伤害(期望)
    pub hyperbloom: f64,                               // 超绽放最终伤害(期望)
    pub burgeon: f64,                                  // 烈绽放最终伤害(期望)
    pub bloom_base: f64,                               // 绽放剧变基础伤害
    pub hyperbloom_base: f64,                          // 超绽放剧变基础伤害
    pub burgeon_base: f64,                             // 烈绽放剧变基础伤害
    pub extra_damage_ratio: HashMap<String, f64>,      // 额外提升倍率组成(基于EM,三个反应共用)
    pub em: f64,                                       // 元素精通
    pub em_bonus: f64,                                 // 元素精通加成
    pub bloom_enhance: HashMap<String, f64>,           // 绽放增伤组成
    pub hyperbloom_enhance: HashMap<String, f64>,      // 超绽放增伤组成
    pub burgeon_enhance: HashMap<String, f64>,         // 烈绽放增伤组成
    pub bloom_crit_rate: f64,                          // 绽放专属暴击率
    pub bloom_crit_damage: f64,                        // 绽放专属暴击伤害
}

#[inline]
fn get_reaction_coefficient(t: TransformativeType) -> f64 {
    use TransformativeType::*;
    match t {
        Burgeon | Hyperbloom => 3.0,
        Overload | Bloom => 2.0,
        Superconduct => 0.5,
        SwirlHydro | SwirlElectro | SwirlCryo | SwirlPyro => 0.6,
        ElectroCharged => 1.2,
        Shatter => 1.5,
        Burning => 0.25,
    }
}

#[inline]
pub fn get_transformative_base(level: usize, t: TransformativeType) -> f64 {
    LEVEL_MULTIPLIER[level - 1] * get_reaction_coefficient(t)
}

#[inline]
pub fn get_em_bonus(em: f64) -> f64 {
    16.0 * em / (em + 2000.0)
}

pub fn transformative_damage_simple(level: usize, em: f64, enemy: &Enemy) -> TransformativeDamage {
    let base_swirl = get_transformative_base(level, TransformativeType::SwirlPyro);

    let base_overload = get_transformative_base(level, TransformativeType::Overload);
    let base_superconduct = get_transformative_base(level, TransformativeType::Superconduct);
    let base_shatter = get_transformative_base(level, TransformativeType::Shatter);
    let base_electro_charged = get_transformative_base(level, TransformativeType::ElectroCharged);
    let base_bloom = get_transformative_base(level, TransformativeType::Bloom);
    let base_hyperbloom = get_transformative_base(level, TransformativeType::Hyperbloom);
    let base_burgeon = base_hyperbloom;
    let base_burning = get_transformative_base(level, TransformativeType::Burning);

    let em_bonus = get_em_bonus(em);

    let res_ratio_pyro = enemy.get_resistance_ratio(Element::Pyro, 0.0);
    let res_ratio_cryo = enemy.get_resistance_ratio(Element::Cryo, 0.0);
    let res_ratio_electro = enemy.get_resistance_ratio(Element::Electro, 0.0);
    let res_ratio_hydro = enemy.get_resistance_ratio(Element::Hydro, 0.0);
    let res_ratio_physical = enemy.get_resistance_ratio(Element::Physical, 0.0);
    let res_ratio_dendro = enemy.get_resistance_ratio(Element::Dendro, 0.0);

    let dmg_swirl_pyro = base_swirl * res_ratio_pyro * (1.0 + em_bonus);
    let dmg_swirl_cryo = base_swirl * res_ratio_cryo * (1.0 + em_bonus);
    let dmg_swirl_electro = base_swirl * res_ratio_electro * (1.0 + em_bonus);
    let dmg_swirl_hydro = base_swirl * res_ratio_hydro * (1.0 + em_bonus);
    let dmg_overload = base_overload * res_ratio_pyro * (1.0 + em_bonus);
    let dmg_superconduct = base_superconduct * res_ratio_cryo * (1.0 + em_bonus);
    let dmg_shatter = base_shatter * res_ratio_physical * (1.0 + em_bonus);
    let dmg_electro_charged = base_electro_charged * res_ratio_electro * (1.0 + em_bonus);
    let dmg_bloom = base_bloom * res_ratio_dendro * (1.0 + em_bonus);
    let dmg_hyperbloom = base_hyperbloom * res_ratio_dendro * (1.0 + em_bonus);
    let dmg_burgeon = base_burgeon * res_ratio_dendro * (1.0 + em_bonus);
    let dmg_burning = base_burning * res_ratio_pyro * (1.0 + em_bonus);
    let shield_crystallize = CRYSTALLIZE_BASE[level - 1] * (1.0 + 40.0 / 9.0 * em / (em + 1400.0));


    TransformativeDamage {
        swirl_cryo: dmg_swirl_cryo,
        swirl_hydro: dmg_swirl_hydro,
        swirl_pyro: dmg_swirl_pyro,
        swirl_electro: dmg_swirl_electro,
        overload: dmg_overload,
        electro_charged: dmg_electro_charged,
        shatter: dmg_shatter,
        superconduct: dmg_superconduct,
        bloom: dmg_bloom,
        hyperbloom: dmg_hyperbloom,
        burgeon: dmg_burgeon,
        burning: dmg_burning,
        crystallize: shield_crystallize,
        moonelectro: 0.0,
        moonbloom: 0.0,
        mooncrystallize: 0.0,
        direct_moonelectro: 0.0,
        direct_moonbloom: 0.0,
        direct_mooncrystallize: 0.0,
    }
}

pub fn transformative_damage<A: Attribute>(level: usize, attribute: &A, enemy: &Enemy) -> TransformativeDamage {
    let enhance_base = attribute.get_value(AttributeName::EnhanceSwirlBase);
    let enhance_swirl_pyro = attribute.get_value(AttributeName::EnhanceSwirlPyro) + enhance_base;
    let enhance_swirl_cryo = attribute.get_value(AttributeName::EnhanceSwirlCryo) + enhance_base;
    let enhance_swirl_electro = attribute.get_value(AttributeName::EnhanceSwirlElectro) + enhance_base;
    let enhance_swirl_hydro = attribute.get_value(AttributeName::EnhanceSwirlHydro) + enhance_base;
    let enhance_overload = attribute.get_value(AttributeName::EnhanceOverload);
    let enhance_superconduct = attribute.get_value(AttributeName::EnhanceSuperconduct);
    let enhance_shatter = attribute.get_value(AttributeName::EnhanceShatter);
    let enhance_electro_charged = attribute.get_value(AttributeName::EnhanceElectroCharged);
    let enhance_bloom = attribute.get_value(AttributeName::EnhanceBloom);
    let enhance_hyperbloom = attribute.get_value(AttributeName::EnhanceHyperbloom);
    let enhance_burgeon = attribute.get_value(AttributeName::EnhanceBurgeon);
    let enhance_burning = attribute.get_value(AttributeName::EnhanceBurning);

    // 额外伤害提升：基于元素精通的倍率（如苍色祷歌）
    let extra_bloom_ratio = attribute.get_value(AttributeName::ExtraDmgBloomRatioEM);
    let extra_hyperbloom_ratio = attribute.get_value(AttributeName::ExtraDmgHyperbloomRatioEM);
    let extra_burgeon_ratio = attribute.get_value(AttributeName::ExtraDmgBurgeonRatioEM);
    
    // 固定伤害加成（如苍色祷歌buff供队友使用）
    let extra_bloom_dmg = attribute.get_value(AttributeName::BloomExtraDmg);
    let extra_hyperbloom_dmg = attribute.get_value(AttributeName::HyperbloomExtraDmg);
    let extra_burgeon_dmg = attribute.get_value(AttributeName::BurgeonExtraDmg);

    let base_swirl = get_transformative_base(level, TransformativeType::SwirlPyro);

    // introduced by Yumemizuki Mizuki C1
    let swirl_extra_dmg = attribute.get_value(AttributeName::SwirlExtraDmg);

    let base_overload = get_transformative_base(level, TransformativeType::Overload);
    let base_superconduct = get_transformative_base(level, TransformativeType::Superconduct);
    let base_shatter = get_transformative_base(level, TransformativeType::Shatter);
    let base_electro_charged = get_transformative_base(level, TransformativeType::ElectroCharged);
    let base_bloom = get_transformative_base(level, TransformativeType::Bloom);
    let base_hyperbloom = get_transformative_base(level, TransformativeType::Hyperbloom);
    let base_burgeon = base_hyperbloom;
    let base_burning = get_transformative_base(level, TransformativeType::Burning);

    let em = attribute.get_em_all();
    let em_bonus = get_em_bonus(em);

    // skill type is not used, thus passing normal attack
    let res_pyro = attribute.get_enemy_res_minus(Element::Pyro, SkillType::NormalAttack);
    let res_cryo = attribute.get_enemy_res_minus(Element::Cryo, SkillType::NormalAttack);
    let res_electro = attribute.get_enemy_res_minus(Element::Electro, SkillType::NormalAttack);
    let res_hydro = attribute.get_enemy_res_minus(Element::Hydro, SkillType::NormalAttack);
    let res_physical = attribute.get_enemy_res_minus(Element::Physical, SkillType::NormalAttack);
    let res_dendro = attribute.get_enemy_res_minus(Element::Dendro, SkillType::NormalAttack);

    let res_ratio_pyro = enemy.get_resistance_ratio(Element::Pyro, res_pyro);
    let res_ratio_cryo = enemy.get_resistance_ratio(Element::Cryo, res_cryo);
    let res_ratio_electro = enemy.get_resistance_ratio(Element::Electro, res_electro);
    let res_ratio_hydro = enemy.get_resistance_ratio(Element::Hydro, res_hydro);
    let res_ratio_physical = enemy.get_resistance_ratio(Element::Physical, res_physical);
    let res_ratio_dendro = enemy.get_resistance_ratio(Element::Dendro, res_dendro);

    let dmg_swirl_pyro = (base_swirl * (1.0 + em_bonus + enhance_swirl_pyro) + swirl_extra_dmg) * res_ratio_pyro;
    let dmg_swirl_cryo = (base_swirl * (1.0 + em_bonus + enhance_swirl_cryo) + swirl_extra_dmg) * res_ratio_cryo;
    let dmg_swirl_electro = (base_swirl * (1.0 + em_bonus + enhance_swirl_electro) + swirl_extra_dmg) * res_ratio_electro;
    let dmg_swirl_hydro = (base_swirl * (1.0 + em_bonus + enhance_swirl_hydro) + swirl_extra_dmg) * res_ratio_hydro;
    let dmg_overload = base_overload * res_ratio_pyro * (1.0 + em_bonus + enhance_overload);
    let dmg_superconduct = base_superconduct * res_ratio_cryo * (1.0 + em_bonus + enhance_superconduct);
    let dmg_shatter = base_shatter * res_ratio_physical * (1.0 + em_bonus + enhance_shatter);
    let dmg_electro_charged = base_electro_charged * res_ratio_electro * (1.0 + em_bonus + enhance_electro_charged);
    
    // 绽放/超绽放/烈绽放：正确的公式
    // 剧变基础 = 等级倍率 × 反应系数 × (1 + EM加成 + 反应增伤%)
    // 额外提升 = EM × 额外提升倍率
    // 最终伤害 = (剧变基础 + 额外提升) × 抗性系数 × (1 + 专属暴击率 × 专属暴击伤害)
    let bloom_base = base_bloom * (1.0 + em_bonus + enhance_bloom);
    let hyperbloom_base = base_hyperbloom * (1.0 + em_bonus + enhance_hyperbloom);
    let burgeon_base = base_burgeon * (1.0 + em_bonus + enhance_burgeon);
    
    // 获取专属暴击率和暴击伤害(如菈乌玛天赋2初辉)
    let bloom_crit_rate = attribute.get_value(AttributeName::CriticalBloom).min(1.0);
    let bloom_crit_damage = attribute.get_value(AttributeName::CriticalDamageBloom);
    
    // 计算期望伤害(包含暴击)
    // 公式：(基础 + EM×倍率 + 固定加成) × 抗性 × (1 + 暴击率×暴击伤害)
    let dmg_bloom = (bloom_base + em * extra_bloom_ratio + extra_bloom_dmg) * res_ratio_dendro * (1.0 + bloom_crit_rate * bloom_crit_damage);
    let dmg_hyperbloom = (hyperbloom_base + em * extra_hyperbloom_ratio + extra_hyperbloom_dmg) * res_ratio_dendro * (1.0 + bloom_crit_rate * bloom_crit_damage);
    let dmg_burgeon = (burgeon_base + em * extra_burgeon_ratio + extra_burgeon_dmg) * res_ratio_dendro * (1.0 + bloom_crit_rate * bloom_crit_damage);
    
    let burning_crit_rate = attribute.get_value(AttributeName::CriticalBurning).min(1.0);
    let burning_crit_damage = attribute.get_value(AttributeName::CriticalDamageBurning);
    let dmg_burning = base_burning * res_ratio_pyro * (1.0 + em_bonus + enhance_burning) * (1.0 + burning_crit_rate * burning_crit_damage);
    let shield_crystallize = CRYSTALLIZE_BASE[level - 1] * (1.0 + 4.44 * em / (em + 1400.0));

    // 月曜反应 (Moon Reactions)
    let enhance_moon_reaction = attribute.get_value(AttributeName::EnhanceMoonReaction);
    let moon_em_bonus = 6.0 * em / (em + 2000.0);
    let elevate_moonelectro = attribute.get_value(AttributeName::ElevateMoonelectro);
    let elevate_moonbloom = attribute.get_value(AttributeName::ElevateMoonbloom);
    let elevate_mooncrystallize = attribute.get_value(AttributeName::ElevateMoonCrystallize);
    let elevate_moon_reaction = attribute.get_value(AttributeName::ElevateMoonReaction);
    
    // 暴击区 (与剧变反应不同，月曜反应可以暴击)
    let critical = attribute.get_value(AttributeName::CriticalBase).min(1.0);
    let critical_damage = attribute.get_value(AttributeName::CriticalDamageBase);
    
    // 月曜反应通用暴击属性
    let moon_reaction_crit_rate = attribute.get_value(AttributeName::CriticalMoonReaction);
    let moon_reaction_crit_dmg = attribute.get_value(AttributeName::CriticalDamageMoonReaction);

    // 月感电 (Moonelectro)
    let moonelectro_base_enhance = attribute.get_value(AttributeName::EnhanceMoonelectroBase);
    let moonelectro_enhance = attribute.get_value(AttributeName::EnhanceMoonelectro);
    let base_moonelectro = LEVEL_MULTIPLIER[level - 1] * 1.8; // 月感电基础倍率为1.8

    let moonelectro_total_crit_rate = (critical + moon_reaction_crit_rate).min(1.0);
    let moonelectro_total_crit_dmg = critical_damage + moon_reaction_crit_dmg;
    let moonelectro_crit_multiplier = 1.0 + moonelectro_total_crit_rate * moonelectro_total_crit_dmg;

    let dmg_moonelectro = base_moonelectro * (1.0 + moonelectro_base_enhance) * (1.0 + moon_em_bonus + moonelectro_enhance + enhance_moon_reaction) * res_ratio_electro * (1.0 + elevate_moonelectro + elevate_moon_reaction) * moonelectro_crit_multiplier;

    // 月绽放 (Moonbloom)
    let moonbloom_base_enhance = attribute.get_value(AttributeName::EnhanceMoonbloomBase);
    let moonbloom_enhance = attribute.get_value(AttributeName::EnhanceMoonbloom);
    let base_moonbloom = LEVEL_MULTIPLIER[level - 1] * 2.0; // 月绽放基础倍率为2.0
    
    // 月绽放具有专属暴击率/暴击伤害
    let moonbloom_custom_crit_rate = attribute.get_value(AttributeName::CriticalMoonbloom);
    let moonbloom_custom_crit_damage = attribute.get_value(AttributeName::CriticalDamageMoonbloom);
    let moonbloom_total_crit_rate = (critical + moon_reaction_crit_rate + moonbloom_custom_crit_rate).min(1.0);
    let moonbloom_total_crit_dmg = critical_damage + moon_reaction_crit_dmg + moonbloom_custom_crit_damage;
    let moonbloom_crit_multiplier = 1.0 + moonbloom_total_crit_rate * moonbloom_total_crit_dmg;
    
    let dmg_moonbloom = base_moonbloom * (1.0 + moonbloom_base_enhance) * (1.0 + moon_em_bonus + moonbloom_enhance + enhance_moon_reaction) * res_ratio_dendro * (1.0 + elevate_moonbloom + elevate_moon_reaction) * moonbloom_crit_multiplier;

    // 月结晶 (MoonCrystallize)
    let mooncrystallize_base_enhance = attribute.get_value(AttributeName::EnhanceMoonCrystallizeBase);
    let mooncrystallize_enhance = attribute.get_value(AttributeName::EnhanceMoonCrystallize);
    let mooncrystallize_extra_fixed = attribute.get_value(AttributeName::MoonCrystallizeExtraFixedDmg);
    let res_geo = attribute.get_enemy_res_minus(Element::Geo, SkillType::NormalAttack);
    let res_ratio_geo = enemy.get_resistance_ratio(Element::Geo, res_geo);
    let base_mooncrystallize = LEVEL_MULTIPLIER[level - 1] * 0.96; // 月结晶基础倍率为0.96

    let moon_crystallize_total_crit_rate = (critical + moon_reaction_crit_rate).min(1.0);
    let moon_crystallize_total_crit_dmg = critical_damage + moon_reaction_crit_dmg;
    let moon_crystallize_crit_multiplier = 1.0 + moon_crystallize_total_crit_rate * moon_crystallize_total_crit_dmg;

    // 最终伤害 = (反应基础伤害 + 固定额外伤害) × 抗性 × 擢升 × 暴击
    let mooncrystallize_final = base_mooncrystallize * (1.0 + mooncrystallize_base_enhance) * (1.0 + moon_em_bonus + mooncrystallize_enhance + enhance_moon_reaction) + mooncrystallize_extra_fixed;
    let dmg_mooncrystallize = mooncrystallize_final * res_ratio_geo * (1.0 + elevate_mooncrystallize + elevate_moon_reaction) * moon_crystallize_crit_multiplier;

    TransformativeDamage {
        swirl_cryo: dmg_swirl_cryo,
        swirl_hydro: dmg_swirl_hydro,
        swirl_pyro: dmg_swirl_pyro,
        swirl_electro: dmg_swirl_electro,
        overload: dmg_overload,
        electro_charged: dmg_electro_charged,
        shatter: dmg_shatter,
        superconduct: dmg_superconduct,
        bloom: dmg_bloom,
        hyperbloom: dmg_hyperbloom,
        burgeon: dmg_burgeon,
        burning: dmg_burning,
        crystallize: shield_crystallize,
        moonelectro: dmg_moonelectro,
        moonbloom: dmg_moonbloom,
        mooncrystallize: dmg_mooncrystallize,
        direct_moonelectro: 0.0, // Transformative 不处理直伤，设置占位符
        direct_moonbloom: 0.0,
        direct_mooncrystallize: 0.0,
    }
}

// because there is no element, so we don't know which res to use, so use res_ratio explicitly
pub fn swirl_without_element<A: Attribute>(level: usize, attribute: &A, res_ratio: f64) -> f64 {
    let enhance_swirl_base = attribute.get_value(AttributeName::EnhanceSwirlBase);
    let em = attribute.get_em_all();
    let em_bonus = get_em_bonus(em);

    let base = get_transformative_base(level, TransformativeType::SwirlPyro) as f64;

    base * res_ratio * (1.0 + em_bonus + enhance_swirl_base)
}

/// 获取绽放反应的详细伤害构成（用于前端显示详细信息）
/// 注意：此函数需要使用 ComplicatedAttributeGraph 来获取详细组成
pub fn get_bloom_damage_detail(level: usize, attribute: &ComplicatedAttributeGraph, enemy: &Enemy) -> BloomDamageDetail {
    let enhance_bloom = attribute.get_value(AttributeName::EnhanceBloom);
    let enhance_hyperbloom = attribute.get_value(AttributeName::EnhanceHyperbloom);
    let enhance_burgeon = attribute.get_value(AttributeName::EnhanceBurgeon);

    // 获取额外伤害提升倍率及其组成
    // 三个反应使用相同的属性(取第一个有值的)
    let extra_ratio_comp = {
        let bloom_comp = attribute.get_attribute_composition(AttributeName::ExtraDmgBloomRatioEM);
        if bloom_comp.sum() > 0.0 {
            bloom_comp
        } else {
            let hyperbloom_comp = attribute.get_attribute_composition(AttributeName::ExtraDmgHyperbloomRatioEM);
            if hyperbloom_comp.sum() > 0.0 {
                hyperbloom_comp
            } else {
                attribute.get_attribute_composition(AttributeName::ExtraDmgBurgeonRatioEM)
            }
        }
    };
    
    let extra_bloom_ratio = attribute.get_value(AttributeName::ExtraDmgBloomRatioEM);
    let extra_hyperbloom_ratio = attribute.get_value(AttributeName::ExtraDmgHyperbloomRatioEM);
    let extra_burgeon_ratio = attribute.get_value(AttributeName::ExtraDmgBurgeonRatioEM);

    // 获取增伤组成
    let bloom_enhance_comp = attribute.get_attribute_composition(AttributeName::EnhanceBloom);
    let hyperbloom_enhance_comp = attribute.get_attribute_composition(AttributeName::EnhanceHyperbloom);
    let burgeon_enhance_comp = attribute.get_attribute_composition(AttributeName::EnhanceBurgeon);

    // 获取专属暴击率和暴击伤害
    let bloom_crit_rate = attribute.get_value(AttributeName::CriticalBloom).min(1.0);
    let bloom_crit_damage = attribute.get_value(AttributeName::CriticalDamageBloom);

    let base_bloom = get_transformative_base(level, TransformativeType::Bloom);
    let base_hyperbloom = get_transformative_base(level, TransformativeType::Hyperbloom);
    let base_burgeon = base_hyperbloom;

    let em = attribute.get_em_all();
    let em_bonus = get_em_bonus(em);

    let res_dendro = attribute.get_enemy_res_minus(Element::Dendro, SkillType::NormalAttack);
    let res_ratio_dendro = enemy.get_resistance_ratio(Element::Dendro, res_dendro);

    // 剧变基础 = 等级倍率 × 反应系数 × (1 + EM加成 + 反应增伤%)
    let bloom_transformative_base = base_bloom * (1.0 + em_bonus + enhance_bloom);
    let hyperbloom_transformative_base = base_hyperbloom * (1.0 + em_bonus + enhance_hyperbloom);
    let burgeon_transformative_base = base_burgeon * (1.0 + em_bonus + enhance_burgeon);

    // 最终伤害(期望) = (剧变基础 + EM×额外倍率) × 抗性 × (1 + 专属暴击率 × 专属暴击伤害)
    let dmg_bloom = (bloom_transformative_base + em * extra_bloom_ratio) * res_ratio_dendro * (1.0 + bloom_crit_rate * bloom_crit_damage);
    let dmg_hyperbloom = (hyperbloom_transformative_base + em * extra_hyperbloom_ratio) * res_ratio_dendro * (1.0 + bloom_crit_rate * bloom_crit_damage);
    let dmg_burgeon = (burgeon_transformative_base + em * extra_burgeon_ratio) * res_ratio_dendro * (1.0 + bloom_crit_rate * bloom_crit_damage);

    BloomDamageDetail {
        bloom: dmg_bloom,
        hyperbloom: dmg_hyperbloom,
        burgeon: dmg_burgeon,
        bloom_base: bloom_transformative_base,
        hyperbloom_base: hyperbloom_transformative_base,
        burgeon_base: burgeon_transformative_base,
        extra_damage_ratio: extra_ratio_comp.0,
        em,
        em_bonus,
        bloom_enhance: bloom_enhance_comp.0,
        hyperbloom_enhance: hyperbloom_enhance_comp.0,
        burgeon_enhance: burgeon_enhance_comp.0,
        bloom_crit_rate,
        bloom_crit_damage,
    }
}

