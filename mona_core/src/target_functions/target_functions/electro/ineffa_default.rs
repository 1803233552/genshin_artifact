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
        TargetFunctionOptConfig {
            atk_fixed: 0.0,
            atk_percentage: 1.0,
            hp_fixed: 0.0,
            hp_percentage: 0.0,
            def_fixed: 0.0,
            def_percentage: 0.0,
            recharge: 0.3,
            elemental_mastery: 1.0, // 提高元素精通权重，因为影响月感电伤害
            critical: 1.0,
            critical_damage: 1.0,
            healing_bonus: 0.0,
            bonus_electro: 1.5, // 降低雷伤加成权重，因为直伤月感电不受益
            bonus_pyro: 0.0,
            bonus_hydro: 0.0,
            bonus_anemo: 0.0,
            bonus_cryo: 0.0,
            bonus_geo: 0.0,
            bonus_dendro: 0.0,
            bonus_physical: 0.0,
            sand_main_stats: vec![
                StatName::ATKPercentage,
                StatName::ElementalMastery,
                StatName::Recharge,
            ],
            goblet_main_stats: vec![
                StatName::ElectroBonus,
                StatName::ATKPercentage,
            ],
            head_main_stats: vec![
                StatName::CriticalRate,
                StatName::CriticalDamage,
                StatName::ATKPercentage,
            ],
            set_names: Some(vec![
                ArtifactSetName::GildedDreams,
                ArtifactSetName::WanderersTroupe,
                ArtifactSetName::ThunderingFury,
                ArtifactSetName::GladiatorsFinale,
            ]),
            very_critical_set_names: None,
            normal_threshold: TargetFunctionOptConfig::DEFAULT_NORMAL_THRESHOLD,
            critical_threshold: TargetFunctionOptConfig::DEFAULT_CRITICAL_THRESHOLD,
            very_critical_threshold: TargetFunctionOptConfig::DEFAULT_VERY_CRITICAL_THRESHOLD,
        }
    }

    fn get_default_artifact_config(&self, team_config: &TeamQuantization) -> ArtifactEffectConfig {
        ArtifactEffectConfigBuilder::new()
            .realm_mirror_night(2, 1)
            .spin_moon_serenade(2, 1)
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
