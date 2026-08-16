use crate::artifacts::effect_config::{ArtifactEffectConfig, ArtifactEffectConfigBuilder};
use crate::artifacts::Artifact;
use crate::attribute::SimpleAttributeGraph2;
use crate::character::character_common_data::CharacterCommonData;
use crate::character::characters::electro::alyosha::Alyosha;
use crate::character::prelude::CharacterTrait;
use crate::character::skill_config::CharacterSkillConfig;
use crate::character::{Character, CharacterName};
use crate::common::i18n::locale;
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

pub struct AlyoshaDefaultTargetFunction;

impl TargetFunction for AlyoshaDefaultTargetFunction {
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
            critical: 1.0,
            critical_damage: 1.0,
            healing_bonus: 0.5,
            bonus_electro: 1.0,
            bonus_pyro: 0.0,
            bonus_hydro: 0.0,
            bonus_anemo: 0.0,
            bonus_cryo: 0.0,
            bonus_geo: 0.0,
            bonus_dendro: 0.0,
            bonus_physical: 0.0,
            sand_main_stats: vec![StatName::Recharge, StatName::ATKPercentage],
            goblet_main_stats: vec![StatName::ElectroBonus, StatName::ATKPercentage],
            head_main_stats: vec![StatName::CriticalRate, StatName::CriticalDamage, StatName::HealingBonus],
            set_names: None,
            very_critical_set_names: None,
            normal_threshold: TargetFunctionOptConfig::DEFAULT_NORMAL_THRESHOLD,
            critical_threshold: TargetFunctionOptConfig::DEFAULT_CRITICAL_THRESHOLD,
            very_critical_threshold: TargetFunctionOptConfig::DEFAULT_VERY_CRITICAL_THRESHOLD,
        }
    }

    fn get_default_artifact_config(&self, _team_config: &TeamQuantization) -> ArtifactEffectConfig {
        ArtifactEffectConfigBuilder::new()
            .noblesse_oblige(1.0)
            .heart_of_the_furnace(1.0)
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
        type S = <Alyosha as CharacterTrait>::DamageEnumType;
        let config = CharacterSkillConfig::NoConfig;

        let e = Alyosha::damage::<SimpleDamageBuilder>(&context, S::EPress, &config, None).normal.expectation;
        let field = Alyosha::damage::<SimpleDamageBuilder>(&context, S::QField, &config, None).normal.expectation;
        let tugarin = Alyosha::damage::<SimpleDamageBuilder>(&context, S::QTugarin, &config, None).normal.expectation;
        let heal = Alyosha::damage::<SimpleDamageBuilder>(&context, S::QTugarinHeal, &config, None).normal.expectation;
        let c4_heal = if character.common_data.constellation >= 4 {
            Alyosha::damage::<SimpleDamageBuilder>(&context, S::C4TugarinHeal, &config, None).normal.expectation
        } else {
            0.0
        };
        let attack_count = if character.common_data.constellation >= 2 { 10.0 } else { 7.0 };

        e + attack_count * (field + tugarin) + attack_count * (heal + c4_heal)
    }
}

impl TargetFunctionMetaTrait for AlyoshaDefaultTargetFunction {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: TargetFunctionMeta = TargetFunctionMeta {
        name: TargetFunctionName::AlyoshaDefault,
        name_locale: locale!(zh_cn: "阿罗夏-守猎进踞", en: "Alyosha-Hunter's Advance"),
        description: locale!(
            zh_cn: "最大化一次战技与完整元素爆发期间的伤害及治疗总量",
            en: "Maximize total damage and healing from one Skill and a full Burst duration"
        ),
        tags: "输出,治疗",
        four: TargetFunctionFor::SomeWho(CharacterName::Alyosha),
        image: TargetFunctionMetaImage::Avatar,
    };

    fn create(
        _character: &CharacterCommonData,
        _weapon: &WeaponCommonData,
        _config: &TargetFunctionConfig,
    ) -> Box<dyn TargetFunction> {
        Box::new(AlyoshaDefaultTargetFunction)
    }
}
