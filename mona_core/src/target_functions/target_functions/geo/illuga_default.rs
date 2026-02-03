use crate::attribute::{Attribute, AttributeName, SimpleAttributeGraph2};
use crate::character::CharacterName;
use crate::common::item_config_type::{ItemConfig, ItemConfigType};
use crate::common::StatName;
use crate::target_functions::target_function_meta::{TargetFunctionFor, TargetFunctionMeta, TargetFunctionMetaImage};
use crate::target_functions::target_function_opt_config::TargetFunctionOptConfig;
use crate::target_functions::{TargetFunction, TargetFunctionConfig, TargetFunctionName};
use crate::target_functions::target_function::TargetFunctionMetaTrait;
use crate::team::TeamQuantization;
use crate::common::i18n::{locale};
use crate::character::traits::CharacterTrait;
use crate::damage::{DamageContext, SimpleDamageBuilder};
use crate::character::Character;
use crate::weapon::Weapon;
use crate::artifacts::Artifact;
use crate::enemies::Enemy;
use crate::character::characters::geo::illuga::{Illuga, IllugaDamageEnum};
use crate::character::skill_config::CharacterSkillConfig;
use crate::artifacts::effect_config::ArtifactEffectConfig;

pub struct IllugaDefaultTargetFunction {
    pub recharge_requirement: f64,
}

impl TargetFunctionMetaTrait for IllugaDefaultTargetFunction {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: TargetFunctionMeta = TargetFunctionMeta {
        name: TargetFunctionName::IllugaDefault,
        name_locale: locale!(
            zh_cn: "叶洛亚-鉴照无影",
            en: "Illuga-Shadowless"
        ),
        description: locale!(
            zh_cn: "叶洛亚纯辅助目标函数，最大化「鉴照无影」提供的岩元素伤害与月结晶伤害增益。仅考虑精通与充能。",
            en: "Illuga pure support target function, maximizes Geo and Moon Crystallization buffs from 'Shadowless Illumination'. Considers only EM and Recharge."
        ),
        tags: "辅助",
        four: TargetFunctionFor::SomeWho(CharacterName::Illuga),
        image: TargetFunctionMetaImage::Avatar,
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "recharge_requirement",
            title: locale!(zh_cn: "充能需求", en: "Recharge Requirement"),
            config: ItemConfigType::Float { default: 1.4, min: 1.0, max: 3.0 }
        }
    ]);

    fn create(_character: &crate::character::character_common_data::CharacterCommonData, _weapon: &crate::weapon::weapon_common_data::WeaponCommonData, config: &TargetFunctionConfig) -> Box<dyn TargetFunction> {
        let recharge_requirement = match *config {
            TargetFunctionConfig::IllugaDefault { recharge_requirement } => recharge_requirement,
            _ => 1.4
        };
        Box::new(IllugaDefaultTargetFunction { recharge_requirement })
    }
}

impl TargetFunction for IllugaDefaultTargetFunction {
    fn get_target_function_opt_config(&self) -> TargetFunctionOptConfig {
        TargetFunctionOptConfig {
            atk_fixed: 0.0,
            atk_percentage: 0.0,
            hp_fixed: 0.0,
            hp_percentage: 0.0,
            def_fixed: 0.0,
            def_percentage: 0.0,
            recharge: 1.0,
            elemental_mastery: 1.0,
            critical: 0.0,
            critical_damage: 0.0,
            healing_bonus: 0.0,
            bonus_electro: 0.0,
            bonus_pyro: 0.0,
            bonus_hydro: 0.0,
            bonus_anemo: 0.0,
            bonus_cryo: 0.0,
            bonus_geo: 0.0,
            bonus_dendro: 0.0,
            bonus_physical: 0.0,
            sand_main_stats: vec![StatName::ElementalMastery, StatName::Recharge],
            goblet_main_stats: vec![StatName::ElementalMastery],
            head_main_stats: vec![StatName::ElementalMastery],
            set_names: None,
            very_critical_set_names: None,
            normal_threshold: TargetFunctionOptConfig::DEFAULT_NORMAL_THRESHOLD,
            critical_threshold: TargetFunctionOptConfig::DEFAULT_CRITICAL_THRESHOLD,
            very_critical_threshold: TargetFunctionOptConfig::DEFAULT_VERY_CRITICAL_THRESHOLD,
        }
    }

    fn get_default_artifact_config(&self, _team_config: &TeamQuantization) -> ArtifactEffectConfig {
        ArtifactEffectConfig::default()
    }

    fn target(&self, attribute: &crate::attribute::SimpleAttributeGraph2, _character: &Character<crate::attribute::SimpleAttributeGraph2>, _weapon: &Weapon<crate::attribute::SimpleAttributeGraph2>, _artifacts: &[&Artifact], _enemy: &Enemy) -> f64 {
        // Buff score from EM
        let extra_dmg_geo = attribute.get_value(AttributeName::ExtraDmgGeo);
        let moon_extra = attribute.get_value(AttributeName::MoonCrystallizeExtraFixedDmg);
        
        // Target function should maximize Buff support only
        let buff_score = extra_dmg_geo * 1.0 + moon_extra * 1.0;

        let recharge = attribute.get_value(AttributeName::Recharge);
        let recharge_score = if recharge < self.recharge_requirement {
            recharge / self.recharge_requirement
        } else {
            1.0
        };

        buff_score * recharge_score
    }
}
