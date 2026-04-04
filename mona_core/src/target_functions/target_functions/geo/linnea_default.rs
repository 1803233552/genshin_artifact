use crate::artifacts::effect_config::{ArtifactEffectConfig, ArtifactEffectConfigBuilder};
use crate::artifacts::Artifact;
use crate::attribute::SimpleAttributeGraph2;
use crate::character::character_common_data::CharacterCommonData;
use crate::character::characters::geo::linnea::{Linnea, LinneaDamageEnum};
use crate::character::skill_config::CharacterSkillConfig;
use crate::character::traits::CharacterTrait;
use crate::character::{Character, CharacterName};
use crate::common::i18n::locale;
use crate::common::item_config_type::ItemConfig;
use crate::common::StatName;
use crate::damage::{DamageContext, SimpleDamageBuilder};
use crate::enemies::Enemy;
use crate::target_functions::target_function::TargetFunctionMetaTrait;
use crate::target_functions::target_function_meta::{TargetFunctionFor, TargetFunctionMeta, TargetFunctionMetaImage};
use crate::target_functions::target_function_opt_config::TargetFunctionOptConfig;
use crate::target_functions::{TargetFunction, TargetFunctionConfig, TargetFunctionName};
use crate::team::TeamQuantization;
use crate::weapon::{weapon_common_data::WeaponCommonData, Weapon};

pub struct LinneaDefaultTargetFunction;

impl TargetFunctionMetaTrait for LinneaDefaultTargetFunction {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: TargetFunctionMeta = TargetFunctionMeta {
        name: TargetFunctionName::LinneaDefault,
        name_locale: locale!(
            zh_cn: "莉奈娅-默认",
            en: "Linnea-Default"
        ),
        description: locale!(
            zh_cn: "莉奈娅默认目标函数，以露米百万吨重锤伤害期望值为目标",
            en: "Linnea default target function targeting Lumi Megaton Hammer expectation"
        ),
        tags: "输出",
        four: TargetFunctionFor::SomeWho(CharacterName::Linnea),
        image: TargetFunctionMetaImage::Avatar,
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = None;

    fn create(_character: &CharacterCommonData, _weapon: &WeaponCommonData, _config: &TargetFunctionConfig) -> Box<dyn TargetFunction> {
        Box::new(LinneaDefaultTargetFunction)
    }
}

impl TargetFunction for LinneaDefaultTargetFunction {
    fn get_target_function_opt_config(&self) -> TargetFunctionOptConfig {
        TargetFunctionOptConfig {
            atk_fixed: 0.0,
            atk_percentage: 0.0,
            hp_fixed: 0.0,
            hp_percentage: 0.0,
            def_fixed: 0.0,
            def_percentage: 1.0,
            recharge: 0.0,
            elemental_mastery: 0.5,
            critical: 1.0,
            critical_damage: 1.0,
            healing_bonus: 0.0,
            bonus_electro: 0.0,
            bonus_pyro: 0.0,
            bonus_hydro: 0.0,
            bonus_anemo: 0.0,
            bonus_cryo: 0.0,
            bonus_geo: 1.0,
            bonus_dendro: 0.0,
            bonus_physical: 0.0,
            sand_main_stats: vec![StatName::DEFPercentage, StatName::ElementalMastery],
            goblet_main_stats: vec![StatName::GeoBonus, StatName::DEFPercentage],
            head_main_stats: vec![StatName::CriticalRate, StatName::CriticalDamage, StatName::DEFPercentage],
            set_names: None,
            very_critical_set_names: None,
            normal_threshold: TargetFunctionOptConfig::DEFAULT_NORMAL_THRESHOLD,
            critical_threshold: TargetFunctionOptConfig::DEFAULT_CRITICAL_THRESHOLD,
            very_critical_threshold: TargetFunctionOptConfig::DEFAULT_VERY_CRITICAL_THRESHOLD,
        }
    }

    fn get_default_artifact_config(&self, _team_config: &TeamQuantization) -> ArtifactEffectConfig {
        ArtifactEffectConfigBuilder::new()
            .aubade_of_morningstar_and_moon(1.0, true)
            .husk_of_opulent_dreams(4.0)
            .spin_moon_serenade(2, 1)
            .build()
    }

    fn target(&self, attribute: &SimpleAttributeGraph2, character: &Character<SimpleAttributeGraph2>, _weapon: &Weapon<SimpleAttributeGraph2>, _artifacts: &[&Artifact], enemy: &Enemy) -> f64 {
        let context = DamageContext {
            attribute,
            character_common_data: &character.common_data,
            enemy,
        };

        let config = CharacterSkillConfig::Linnea {
            c1_record_mooncrystallize_rate: 0.0,
            c1_record_mega_layers: 0.0,
        };
        let e_mega = Linnea::damage::<SimpleDamageBuilder>(&context, LinneaDamageEnum::EMega, &config, None);

        e_mega.direct_mooncrystallize.as_ref().map(|x| x.expectation).unwrap_or(0.0)
    }
}
