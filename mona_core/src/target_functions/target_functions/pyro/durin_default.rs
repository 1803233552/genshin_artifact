use crate::artifacts::{Artifact, ArtifactSetName};
use crate::artifacts::effect_config::{ArtifactEffectConfig, ArtifactEffectConfigBuilder, ConfigArchaicPetra, ConfigLevel, ConfigRate};
use crate::attribute::{SimpleAttributeGraph2};
use crate::character::{Character, CharacterName, CharacterConfig};
use crate::character::character_common_data::CharacterCommonData;
use crate::character::characters::pyro::durin::{Durin, DurinDamageEnum};
use crate::character::skill_config::CharacterSkillConfig;
use crate::character::traits::CharacterTrait;
use crate::common::{Element, StatName};
use crate::common::item_config_type::{ItemConfig, ItemConfigType};
use crate::damage::{DamageContext, SimpleDamageBuilder};
use crate::enemies::Enemy;
use crate::target_functions::target_function_opt_config::TargetFunctionOptConfig;
use crate::target_functions::{TargetFunction, TargetFunctionConfig, TargetFunctionName};
use crate::target_functions::target_function::TargetFunctionMetaTrait;
use crate::target_functions::target_function_meta::{TargetFunctionFor, TargetFunctionMeta, TargetFunctionMetaImage};
use crate::team::TeamQuantization;
use crate::weapon::Weapon;
use crate::weapon::weapon_common_data::WeaponCommonData;

pub struct DurinDefaultTargetFunction;

impl TargetFunctionMetaTrait for DurinDefaultTargetFunction {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: TargetFunctionMeta = TargetFunctionMeta {
        name: TargetFunctionName::DurinDefault,
        name_locale: crate::common::i18n::locale!(
            zh_cn: "杜林-默认目标函数",
            en: "Durin-Default"
        ),
        description: crate::common::i18n::locale!(
            zh_cn: "一轮伤害：转变·黑度之否伤害+黑度法·如星阴燃伤害+黑蚀之龙伤害x16",
            en: "Rotation DMG: Black Transmutation + Black Burst + Black Dragon DMG x16"
        ),
        tags: "输出",
        four: TargetFunctionFor::SomeWho(CharacterName::Durin),
        image: TargetFunctionMetaImage::Avatar
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = None;

    fn create(_character: &CharacterCommonData, _weapon: &WeaponCommonData, _config: &TargetFunctionConfig) -> Box<dyn TargetFunction> {
        Box::new(DurinDefaultTargetFunction)
    }
}

impl TargetFunction for DurinDefaultTargetFunction {
    fn get_target_function_opt_config(&self) -> TargetFunctionOptConfig {
        TargetFunctionOptConfig {
            atk_fixed: 0.1,
            atk_percentage: 1.0,
            hp_fixed: 0.0,
            hp_percentage: 0.0,
            def_fixed: 0.0,
            def_percentage: 0.0,
            recharge: 0.2,
            elemental_mastery: 0.3,
            critical: 1.0,
            critical_damage: 1.0,
            healing_bonus: 0.0,
            bonus_electro: 0.0,
            bonus_pyro: 2.0,
            bonus_hydro: 0.0,
            bonus_anemo: 0.0,
            bonus_cryo: 0.0,
            bonus_geo: 0.0,
            bonus_dendro: 0.0,
            bonus_physical: 0.0,
            sand_main_stats: vec![StatName::ATKPercentage, StatName::ElementalMastery],
            goblet_main_stats: vec![StatName::PyroBonus, StatName::ATKPercentage],
            head_main_stats: vec![StatName::CriticalRate, StatName::CriticalDamage],
            set_names: Some(vec![
                ArtifactSetName::CrimsonWitchOfFlames,
                ArtifactSetName::GildedDreams,
                ArtifactSetName::UnfinishedReverie,
            ]),
            very_critical_set_names: None,
            normal_threshold: TargetFunctionOptConfig::DEFAULT_NORMAL_THRESHOLD,
            critical_threshold: TargetFunctionOptConfig::DEFAULT_CRITICAL_THRESHOLD,
            very_critical_threshold: TargetFunctionOptConfig::DEFAULT_VERY_CRITICAL_THRESHOLD,
        }
    }

    fn get_default_artifact_config(&self, _team_config: &TeamQuantization) -> ArtifactEffectConfig {
        ArtifactEffectConfig::default()
    }

    fn target(
        &self,
        attribute: &SimpleAttributeGraph2,
        character: &Character<SimpleAttributeGraph2>,
        _weapon: &Weapon<SimpleAttributeGraph2>,
        _artifacts: &[&Artifact],
        enemy: &Enemy
    ) -> f64 {
        let context: DamageContext<SimpleAttributeGraph2> = DamageContext {
            character_common_data: &character.common_data,
            attribute,
            enemy,
        };

        type D = SimpleDamageBuilder;

        let e1 = Durin::damage_internal::<D>(&context, DurinDamageEnum::EBlack1 as usize, &CharacterSkillConfig::NoConfig, None);
        let e2 = Durin::damage_internal::<D>(&context, DurinDamageEnum::EBlack2 as usize, &CharacterSkillConfig::NoConfig, None);
        let e3 = Durin::damage_internal::<D>(&context, DurinDamageEnum::EBlack3 as usize, &CharacterSkillConfig::NoConfig, None);
        
        let q1 = Durin::damage_internal::<D>(&context, DurinDamageEnum::QBlack1 as usize, &CharacterSkillConfig::NoConfig, None);
        let q2 = Durin::damage_internal::<D>(&context, DurinDamageEnum::QBlack2 as usize, &CharacterSkillConfig::NoConfig, None);
        let q3 = Durin::damage_internal::<D>(&context, DurinDamageEnum::QBlack3 as usize, &CharacterSkillConfig::NoConfig, None);
        
        let q_dragon = Durin::damage_internal::<D>(&context, DurinDamageEnum::QBlackDragon as usize, &CharacterSkillConfig::NoConfig, None);

        e1.normal.expectation + e2.normal.expectation + e3.normal.expectation + q1.normal.expectation + q2.normal.expectation + q3.normal.expectation + q_dragon.normal.expectation * 16.0
    }
}
