use crate::artifacts::effect_config::{ArtifactEffectConfig, ArtifactEffectConfigBuilder};
use crate::attribute::SimpleAttributeGraph2;
use crate::character::Character;
use crate::character::character_common_data::CharacterCommonData;
use crate::character::characters::cryo::sandrone::Sandrone;
use crate::character::prelude::CharacterTrait;
use crate::character::CharacterName;
use crate::character::skill_config::CharacterSkillConfig;
use crate::damage::{DamageContext, SimpleDamageBuilder};
use crate::enemies::Enemy;
use crate::target_functions::target_function::TargetFunctionMetaTrait;
use crate::target_functions::target_function_meta::{TargetFunctionFor, TargetFunctionMeta, TargetFunctionMetaImage};
use crate::target_functions::target_function_opt_config::TargetFunctionOptConfig;
use crate::target_functions::{TargetFunction, TargetFunctionConfig, TargetFunctionName};
use crate::team::TeamQuantization;
use crate::weapon::Weapon;
use crate::weapon::weapon_common_data::WeaponCommonData;
use crate::artifacts::Artifact;
use crate::common::StatName;

pub struct SandroneDefaultTargetFunction;

impl TargetFunctionMetaTrait for SandroneDefaultTargetFunction {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: TargetFunctionMeta = TargetFunctionMeta {
        name: TargetFunctionName::SandroneDefault,
        name_locale: crate::common::i18n::locale!(
            zh_cn: "桑多涅-镜水析谬",
            en: "Sandrone-Stellar Mechanic"
        ),
        description: crate::common::i18n::locale!(
            zh_cn: "重击冷凝射线·星超导期望伤害",
            en: "Charged Condensed Ray Stellar Conduct Expected DMG"
        ),
        tags: "输出",
        four: TargetFunctionFor::SomeWho(CharacterName::Sandrone),
        image: TargetFunctionMetaImage::Avatar
    };

    fn create(_character: &CharacterCommonData, _weapon: &WeaponCommonData, _config: &TargetFunctionConfig) -> Box<dyn TargetFunction> {
        Box::new(SandroneDefaultTargetFunction)
    }
}

impl TargetFunction for SandroneDefaultTargetFunction {
    fn get_target_function_opt_config(&self) -> TargetFunctionOptConfig {
        TargetFunctionOptConfig {
            atk_fixed: 0.0,
            atk_percentage: 1.0,
            hp_fixed: 0.0,
            hp_percentage: 0.0,
            def_fixed: 0.0,
            def_percentage: 0.0,
            recharge: 0.0,
            elemental_mastery: 0.5,
            critical: 1.0,
            critical_damage: 1.0,
            healing_bonus: 0.0,
            bonus_electro: 0.0,
            bonus_pyro: 0.0,
            bonus_hydro: 0.0,
            bonus_anemo: 0.0,
            bonus_cryo: 1.0,
            bonus_geo: 0.0,
            bonus_dendro: 0.0,
            bonus_physical: 0.0,
            sand_main_stats: vec![
                StatName::ATKPercentage,
                StatName::CriticalRate,
                StatName::CriticalDamage,
            ],
            goblet_main_stats: vec![
                StatName::CryoBonus,
                StatName::ATKPercentage,
            ],
            head_main_stats: vec![
                StatName::CriticalRate,
                StatName::CriticalDamage,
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
        ArtifactEffectConfigBuilder::new()
            .disenchantment_in_deep_shadow(1.0)
            .build()
    }

    fn target(&self, attribute: &SimpleAttributeGraph2, character: &Character<SimpleAttributeGraph2>, _weapon: &Weapon<SimpleAttributeGraph2>, _artifacts: &[&Artifact], enemy: &Enemy) -> f64 {
        let context = DamageContext {
            character_common_data: &character.common_data,
            attribute, enemy
        };

        type S = <Sandrone as CharacterTrait>::DamageEnumType;
        let config = CharacterSkillConfig::Sandrone {
            c2_ray_stacks: 0.0,
            prism_overcharge: false,
            burst_tactics_stacks: 0.0,
            stellarconduct_hits: 0.0,
        };

        let dmg_ray = Sandrone::damage_internal::<SimpleDamageBuilder>(&context, S::ChargedRayStellar as usize, &config, None);
        dmg_ray.direct_stellarconduct.map(|d| d.expectation).unwrap_or(0.0)
    }
}
