use crate::artifacts::Artifact;
use crate::artifacts::effect_config::ArtifactEffectConfig;
use crate::attribute::{Attribute, AttributeName, SimpleAttributeGraph2};
use crate::character::{Character, CharacterName};
use crate::character::character_common_data::CharacterCommonData;
use crate::character::characters::Aino;
use crate::character::skill_config::CharacterSkillConfig;
use crate::character::traits::CharacterTrait;
use crate::common::item_config_type::{ItemConfig, ItemConfigType};
use crate::damage::{DamageContext, SimpleDamageBuilder};
use crate::enemies::Enemy;
use crate::target_functions::target_function::TargetFunctionMetaTrait;
use crate::target_functions::target_function_meta::{TargetFunctionFor, TargetFunctionMeta, TargetFunctionMetaImage};
use crate::target_functions::target_function_opt_config::TargetFunctionOptConfig;
use crate::target_functions::{TargetFunction, TargetFunctionConfig, TargetFunctionName};
use crate::team::TeamQuantization;
use crate::weapon::Weapon;
use crate::weapon::weapon_common_data::WeaponCommonData;

pub struct AinoDefaultTargetFunction {
    pub recharge_demand: f64,
}

impl AinoDefaultTargetFunction {
    pub fn new(config: &TargetFunctionConfig) -> Self {
        let recharge_demand = match *config {
            TargetFunctionConfig::AinoDefault { recharge_demand } => recharge_demand,
            _ => 1.0
        };

        AinoDefaultTargetFunction {
            recharge_demand
        }
    }
}

impl TargetFunction for AinoDefaultTargetFunction {
    fn get_target_function_opt_config(&self) -> TargetFunctionOptConfig {
        unimplemented!()
    }

    fn get_default_artifact_config(&self, team_config: &TeamQuantization) -> ArtifactEffectConfig {
        Default::default()
    }

    fn target(&self, attribute: &SimpleAttributeGraph2, character: &Character<SimpleAttributeGraph2>, weapon: &Weapon<SimpleAttributeGraph2>, artifacts: &[&Artifact], enemy: &Enemy) -> f64 {
        let context = DamageContext {
            character_common_data: &character.common_data,
            enemy, attribute
        };

        type S = <Aino as CharacterTrait>::DamageEnumType;
        let dmg_q = Aino::damage::<SimpleDamageBuilder>(
            &context, S::Q1, &CharacterSkillConfig::NoConfig, None
        ).normal.expectation;

        let recharge = attribute.get_value(AttributeName::Recharge);
        
        // 优先满足充能需求，充能不足时大幅惩罚
        let recharge_weight = if recharge >= self.recharge_demand {
            1.0
        } else {
            // 充能不足时的惩罚系数，差距越大惩罚越重
            (recharge / self.recharge_demand).powi(4)
        };

        recharge_weight * dmg_q
    }
}

impl TargetFunctionMetaTrait for AinoDefaultTargetFunction {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: TargetFunctionMeta = TargetFunctionMeta {
        name: TargetFunctionName::AinoDefault,
        name_locale: crate::common::i18n::locale!(
            zh_cn: "爱诺-精密水冷仪",
            en: "Aino-Precision Hydronic Cooler"
        ),
        description: crate::common::i18n::locale!(
            zh_cn: "后台充能辅助爱诺",
            en: "Support Aino"
        ),
        tags: "辅助",
        four: TargetFunctionFor::SomeWho(CharacterName::Aino),
        image: TargetFunctionMetaImage::Avatar
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "recharge_demand",
            title: ItemConfig::DEFAULT_RECHARGE_TITLE,
            config: ItemConfigType::Float { min: 1.0, max: 4.0, default: 2.0 },
        }
    ]);

    fn create(character: &CharacterCommonData, weapon: &WeaponCommonData, config: &TargetFunctionConfig) -> Box<dyn TargetFunction> {
        Box::new(AinoDefaultTargetFunction::new(config))
    }
}
