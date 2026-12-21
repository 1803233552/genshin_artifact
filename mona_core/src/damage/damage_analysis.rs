use std::collections::HashMap;
use serde::{Serialize, Deserialize};
use crate::common::{DamageResult, Element};

#[derive(Debug)]
#[derive(Serialize, Deserialize)]
pub struct DamageAnalysis {
    pub atk: HashMap<String, f64>,
    pub atk_ratio: HashMap<String, f64>,
    pub hp: HashMap<String, f64>,
    pub hp_ratio: HashMap<String, f64>,
    pub def: HashMap<String, f64>,
    pub def_ratio: HashMap<String, f64>,
    pub em: HashMap<String, f64>,
    pub em_ratio: HashMap<String, f64>,
    pub extra_damage: HashMap<String, f64>,
    pub bonus: HashMap<String, f64>,
    pub critical: HashMap<String, f64>,
    pub critical_damage: HashMap<String, f64>,
    pub melt_enhance: HashMap<String, f64>,
    pub vaporize_enhance: HashMap<String, f64>,
    pub healing_bonus: HashMap<String, f64>,
    pub shield_strength: HashMap<String, f64>,
    pub spread_compose: HashMap<String, f64>,
    pub aggravate_compose: HashMap<String, f64>,
    pub moonelectro_compose: HashMap<String, f64>,
    pub moonelectro_base_compose: HashMap<String, f64>, // 月感电基础伤害提升组成
    pub mooncrystallize_compose: HashMap<String, f64>, // 月结晶增伤组成
    pub mooncrystallize_base_compose: HashMap<String, f64>, // 月结晶基础伤害提升组成
    pub direct_moonelectro_compose: HashMap<String, f64>, // 直伤月感电增伤组成
    pub direct_moonelectro_ratio: HashMap<String, f64>, // 直伤月感电倍率组成
    pub direct_mooncrystallize_compose: HashMap<String, f64>, // 直伤月结晶增伤组成
    pub direct_mooncrystallize_ratio: HashMap<String, f64>, // 直伤月结晶倍率组成
    pub direct_mooncrystallize_extra_em_ratio: HashMap<String, f64>, // 直伤月结晶额外提升倍率组成（基于EM）
    pub direct_mooncrystallize_extra_def_ratio: HashMap<String, f64>, // 直伤月结晶额外提升倍率组成（基于DEF）
    pub mooncrystallize_base_damage: HashMap<String, f64>, // 月结晶基础伤害加成（乘法区之前）
    pub direct_mooncrystallize_extra_fixed: HashMap<String, f64>, // 直伤月结晶额外固定伤害（乘法区之后）
    pub direct_mooncrystallize_critical_damage: HashMap<String, f64>, // 直伤月结晶暴击伤害组成
    pub critical_mooncrystallize: HashMap<String, f64>, // 月结晶暴击率组成
    pub direct_moonelectro_extra_fixed: HashMap<String, f64>, // 直伤月感电额外固定伤害（乘法区之后）
    pub direct_stellarconduct_compose: HashMap<String, f64>, // 直伤星超导增伤组成
    pub direct_stellarconduct_base_compose: HashMap<String, f64>, // 星超导基础伤害提升组成
    pub direct_stellarconduct_base_multiplier: f64, // 星超导基础倍率
    pub direct_stellarconduct_ratio: HashMap<String, f64>, // 直伤星超导倍率组成
    pub direct_stellarconduct_extra_damage: HashMap<String, f64>, // 直伤星超导基础额外伤害组成
    pub direct_stellarconduct_extra_fixed: HashMap<String, f64>, // 直伤星超导额外固定伤害（乘法区之后）
    pub critical_stellarconduct: HashMap<String, f64>, // 星超导专属暴击率组成
    pub critical_damage_stellarconduct: HashMap<String, f64>, // 星超导专属暴击伤害组成
    pub elevate_stellarconduct_compose: HashMap<String, f64>, // 星超导擢升组成（独立乘区）
    pub direct_stellarswirl_compose: HashMap<String, f64>, // 直伤星扩散增伤组成
    pub direct_stellarswirl_base_compose: HashMap<String, f64>, // 星扩散基础伤害提升组成
    pub direct_stellarswirl_base_multiplier: f64, // 星扩散基础倍率
    pub direct_stellarswirl_ratio: HashMap<String, f64>, // 直伤星扩散倍率组成
    pub direct_stellarswirl_extra_damage: HashMap<String, f64>, // 直伤星扩散基础额外伤害组成
    pub direct_stellarswirl_extra_fixed: HashMap<String, f64>, // 直伤星扩散额外固定伤害（乘法区之后）
    pub stellarswirl_reaction_extra_fixed: HashMap<String, f64>, // 反应星扩散额外固定伤害（乘法区之后）
    pub critical_stellarswirl: HashMap<String, f64>, // 星扩散专属暴击率组成
    pub critical_damage_stellarswirl: HashMap<String, f64>, // 星扩散专属暴击伤害组成
    pub elevate_stellarswirl_compose: HashMap<String, f64>, // 星扩散擢升组成（独立乘区）
    pub elevate_stellar_glimmer_reaction_compose: HashMap<String, f64>, // 星烁反应伤害擢升组成（星超导/星扩散通用）
    pub stellarswirl_vortex_coefficient: f64, // 反应星扩散风涡系数（1~6）
    pub stellarswirl_reaction_anemo_base_multiplier: f64, // 反应星扩散·风基础倍率
    pub stellarswirl_reaction_cryo_base_multiplier: f64, // 反应星扩散·冰基础倍率
    pub stellarswirl_anemo_res_minus: HashMap<String, f64>, // 反应星扩散·风减抗组成
    pub stellarswirl_cryo_res_minus: HashMap<String, f64>, // 反应星扩散·冰减抗组成
    pub moonbloom_compose: HashMap<String, f64>, // 月绽放增伤组成
    pub moonbloom_base_compose: HashMap<String, f64>, // 月绽放基础伤害提升组成
    pub moonbloom_veil_compose: HashMap<String, f64>, // 月绽放伪秘之帷增伤组成（独立乘区）
    pub direct_moonbloom_compose: HashMap<String, f64>, // 直伤月绽放增伤组成
    pub direct_moonbloom_ratio: HashMap<String, f64>, // 直伤月绽放倍率组成
    pub direct_moonbloom_extra_em_ratio: HashMap<String, f64>, // 直伤月绽放额外提升倍率组成
    pub moonbloom_base_damage: HashMap<String, f64>, // 月绽放基础伤害加成（乘法区之前，如奈芙尔一命）
    pub direct_moonbloom_extra_fixed: HashMap<String, f64>, // 直伤月绽放额外固定伤害（乘法区之后，如菈乌玛苍色祷歌）
    pub critical_moonbloom: HashMap<String, f64>, // 月绽放专属暴击率组成
    pub critical_damage_moonbloom: HashMap<String, f64>, // 月绽放专属暴击伤害组成
    pub critical_moon_reaction: HashMap<String, f64>, // 月曜反应通用暴击率组成
    pub critical_damage_moon_reaction: HashMap<String, f64>, // 月曜反应通用暴击伤害组成
    pub enhance_moon_reaction_compose: HashMap<String, f64>, // 月曜反应通用增伤组成
    pub elevate_moonelectro_compose: HashMap<String, f64>, // 月感电反应擢升组成（独立乘区，作用于最终伤害）
    pub elevate_moonbloom_compose: HashMap<String, f64>, // 月绽放反应擢升组成（独立乘区，作用于最终伤害）
    pub elevate_mooncrystallize_compose: HashMap<String, f64>, // 月结晶反应擢升组成（独立乘区，作用于最终伤害）
    pub elevate_moon_reaction_compose: HashMap<String, f64>, // 月曜反应伤害擢升组成（通用）
    pub independent_multiplier: HashMap<String, f64>, // 独立乘区
    pub independent_damage_multiplier: HashMap<String, f64>, // 造成原本伤害%
    pub moon_reaction_damage_multiplier: HashMap<String, f64>, // 月曜反应-造成原本伤害%
    pub stellar_glimmer_reaction_damage_multiplier: HashMap<String, f64>, // 星烁反应-造成原本伤害%

    pub def_minus: HashMap<String, f64>,
    pub def_penetration: HashMap<String, f64>,
    pub res_minus: HashMap<String, f64>,

    pub element: Element,
    pub is_heal: bool,
    pub is_shield: bool,

    pub normal: DamageResult,
    pub melt: Option<DamageResult>,
    pub vaporize: Option<DamageResult>,
    pub spread: Option<DamageResult>,
    pub aggravate: Option<DamageResult>,
    pub moonelectro: Option<DamageResult>,
    pub mooncrystallize: Option<DamageResult>,
    pub direct_moonelectro: Option<DamageResult>, // 直伤月感电
    pub direct_mooncrystallize: Option<DamageResult>, // 直伤月结晶
    pub direct_moonbloom: Option<DamageResult>, // 直伤月绽放
    pub direct_stellarconduct: Option<DamageResult>, // 直伤星超导
    pub direct_stellarswirl: Option<DamageResult>, // 直伤星扩散
    pub stellarswirl_anemo: Option<DamageResult>, // 反应星扩散·风
    pub stellarswirl_cryo: Option<DamageResult>, // 反应星扩散·冰
}

pub struct HealAnalysis {
    pub atk: HashMap<String, f64>,
    pub atk_ratio: HashMap<String, f64>,
    pub hp: HashMap<String, f64>,
    pub hp_ratio: HashMap<String, f64>,
    pub def: HashMap<String, f64>,
    pub def_ratio: HashMap<String, f64>,
    pub extra_damage: HashMap<String, f64>,
}

// #[derive(Debug)]
// #[derive(Serialize, Deserialize)]
// pub struct DamageAnalysis {
//     pub atk: HashMap<String, f64>,
//     pub atk_ratio: HashMap<String, f64>,
//     pub hp: HashMap<String, f64>,
//     pub hp_ratio: HashMap<String, f64>,
//     pub def: HashMap<String, f64>,
//     pub def_ratio: HashMap<String, f64>,
//     pub extra_damage: HashMap<String, f64>,
//     pub bonus: HashMap<String, f64>,
//     pub critical: HashMap<String, f64>,
//     pub critical_damage: HashMap<String, f64>,
//
//     pub def_minus: HashMap<String, f64>,
//     pub res_minus: HashMap<String, f64>,
//
//     pub result: DamageResult,
// }