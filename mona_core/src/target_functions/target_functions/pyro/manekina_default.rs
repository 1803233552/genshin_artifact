use crate::character::CharacterName;
use crate::character::characters::pyro::manekina_pyro::ManekinaDamageEnum;
use crate::character::character_common_data::CharacterCommonData;
use crate::target_functions::{TargetFunction, TargetFunctionConfig, TargetFunctionName};
use crate::target_functions::target_function::TargetFunctionMetaTrait;
use crate::target_functions::target_function_meta::{TargetFunctionFor, TargetFunctionMeta, TargetFunctionMetaImage};
use crate::target_functions::target_function_opt_config::TargetFunctionOptConfig;
use crate::weapon::weapon_common_data::WeaponCommonData;
use crate::attribute::{SimpleAttributeGraph2};
use crate::enemies::Enemy;
use crate::damage::{DamageContext, SimpleDamageBuilder};
use crate::common::item_config_type::ItemConfig;

pub struct ManekinaDefaultTargetFunction;

impl TargetFunction for ManekinaDefaultTargetFunction {
    fn get_target_function_opt_config(&self) -> TargetFunctionOptConfig {
        unimplemented!()
    }

    fn get_default_artifact_config(&self, _team_config: &crate::team::TeamQuantization) -> crate::artifacts::effect_config::ArtifactEffectConfig {
        crate::artifacts::effect_config::ArtifactEffectConfig::default()
    }

    fn target(
        &self,
        attribute: &SimpleAttributeGraph2,
        character: &crate::character::Character<SimpleAttributeGraph2>,
        _weapon: &crate::weapon::Weapon<SimpleAttributeGraph2>,
        _artifacts: &[&crate::artifacts::Artifact],
        enemy: &Enemy
    ) -> f64 {
        let context = DamageContext {
            character_common_data: &character.common_data,
            enemy,
            attribute
        };

        // QDmg1 is the target
        let damage = crate::character::characters::damage::<SimpleDamageBuilder>(
            &context,
            ManekinaDamageEnum::QDmg1 as usize,
            &crate::character::skill_config::CharacterSkillConfig::NoConfig,
            None
        );
        damage.normal.expectation
    }
}

macro_rules! manekina_tf {
    ($name: ident, $character: ident, $target_name: ident, $zh: expr, $en: expr) => {
        pub struct $name;

        impl TargetFunction for $name {
            fn get_target_function_opt_config(&self) -> TargetFunctionOptConfig {
                ManekinaDefaultTargetFunction {}.get_target_function_opt_config()
            }

            fn get_default_artifact_config(&self, team_config: &crate::team::TeamQuantization) -> crate::artifacts::effect_config::ArtifactEffectConfig {
                ManekinaDefaultTargetFunction {}.get_default_artifact_config(team_config)
            }

            fn target(
                &self,
                attribute: &SimpleAttributeGraph2,
                character: &crate::character::Character<SimpleAttributeGraph2>,
                weapon: &crate::weapon::Weapon<SimpleAttributeGraph2>,
                artifacts: &[&crate::artifacts::Artifact],
                enemy: &Enemy
            ) -> f64 {
                ManekinaDefaultTargetFunction {}.target(attribute, character, weapon, artifacts, enemy)
            }
        }

        impl TargetFunctionMetaTrait for $name {
            #[cfg(not(target_family = "wasm"))]
            const META_DATA: TargetFunctionMeta = TargetFunctionMeta {
                name: TargetFunctionName::$target_name,
                name_locale: crate::common::i18n::locale!(
                    zh_cn: $zh,
                    en: $en
                ),
                description: crate::common::i18n::locale!(
                    zh_cn: "最大化禁限区域生成伤害",
                    en: "Maximize Forbidden Zone Generation DMG"
                ),
                tags: "输出",
                four: TargetFunctionFor::SomeWho(CharacterName::$character),
                image: TargetFunctionMetaImage::Avatar
            };

            #[cfg(not(target_family = "wasm"))]
            const CONFIG: Option<&'static [ItemConfig]> = None;

            fn create(_character: &CharacterCommonData, _weapon: &WeaponCommonData, _config: &TargetFunctionConfig) -> Box<dyn TargetFunction> {
                Box::new($name)
            }
        }
    };
}

manekina_tf!(ManekinaAnemoDefaultTargetFunction, ManekinaAnemo, ManekinaAnemoDefault, "奇偶-风", "Manekina-Anemo");
manekina_tf!(ManekinaCryoDefaultTargetFunction, ManekinaCryo, ManekinaCryoDefault, "奇偶-冰", "Manekina-Cryo");
manekina_tf!(ManekinaDendroDefaultTargetFunction, ManekinaDendro, ManekinaDendroDefault, "奇偶-草", "Manekina-Dendro");
manekina_tf!(ManekinaElectroDefaultTargetFunction, ManekinaElectro, ManekinaElectroDefault, "奇偶-雷", "Manekina-Electro");
manekina_tf!(ManekinaGeoDefaultTargetFunction, ManekinaGeo, ManekinaGeoDefault, "奇偶-岩", "Manekina-Geo");
manekina_tf!(ManekinaHydroDefaultTargetFunction, ManekinaHydro, ManekinaHydroDefault, "奇偶-水", "Manekina-Hydro");
manekina_tf!(ManekinaPyroDefaultTargetFunction, ManekinaPyro, ManekinaPyroDefault, "奇偶-火", "Manekina-Pyro");
