use crate::attribute::{Attribute, AttributeName, AttributeCommon, SimpleAttributeGraph2};
use crate::character::{CharacterName, CharacterStaticData, Character};
use crate::character::character_common_data::CharacterCommonData;
use crate::character::characters::Ineffa;
use crate::character::skill_config::CharacterSkillConfig;
use crate::character::traits::CharacterTrait;
use crate::common::i18n::locale;
use crate::common::item_config_type::{ItemConfig, ItemConfigType};
use crate::common::{StatName, WeaponType, Element, SkillType};
use crate::damage::{DamageContext, SimpleDamageBuilder};
use crate::damage::level_coefficient::LEVEL_MULTIPLIER;
use crate::target_functions::{TargetFunction, TargetFunctionConfig, TargetFunctionName};
use crate::target_functions::target_function::TargetFunctionMetaTrait;
use crate::target_functions::target_function_meta::{TargetFunctionFor, TargetFunctionMeta, TargetFunctionMetaImage};
use crate::target_functions::target_function_opt_config::TargetFunctionOptConfig;
use crate::team::TeamQuantization;
use crate::weapon::{weapon_common_data::WeaponCommonData, Weapon};
use crate::artifacts::{Artifact, ArtifactSetName};
use crate::artifacts::effect_config::{ArtifactEffectConfig, ArtifactEffectConfigBuilder};
use crate::enemies::Enemy;

pub struct IneffaDefaultTargetFunction {
    pub overclocking_rate: f64,
}

impl TargetFunctionMetaTrait for IneffaDefaultTargetFunction {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: TargetFunctionMeta = TargetFunctionMeta {
        name: TargetFunctionName::IneffaDefault,
        name_locale: locale!(
            zh_cn: "伊涅芙-月光机师",
            en: "Ineffa-Mechanical Moon"
        ),
        description: locale!(
            zh_cn: "一轮输出：一次反应月感电+一次直伤月感电+一次薇尔琪塔放电伤害",
            en: "One Round: Reaction Moon Electro + Direct Moon Electro + Vilkita Discharge DMG"
        ),
        tags: "输出",
        four: TargetFunctionFor::SomeWho(CharacterName::Ineffa),
        image: TargetFunctionMetaImage::Avatar
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = None;

    fn create(character: &CharacterCommonData, weapon: &WeaponCommonData, config: &TargetFunctionConfig) -> Box<dyn TargetFunction> {
        Box::new(IneffaDefaultTargetFunction {
            overclocking_rate: 0.8 // 保留字段但不使用
        })
    }
}

impl TargetFunction for IneffaDefaultTargetFunction {
    fn get_target_function_opt_config(&self) -> TargetFunctionOptConfig {
        unimplemented!()
    }

    fn get_default_artifact_config(&self, _team_config: &TeamQuantization) -> ArtifactEffectConfig {
        ArtifactEffectConfigBuilder::new()
            .realm_mirror_night(2, 1)
            .spin_moon_serenade(2, 1)
            .aubade_of_morningstar_and_moon(1.0, true)
            .build()
    }

    fn target(&self, attribute: &SimpleAttributeGraph2, character: &Character<SimpleAttributeGraph2>, weapon: &Weapon<SimpleAttributeGraph2>, artifacts: &[&Artifact], enemy: &Enemy) -> f64 {
        let context: DamageContext<'_, SimpleAttributeGraph2> = DamageContext {
            character_common_data: &character.common_data,
            attribute, enemy
        };

        type S = <Ineffa as CharacterTrait>::DamageEnumType;
        let config = CharacterSkillConfig::Ineffa;

        // 1. 一次薇尔琪塔放电伤害 (普通雷伤)
        let dmg_vilkita = Ineffa::damage_internal::<SimpleDamageBuilder>(&context, S::VilkitaDischarge as usize, &config, None);
        let electro_damage = dmg_vilkita.normal.expectation;

        // 2. 一次反应月感电伤害 (Reaction)
        // 使用 SimpleDamageBuilder 自动计算的反应伤害，确保包含所有加成（如通用月曜反应增伤、抗性削减等）
        let moonelectro_reaction_damage = dmg_vilkita.moonelectro.map(|d| d.expectation).unwrap_or(0.0);

        // 3. 一次直伤月感电 (天赋2：频率超限回路)
        // 使用 SimpleDamageBuilder 自动计算的直伤月感电，确保公式与引擎一致
        let dmg_overclocking = Ineffa::damage_internal::<SimpleDamageBuilder>(&context, S::TalentOverclocking as usize, &config, None);
        let direct_moonelectro_damage = dmg_overclocking.direct_moonelectro.map(|d| d.expectation).unwrap_or(0.0);

        // 总伤害 = 一次反应月感电 + 一次直伤月感电 + 一次薇尔琪塔放电伤害
        let total_damage = electro_damage + moonelectro_reaction_damage + direct_moonelectro_damage;

        total_damage
    }
}
