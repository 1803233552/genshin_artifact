use crate::artifacts::effect_config::{ArtifactEffectConfig, ArtifactEffectConfigBuilder};
use crate::artifacts::Artifact;
use crate::attribute::{Attribute, AttributeName, SimpleAttributeGraph2};
use crate::character::character_common_data::CharacterCommonData;
use crate::character::characters::electro::danica::{Danica, DanicaDamageEnum};
use crate::character::skill_config::CharacterSkillConfig;
use crate::character::traits::CharacterTrait;
use crate::character::{Character, CharacterName};
use crate::common::i18n::locale;
use crate::common::item_config_type::{ItemConfig, ItemConfigType};
use crate::common::StatName;
use crate::damage::{DamageContext, SimpleDamageBuilder};
use crate::enemies::Enemy;
use crate::target_functions::target_function::TargetFunctionMetaTrait;
use crate::target_functions::target_function_meta::{TargetFunctionFor, TargetFunctionMeta, TargetFunctionMetaImage};
use crate::target_functions::target_function_opt_config::TargetFunctionOptConfig;
use crate::target_functions::{TargetFunction, TargetFunctionConfig, TargetFunctionName};
use crate::team::TeamQuantization;
use crate::weapon::weapon_common_data::WeaponCommonData;
use crate::weapon::Weapon;

pub struct DanicaDefaultTargetFunction {
    pub recharge_demand: f64,
}

impl Default for DanicaDefaultTargetFunction {
    fn default() -> Self {
        Self { recharge_demand: 1.8 }
    }
}

impl DanicaDefaultTargetFunction {
    pub fn new(config: &TargetFunctionConfig) -> Self {
        let recharge_demand = match *config {
            TargetFunctionConfig::DanicaDefault { recharge_demand } => recharge_demand,
            _ => 1.8,
        };
        DanicaDefaultTargetFunction {
            recharge_demand,
        }
    }
}

impl TargetFunction for DanicaDefaultTargetFunction {
    fn get_target_function_opt_config(&self) -> TargetFunctionOptConfig {
        TargetFunctionOptConfig {
            atk_fixed: 0.2,
            atk_percentage: 1.0,
            hp_fixed: 0.0,
            hp_percentage: 0.0,
            def_fixed: 0.0,
            def_percentage: 0.0,
            recharge: 1.0,
            elemental_mastery: 0.0,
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
            sand_main_stats: vec![StatName::ATKPercentage, StatName::Recharge],
            goblet_main_stats: vec![StatName::ATKPercentage],
            head_main_stats: vec![StatName::ATKPercentage],
            set_names: None,
            very_critical_set_names: None,
            normal_threshold: TargetFunctionOptConfig::DEFAULT_NORMAL_THRESHOLD,
            critical_threshold: TargetFunctionOptConfig::DEFAULT_CRITICAL_THRESHOLD,
            very_critical_threshold: TargetFunctionOptConfig::DEFAULT_VERY_CRITICAL_THRESHOLD,
        }
    }

    fn get_default_artifact_config(&self, _team_config: &TeamQuantization) -> ArtifactEffectConfig {
        ArtifactEffectConfigBuilder::new()
            .heart_of_the_furnace(1.0)
            .tenacity_of_the_millelith(1.0)
            .noblesse_oblige(1.0)
            .build()
    }

    fn target(
        &self,
        attribute: &SimpleAttributeGraph2,
        character: &Character<SimpleAttributeGraph2>,
        _weapon: &Weapon<SimpleAttributeGraph2>,
        _artifacts: &[&Artifact],
        enemy: &Enemy,
    ) -> f64 {
        let context = DamageContext {
            character_common_data: &character.common_data,
            attribute,
            enemy,
        };
        let skill_config = CharacterSkillConfig::NoConfig;
        let shield = Danica::damage::<SimpleDamageBuilder>(
            &context,
            DanicaDamageEnum::EShield,
            &skill_config,
            None,
        )
        .normal
        .expectation;

        let recharge = attribute.get_value(AttributeName::Recharge);
        let recharge_ratio = recharge.min(self.recharge_demand) / self.recharge_demand;

        shield * recharge_ratio
    }
}

impl TargetFunctionMetaTrait for DanicaDefaultTargetFunction {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: TargetFunctionMeta = TargetFunctionMeta {
        name: TargetFunctionName::DanicaDefault,
        name_locale: locale!(zh_cn: "达妮卡-默认", en: "Danica-Default"),
        description: locale!(
            zh_cn: "默认目标：御卫护盾吸收量最大，同时满足充能需求（默认 180%）",
            en: "Default: Maximize Guardian Shield absorption while meeting the Recharge demand (default 180%)"
        ),
        tags: "护盾,辅助",
        four: TargetFunctionFor::SomeWho(CharacterName::Danica),
        image: TargetFunctionMetaImage::Avatar,
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[ItemConfig {
        name: "recharge_demand",
        title: ItemConfig::DEFAULT_RECHARGE_TITLE,
        config: ItemConfigType::Float { min: 1.0, max: 3.0, default: 1.8 },
    }]);

    fn create(
        _character: &CharacterCommonData,
        _weapon: &WeaponCommonData,
        config: &TargetFunctionConfig,
    ) -> Box<dyn TargetFunction> {
        Box::new(DanicaDefaultTargetFunction::new(config))
    }
}
