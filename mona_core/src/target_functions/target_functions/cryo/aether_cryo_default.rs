use crate::artifacts::effect_config::ArtifactEffectConfig;
use crate::artifacts::Artifact;
use crate::attribute::{Attribute, AttributeName, SimpleAttributeGraph2};
use crate::character::character_common_data::CharacterCommonData;
use crate::character::characters::traveller::aether_cryo::AetherCryo;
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

pub struct AetherCryoDefaultTargetFunction;

impl TargetFunction for AetherCryoDefaultTargetFunction {
    fn get_target_function_opt_config(&self) -> TargetFunctionOptConfig {
        unimplemented!()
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
        enemy: &Enemy,
    ) -> f64 {
        let context = DamageContext {
            character_common_data: &character.common_data,
            attribute,
            enemy,
        };
        type S = <AetherCryo as CharacterTrait>::DamageEnumType;
        let radiance_mode = attribute
            .get_value(AttributeName::AetherCryoRadianceMode)
            .round()
            .clamp(0.0, 2.0) as usize;
        let config = CharacterSkillConfig::AetherCryo {
            e_infusion: true,
            radiance_mode,
        };
        let damage =
            |skill| AetherCryo::damage::<SimpleDamageBuilder>(&context, skill, &config, None);

        let normal_combo =
            (damage(S::Normal1).normal.expectation + damage(S::Normal2).normal.expectation) * 3.0;
        let plunging = damage(S::Plunging2).normal.expectation;
        let charged = match radiance_mode {
            1 => {
                damage(S::ChargedIceCondensation1)
                    .direct_stellarconduct
                    .expect("冰旅行者星超导冰凝重击应生成直伤星超导结果")
                    .expectation
                    + damage(S::ChargedIceCondensation2)
                        .direct_stellarconduct
                        .expect("冰旅行者星超导冰凝重击应生成直伤星超导结果")
                        .expectation
            }
            2 => {
                damage(S::ChargedIceCondensation1)
                    .direct_stellarswirl
                    .expect("冰旅行者星扩散冰凝重击应生成直伤星扩散结果")
                    .expectation
                    + damage(S::ChargedIceCondensation2)
                        .direct_stellarswirl
                        .expect("冰旅行者星扩散冰凝重击应生成直伤星扩散结果")
                        .expectation
            }
            _ => damage(S::Charged1).normal.expectation + damage(S::Charged2).normal.expectation,
        };
        let burst_skill = match radiance_mode {
            1 => S::StellarBurst,
            2 => S::StellarSwirlBurst,
            _ => S::Burst,
        };
        let burst_result = damage(burst_skill);
        let burst = match radiance_mode {
            1 => {
                burst_result
                    .direct_stellarconduct
                    .expect("冰旅行者星超导爆发应生成直伤星超导结果")
                    .expectation
            }
            2 => {
                burst_result
                    .direct_stellarswirl
                    .expect("冰旅行者星扩散爆发应生成直伤星扩散结果")
                    .expectation
            }
            _ => burst_result.normal.expectation,
        };
        let burst_hits = if attribute.get_value(AttributeName::AetherCryoColdGlowStacks) >= 8.0 {
            5.0
        } else {
            3.0
        };

        normal_combo + plunging + charged + burst * burst_hits
    }
}

impl TargetFunctionMetaTrait for AetherCryoDefaultTargetFunction {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: TargetFunctionMeta = TargetFunctionMeta {
        name: TargetFunctionName::AetherCryoDefault,
        name_locale: locale!(zh_cn: "空-冰-聚冰成锋输出", en: "Aether(Cryo)-Glacial Spear DPS"),
        description: locale!(zh_cn: "最大化三轮一、二段普攻、低空坠地冲击、重击/冰凝重击与聚冰成锋连段的期望伤害", en: "Maximize the expected damage of three Normal Attack 1-2 strings, a low plunge, Charged/Ice Condensation attacks, and Glacial Spear"),
        tags: "输出",
        four: TargetFunctionFor::SomeWho(CharacterName::AetherCryo),
        image: TargetFunctionMetaImage::Avatar,
    };

    fn create(
        _character: &CharacterCommonData,
        _weapon: &WeaponCommonData,
        _config: &TargetFunctionConfig,
    ) -> Box<dyn TargetFunction> {
        Box::new(AetherCryoDefaultTargetFunction)
    }
}
