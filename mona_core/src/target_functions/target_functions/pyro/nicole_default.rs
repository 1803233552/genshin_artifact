use crate::artifacts::effect_config::{ArtifactEffectConfig, ArtifactEffectConfigBuilder};
use crate::attribute::{Attribute, AttributeName, SimpleAttributeGraph2};
use crate::character::Character;
use crate::character::character_common_data::CharacterCommonData;
use crate::character::CharacterName;
use crate::common::StatName;
use crate::common::item_config_type::{ItemConfig, ItemConfigType};
use crate::enemies::Enemy;
use crate::target_functions::target_function::TargetFunctionMetaTrait;
use crate::target_functions::target_function_meta::{TargetFunctionFor, TargetFunctionMeta, TargetFunctionMetaImage};
use crate::target_functions::target_function_opt_config::TargetFunctionOptConfig;
use crate::target_functions::{TargetFunction, TargetFunctionConfig, TargetFunctionName};
use crate::team::TeamQuantization;
use crate::weapon::Weapon;
use crate::weapon::weapon_common_data::WeaponCommonData;
use crate::artifacts::Artifact;

pub struct NicoleDefaultTargetFunction {
    pub recharge_demand: f64,
}

impl NicoleDefaultTargetFunction {
    pub fn new(config: &TargetFunctionConfig) -> NicoleDefaultTargetFunction {
        match *config {
            TargetFunctionConfig::NicoleDefault { recharge_demand } => NicoleDefaultTargetFunction {
                recharge_demand
            },
            _ => NicoleDefaultTargetFunction {
                recharge_demand: 1.6
            }
        }
    }
}

impl TargetFunctionMetaTrait for NicoleDefaultTargetFunction {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: TargetFunctionMeta = TargetFunctionMeta {
        name: TargetFunctionName::NicoleDefault,
        name_locale: crate::common::i18n::locale!(
            zh_cn: "尼可-喧寂于心",
            en: "Nicole-Default"
        ),
        description: crate::common::i18n::locale!(
            zh_cn: "最大化攻击力，同时满足充能需求",
            en: "Maximize ATK while meeting recharge requirement"
        ),
        tags: "辅助",
        four: TargetFunctionFor::SomeWho(CharacterName::Nicole),
        image: TargetFunctionMetaImage::Avatar
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "recharge_demand",
            title: ItemConfig::DEFAULT_RECHARGE_TITLE,
            config: ItemConfigType::Float { min: 1.0, max: 3.0, default: 1.0 }
        }
    ]);

    fn create(_character: &CharacterCommonData, _weapon: &WeaponCommonData, config: &TargetFunctionConfig) -> Box<dyn TargetFunction> {
        Box::new(NicoleDefaultTargetFunction::new(config))
    }
}

impl TargetFunction for NicoleDefaultTargetFunction {
    fn get_target_function_opt_config(&self) -> TargetFunctionOptConfig {
        TargetFunctionOptConfig {
            atk_fixed: 0.1,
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
            sand_main_stats: vec![
                StatName::ATKPercentage,
                StatName::Recharge,
            ],
            goblet_main_stats: vec![
                StatName::ATKPercentage,
            ],
            head_main_stats: vec![
                StatName::ATKPercentage,
            ],
            set_names: None,
            very_critical_set_names: None,
            normal_threshold: TargetFunctionOptConfig::DEFAULT_NORMAL_THRESHOLD,
            critical_threshold: TargetFunctionOptConfig::DEFAULT_CRITICAL_THRESHOLD,
            very_critical_threshold: TargetFunctionOptConfig::DEFAULT_VERY_CRITICAL_THRESHOLD,
        }
    }

    fn get_default_artifact_config(&self, _team_config: &TeamQuantization) -> ArtifactEffectConfig {
        ArtifactEffectConfigBuilder::new().build()
    }

    fn target(&self, attribute: &SimpleAttributeGraph2, _character: &Character<SimpleAttributeGraph2>, _weapon: &Weapon<SimpleAttributeGraph2>, _artifacts: &[&Artifact], _enemy: &Enemy) -> f64 {
        // target = ATK × min(Recharge, recharge_demand)
        //   - 攻击力越高越好（无硬上限）
        //   - 充能在 demand 处软封顶，确保 ER 不会溢出抢 ATK 件
        let atk_excl = attribute.get_value(AttributeName::ATKExcludingSecondaryConversion);
        let recharge = attribute.get_value(AttributeName::Recharge);

        let recharge_eff = recharge.min(self.recharge_demand);

        atk_excl * recharge_eff
    }
}
