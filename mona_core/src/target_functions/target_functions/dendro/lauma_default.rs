use crate::artifacts::{Artifact, ArtifactSetName};
use crate::artifacts::effect_config::{ArtifactEffectConfig, ArtifactEffectConfigBuilder};
use crate::attribute::{Attribute, AttributeCommon, SimpleAttributeGraph2};
use crate::character::{Character, CharacterName};
use crate::character::character_common_data::CharacterCommonData;
use crate::character::characters::Lauma;
use crate::character::skill_config::CharacterSkillConfig;
use crate::character::traits::CharacterTrait;
use crate::common::{StatName, Element};
use crate::common::i18n::locale;
use crate::common::item_config_type::{ItemConfig, ItemConfigType};
use crate::damage::{DamageContext, SimpleDamageBuilder};
use crate::enemies::Enemy;
use crate::target_functions::{TargetFunction, TargetFunctionConfig, TargetFunctionName};
use crate::target_functions::target_function::TargetFunctionMetaTrait;
use crate::target_functions::target_function_meta::{TargetFunctionFor, TargetFunctionMeta, TargetFunctionMetaImage};
use crate::target_functions::target_function_opt_config::TargetFunctionOptConfig;
use crate::team::TeamQuantization;
use crate::weapon::Weapon;
use crate::weapon::weapon_common_data::WeaponCommonData;

pub struct LaumaDefaultTargetFunction;

impl TargetFunctionMetaTrait for LaumaDefaultTargetFunction {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: TargetFunctionMeta = TargetFunctionMeta {
        name: TargetFunctionName::LaumaDefault,
        name_locale: locale!(
            zh_cn: "菈乌玛-永月的祀歌",
            en: "Lauma-Evermoon's Sacrament Song"
        ),
        description: locale!(
            zh_cn: "使月绽放伤害最大化",
            en: "Maximize Lunar-Bloom DMG"
        ),
        tags: "输出,月绽放",
        four: TargetFunctionFor::SomeWho(CharacterName::Lauma),
        image: TargetFunctionMetaImage::Avatar,
    };

    fn create(_character: &CharacterCommonData, _weapon: &WeaponCommonData, _config: &TargetFunctionConfig) -> Box<dyn TargetFunction> {
        Box::new(LaumaDefaultTargetFunction)
    }
}

impl TargetFunction for LaumaDefaultTargetFunction {
    fn get_target_function_opt_config(&self) -> TargetFunctionOptConfig {
        unimplemented!()
    }

    fn get_default_artifact_config(&self, _team: &TeamQuantization) -> ArtifactEffectConfig {
        ArtifactEffectConfigBuilder::new()
            .flower_of_paradise_lost(4.0)
            .gilded_dreams(1, 2, 0.8)
            .realm_mirror_night(2, 1)
            .spin_moon_serenade(2, 1)
            .build()
    }

    fn target(
        &self,
        attribute: &SimpleAttributeGraph2,
        character: &Character<SimpleAttributeGraph2>,
        weapon: &Weapon<SimpleAttributeGraph2>,
        artifacts: &[&Artifact],
        enemy: &Enemy,
    ) -> f64 {
        let context = DamageContext {
            character_common_data: &character.common_data,
            attribute,
            enemy,
        };

        type S = <Lauma as CharacterTrait>::DamageEnumType;

        // 计算E技能长按二段月绽放伤害（SkillHold2）
        let skill_hold2_damage = Lauma::damage_internal::<SimpleDamageBuilder>(
            &context,
            S::SkillHold2 as usize,
            &CharacterSkillConfig::NoConfig,
            None,
        );

        let dmg1_expectation = if let Some(dmg) = skill_hold2_damage.direct_moonbloom {
            dmg.expectation
        } else {
            0.0
        };
        
        // 六命霜林圣域额外月绽放伤害（C6Sanctuary）
        let dmg2_expectation = if character.common_data.constellation >= 6 {
            let c6_damage = Lauma::damage_internal::<SimpleDamageBuilder>(
                &context,
                S::C6Sanctuary as usize,
                &CharacterSkillConfig::NoConfig,
                None,
            );
            if let Some(dmg) = c6_damage.direct_moonbloom {
                dmg.expectation
            } else {
                0.0
            }
        } else {
            0.0
        };
        
        dmg1_expectation + dmg2_expectation
    }
}
