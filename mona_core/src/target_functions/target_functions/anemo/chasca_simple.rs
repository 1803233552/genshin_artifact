use crate::artifacts::Artifact;
use crate::artifacts::effect_config::{ArtifactEffectConfig, ArtifactEffectConfigBuilder};
use crate::attribute::SimpleAttributeGraph2;
use crate::character::{Character, CharacterName};
use crate::character::character_common_data::CharacterCommonData;
use crate::character::characters::Chasca;
use crate::character::skill_config::CharacterSkillConfig;
use crate::character::traits::CharacterTrait;
use crate::common::i18n::locale;
use crate::damage::{DamageContext, SimpleDamageBuilder};
use crate::enemies::Enemy;
use crate::target_functions::target_function::TargetFunctionMetaTrait;
use crate::target_functions::target_function_meta::{TargetFunctionFor, TargetFunctionMeta, TargetFunctionMetaImage};
use crate::target_functions::target_function_opt_config::TargetFunctionOptConfig;
use crate::target_functions::{TargetFunction, TargetFunctionConfig, TargetFunctionName};
use crate::team::TeamQuantization;
use crate::weapon::Weapon;
use crate::weapon::weapon_common_data::WeaponCommonData;

pub struct ChascaSimpleTargetFunction;

impl TargetFunction for ChascaSimpleTargetFunction {
    fn get_target_function_opt_config(&self) -> TargetFunctionOptConfig {
        unimplemented!()
    }

    fn get_default_artifact_config(&self, _team_config: &TeamQuantization) -> ArtifactEffectConfig {
        ArtifactEffectConfigBuilder::new()
            .obsidian_codex(1.0, 1.0)
            .build()
    }

    fn target(&self, attribute: &SimpleAttributeGraph2, character: &Character<SimpleAttributeGraph2>, _weapon: &Weapon<SimpleAttributeGraph2>, _artifacts: &[&Artifact], enemy: &Enemy) -> f64 {
        let context: DamageContext<'_, SimpleAttributeGraph2> = DamageContext {
            character_common_data: &character.common_data,
            attribute, enemy
        };

        type S = <Chasca as CharacterTrait>::DamageEnumType;
        let dmg = Chasca::damage::<SimpleDamageBuilder>(
            &context, S::E3, &CharacterSkillConfig::Chasca { element_count: 0, c6_rate: 0.0 }, None
        );

        dmg.normal.expectation
    }
}

impl TargetFunctionMetaTrait for ChascaSimpleTargetFunction {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: TargetFunctionMeta = TargetFunctionMeta {
        name: TargetFunctionName::ChascaSimple,
        name_locale: locale!(
            zh_cn: "恰斯卡-巡宇翦定",
            en: "Chasca-Skyborne Arbiter"
        ),
        description: locale!(
            zh_cn: "最大化单颗风弹伤害（不染色的基础面板参考）",
            en: "Maximize Shadowhunt Shell DMG (Simple baseline)"
        ),
        tags: "",
        four: TargetFunctionFor::SomeWho(CharacterName::Chasca),
        image: TargetFunctionMetaImage::Avatar,
    };

    fn create(_character: &CharacterCommonData, _weapon: &WeaponCommonData, _config: &TargetFunctionConfig) -> Box<dyn TargetFunction> {
        Box::new(ChascaSimpleTargetFunction)
    }
}
