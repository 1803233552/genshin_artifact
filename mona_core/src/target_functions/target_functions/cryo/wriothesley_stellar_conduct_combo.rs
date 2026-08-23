use crate::artifacts::effect_config::{ArtifactEffectConfig, ArtifactEffectConfigBuilder};
use crate::artifacts::Artifact;
use crate::attribute::SimpleAttributeGraph2;
use crate::character::character_common_data::CharacterCommonData;
use crate::character::characters::Wriothesley;
use crate::character::skill_config::CharacterSkillConfig;
use crate::character::traits::CharacterTrait;
use crate::character::{Character, CharacterName};
use crate::common::i18n::locale;
use crate::damage::{DamageContext, SimpleDamageBuilder};
use crate::enemies::Enemy;
use crate::target_functions::target_function::TargetFunctionMetaTrait;
use crate::target_functions::target_function_meta::{
    TargetFunctionFor, TargetFunctionMeta, TargetFunctionMetaImage,
};
use crate::target_functions::target_function_opt_config::TargetFunctionOptConfig;
use crate::target_functions::{TargetFunction, TargetFunctionConfig, TargetFunctionName};
use crate::team::TeamQuantization;
use crate::weapon::weapon_common_data::WeaponCommonData;
use crate::weapon::Weapon;

pub struct WriothesleyStellarConductComboTargetFunction;

impl TargetFunction for WriothesleyStellarConductComboTargetFunction {
    fn get_target_function_opt_config(&self) -> TargetFunctionOptConfig {
        unimplemented!()
    }

    fn get_default_artifact_config(&self, _team_config: &TeamQuantization) -> ArtifactEffectConfig {
        ArtifactEffectConfigBuilder::new()
            .marechaussee_hunter(3.0)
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
        let config = CharacterSkillConfig::Wriothesley {
            under_chilling_penalty: true,
            stellar_conduct_state: true,
        };
        type S = <Wriothesley as CharacterTrait>::DamageEnumType;

        let normal = |skill| {
            Wriothesley::damage::<SimpleDamageBuilder>(&context, skill, &config, None)
                .normal
                .expectation
        };
        let stellar_conduct = |skill| {
            Wriothesley::damage::<SimpleDamageBuilder>(&context, skill, &config, None)
                .direct_stellarconduct
                .map(|damage| damage.expectation)
                .unwrap_or(0.0)
        };

        normal(S::Normal1)
            + normal(S::Normal2)
            + stellar_conduct(S::Normal3Stellar)
            + normal(S::Normal4Div2)
            + normal(S::Normal4Div2)
            + stellar_conduct(S::Normal5Stellar)
            + stellar_conduct(S::TianhuiVaultStellar)
            + stellar_conduct(S::Normal5C6IceConeStellar)
            + stellar_conduct(S::TianhuiVaultC6IceConeStellar)
    }
}

impl TargetFunctionMetaTrait for WriothesleyStellarConductComboTargetFunction {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: TargetFunctionMeta = TargetFunctionMeta {
        name: TargetFunctionName::WriothesleyStellarConductCombo,
        name_locale: locale!(
            zh_cn: "莱欧斯利-辉映·星超导连段",
            en: "Wriothesley-Stellar Conduct Combo"
        ),
        description: locale!(
            zh_cn: "最大化一套辉映·星超导普攻连段与天辉·凌跃拳的期望伤害",
            en: "Maximize the expected DMG of a Stellar Conduct normal attack combo and Radiant Vault Fist"
        ),
        tags: "输出,星超导",
        four: TargetFunctionFor::SomeWho(CharacterName::Wriothesley),
        image: TargetFunctionMetaImage::Avatar,
    };

    fn create(
        _character: &CharacterCommonData,
        _weapon: &WeaponCommonData,
        _config: &TargetFunctionConfig,
    ) -> Box<dyn TargetFunction> {
        Box::new(WriothesleyStellarConductComboTargetFunction)
    }
}
