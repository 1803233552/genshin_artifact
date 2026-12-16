use crate::artifacts::Artifact;
use crate::artifacts::effect_config::ArtifactEffectConfig;
use crate::attribute::{AttributeCommon, SimpleAttributeGraph2};
use crate::character::character_common_data::CharacterCommonData;
use crate::character::{Character, CharacterName};
use crate::common::StatName;
use crate::common::i18n::locale;
use crate::common::item_config_type::ItemConfig;
use crate::enemies::Enemy;
use crate::target_functions::target_function::TargetFunctionMetaTrait;
use crate::target_functions::target_function_meta::{TargetFunctionFor, TargetFunctionMeta, TargetFunctionMetaImage};
use crate::target_functions::target_function_opt_config::TargetFunctionOptConfig;
use crate::target_functions::{TargetFunction, TargetFunctionConfig, TargetFunctionName};
use crate::team::TeamQuantization;
use crate::weapon::weapon_common_data::WeaponCommonData;
use crate::weapon::Weapon;

pub struct VodyanitsaMaxHPTargetFunction;

impl TargetFunction for VodyanitsaMaxHPTargetFunction {
    fn get_target_function_opt_config(&self) -> TargetFunctionOptConfig {
        TargetFunctionOptConfig {
            atk_fixed: 0.0,
            atk_percentage: 0.0,
            hp_fixed: 0.5,
            hp_percentage: 1.0,
            def_fixed: 0.0,
            def_percentage: 0.0,
            recharge: 0.0,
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
            sand_main_stats: vec![StatName::HPPercentage],
            goblet_main_stats: vec![StatName::HPPercentage],
            head_main_stats: vec![StatName::HPPercentage],
            set_names: None,
            very_critical_set_names: None,
            normal_threshold: TargetFunctionOptConfig::DEFAULT_NORMAL_THRESHOLD,
            critical_threshold: TargetFunctionOptConfig::DEFAULT_CRITICAL_THRESHOLD,
            very_critical_threshold: TargetFunctionOptConfig::DEFAULT_VERY_CRITICAL_THRESHOLD,
        }
    }

    fn get_default_artifact_config(&self, _team_config: &TeamQuantization) -> ArtifactEffectConfig {
        Default::default()
    }

    fn target(
        &self,
        attribute: &SimpleAttributeGraph2,
        _character: &Character<SimpleAttributeGraph2>,
        _weapon: &Weapon<SimpleAttributeGraph2>,
        _artifacts: &[&Artifact],
        _enemy: &Enemy,
    ) -> f64 {
        attribute.get_hp()
    }
}

impl TargetFunctionMetaTrait for VodyanitsaMaxHPTargetFunction {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: TargetFunctionMeta = TargetFunctionMeta {
        name: TargetFunctionName::VodyanitsaMaxHP,
        name_locale: locale!(zh_cn: "沃雅妮莎-幽歌萦渊", en: "Vodyanitsa-Hymn of the Deep"),
        description: locale!(zh_cn: "最大化沃雅妮莎的生命值上限。", en: "Maximize Vodyanitsa's Max HP."),
        tags: "生命",
        four: TargetFunctionFor::SomeWho(CharacterName::Vodyanitsa),
        image: TargetFunctionMetaImage::Avatar,
    };

    fn create(
        _character: &CharacterCommonData,
        _weapon: &WeaponCommonData,
        _config: &TargetFunctionConfig,
    ) -> Box<dyn TargetFunction> {
        Box::new(VodyanitsaMaxHPTargetFunction)
    }
}