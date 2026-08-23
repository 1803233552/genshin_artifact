use crate::attribute::Attribute;
use crate::common::{DamageResult, Element, SkillType};
use crate::common::reaction_type::TransformativeType;
use crate::damage::DamageAnalysis;
use crate::enemies::Enemy;

pub trait DamageBuilder {
    type Result;
    type AttributeType: Attribute;

    fn new() -> Self;

    fn add_atk_ratio(&mut self, key: &str, value: f64);

    fn add_def_ratio(&mut self, key: &str, value: f64);

    fn add_hp_ratio(&mut self, key: &str, value: f64);

    fn add_em_ratio(&mut self, key: &str, value: f64);

    fn add_extra_em(&mut self, key: &str, value: f64);

    fn add_extra_atk(&mut self, key: &str, value: f64);

    fn add_extra_def(&mut self, key: &str, value: f64);

    fn add_extra_hp(&mut self, key: &str, value: f64);

    fn add_extra_damage(&mut self, key: &str, value: f64);

    fn add_extra_critical(&mut self, key: &str, value: f64);

    fn add_extra_critical_damage(&mut self, key: &str, value: f64);

    fn add_extra_bonus(&mut self, key: &str, value: f64);

    fn add_extra_enhance_melt(&mut self, key: &str, value: f64);

    fn add_extra_enhance_vaporize(&mut self, key: &str, value: f64);

    fn add_extra_def_minus(&mut self, key: &str, value: f64);

    fn add_extra_def_penetration(&mut self, key: &str, value: f64);

    fn add_extra_res_minus(&mut self, key: &str, value: f64);

    fn add_extra_independent_multiplier(&mut self, key: &str, value: f64);

    fn add_direct_moonelectro_ratio(&mut self, key: &str, value: f64);

    fn add_direct_mooncrystallize_ratio(&mut self, key: &str, value: f64);

    fn add_extra_enhance_direct_mooncrystallize(&mut self, key: &str, value: f64);

    fn add_direct_mooncrystallize_extra_em_ratio(&mut self, key: &str, value: f64);

    fn add_direct_mooncrystallize_extra_def_ratio(&mut self, key: &str, value: f64);

    fn add_extra_mooncrystallize_fixed(&mut self, key: &str, value: f64);

    fn add_extra_direct_mooncrystallize_critical_damage(&mut self, key: &str, value: f64);

    fn add_direct_moonbloom_ratio(&mut self, key: &str, value: f64);

    fn add_direct_moonbloom_extra_em_ratio(&mut self, key: &str, value: f64);

    fn add_direct_stellarconduct_ratio(&mut self, key: &str, value: f64);

    fn add_extra_direct_stellarconduct_damage(&mut self, key: &str, value: f64);

    fn add_extra_enhance_direct_stellarconduct(&mut self, key: &str, value: f64);

    fn add_extra_critical_stellarconduct(&mut self, key: &str, value: f64);

    fn add_extra_critical_damage_stellarconduct(&mut self, key: &str, value: f64);

    fn set_direct_stellarconduct_base(&mut self, value: f64);

    fn add_direct_stellarconduct_base_bonus(&mut self, key: &str, value: f64);

    fn add_direct_stellarswirl_ratio(&mut self, key: &str, value: f64);

    fn add_extra_direct_stellarswirl_damage(&mut self, key: &str, value: f64);

    fn add_extra_enhance_direct_stellarswirl(&mut self, key: &str, value: f64);

    fn add_extra_critical_damage_stellarswirl(&mut self, key: &str, value: f64);

    fn set_direct_stellarswirl_base(&mut self, value: f64);

    fn set_stellarswirl_vortex_coefficient(&mut self, value: f64);

    fn add_stellarswirl_reaction_cryo_base_bonus(&mut self, key: &str, value: f64);

    fn set_grass_count(&mut self, count: f64);

    fn damage(
        &self,
        attribute: &Self::AttributeType,
        enemy: &Enemy,
        element: Element,
        skill_type: SkillType,
        character_level: usize,
        fumo: Option<Element>
    ) -> Self::Result;

    fn heal(&self, attribute: &Self::AttributeType) -> Self::Result;

    fn shield(&self, attribute: &Self::AttributeType, element: Element) -> Self::Result;
}
