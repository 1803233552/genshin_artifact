use crate::artifacts::{Artifact, ArtifactSetName};
use crate::artifacts::effect_config::{ArtifactEffectConfig, ArtifactEffectConfigBuilder};
use crate::attribute::SimpleAttributeGraph2;
use crate::character::{Character, CharacterName};
use crate::character::character_common_data::CharacterCommonData;
use crate::character::characters::Gaming;
use crate::character::skill_config::CharacterSkillConfig;
use crate::character::traits::CharacterTrait;
use crate::common::{Element, StatName};
use crate::common::item_config_type::ItemConfig;
use crate::damage::{DamageContext, SimpleDamageBuilder};
use crate::enemies::Enemy;
use crate::target_functions::target_function_meta::{TargetFunctionFor, TargetFunctionMeta, TargetFunctionMetaImage};
use crate::target_functions::target_function_opt_config::TargetFunctionOptConfig;
use crate::target_functions::{TargetFunction, TargetFunctionConfig, TargetFunctionName};
use crate::target_functions::target_function::TargetFunctionMetaTrait;
use crate::team::TeamQuantization;
use crate::weapon::Weapon;
use crate::weapon::weapon_common_data::WeaponCommonData;

pub struct GamingDefaultTargetFunction {
    pub melt_rate: f64,
    pub vaporize_rate: f64,
}

impl TargetFunctionMetaTrait for GamingDefaultTargetFunction {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: TargetFunctionMeta = TargetFunctionMeta {
        name: TargetFunctionName::GamingDefault,
        name_locale: crate::common::i18n::locale!(
            zh_cn: "嘉明-狻猊舞者",
            en: "Gaming-Default"
        ),
        description: crate::common::i18n::locale!(
            zh_cn: "普通输出嘉明",
            en: "DPS Gaming"
        ),
        tags: "输出",
        four: TargetFunctionFor::SomeWho(CharacterName::Gaming),
        image: TargetFunctionMetaImage::Avatar
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "melt_rate",
            title: crate::common::i18n::locale!(
                zh_cn: "融化占比",
                en: "Melt Ratio",
            ),
            config: ItemConfig::RATE01_TYPE
        },
        ItemConfig {
            name: "vaporize_rate",
            title: crate::common::i18n::locale!(
                zh_cn: "蒸发占比",
                en: "Vaporize Ratio",
            ),
            config: ItemConfig::RATE01_TYPE
        }
    ]);

    fn create(_character: &CharacterCommonData, _weapon: &WeaponCommonData, config: &TargetFunctionConfig) -> Box<dyn TargetFunction> {
        let (mut melt_rate, mut vaporize_rate) = match *config {
            TargetFunctionConfig::GamingDefault { melt_rate, vaporize_rate } => (melt_rate, vaporize_rate),
            _ => (0.0, 0.0)
        };

        let sum = melt_rate + vaporize_rate;
        if sum > 1.0 {
            melt_rate /= sum;
            vaporize_rate /= sum;
        }

        Box::new(GamingDefaultTargetFunction {
            melt_rate, vaporize_rate
        })
    }
}

impl TargetFunction for GamingDefaultTargetFunction {
    fn get_target_function_opt_config(&self) -> TargetFunctionOptConfig {
        TargetFunctionOptConfig {
            atk_fixed: 0.1,
            atk_percentage: 1.0,
            hp_fixed: 0.0,
            hp_percentage: 0.0,
            def_fixed: 0.0,
            def_percentage: 0.0,
            recharge: 0.0,
            elemental_mastery: (self.vaporize_rate + self.melt_rate).clamp(0.0, 1.0),
            critical: 1.0,
            critical_damage: 1.0,
            healing_bonus: 0.0,
            bonus_electro: 0.0,
            bonus_pyro: 2.0,
            bonus_hydro: 0.0,
            bonus_anemo: 0.0,
            bonus_cryo: 0.0,
            bonus_geo: 0.0,
            bonus_dendro: 0.0,
            bonus_physical: 0.0,
            sand_main_stats: vec![
                StatName::ATKPercentage,
                StatName::ElementalMastery
            ],
            goblet_main_stats: vec![
                StatName::PyroBonus,
                StatName::ATKPercentage
            ],
            head_main_stats: vec![
                StatName::CriticalRate,
                StatName::CriticalDamage,
                StatName::ATKPercentage,
            ],
            set_names: Some(vec![
                ArtifactSetName::LongNightsOath,
                ArtifactSetName::MarechausseeHunter,
                ArtifactSetName::CrimsonWitchOfFlames,
            ]),
            very_critical_set_names: None,
            normal_threshold: TargetFunctionOptConfig::DEFAULT_NORMAL_THRESHOLD,
            critical_threshold: TargetFunctionOptConfig::DEFAULT_CRITICAL_THRESHOLD,
            very_critical_threshold: TargetFunctionOptConfig::DEFAULT_VERY_CRITICAL_THRESHOLD
        }
    }

    fn get_default_artifact_config(&self, _team_config: &TeamQuantization) -> ArtifactEffectConfig {
        ArtifactEffectConfigBuilder::new()
            .crimson_witch_of_flames(3.0)
            .long_nights_oath(5.0)
            .marechaussee_hunter(3.0)
            .build()
    }

    fn target(&self, attribute: &SimpleAttributeGraph2, character: &Character<SimpleAttributeGraph2>, _weapon: &Weapon<SimpleAttributeGraph2>, _artifacts: &[&Artifact], enemy: &Enemy) -> f64 {
        let context: DamageContext<'_, SimpleAttributeGraph2> = DamageContext {
            character_common_data: &character.common_data,
            attribute, enemy
        };

        const CONFIG: CharacterSkillConfig = CharacterSkillConfig::Gaming { pyro: true };
        type S = <Gaming as CharacterTrait>::DamageEnumType;

        let dmg_e = Gaming::damage::<SimpleDamageBuilder>(
            &context, S::E1, &CONFIG, None
        );

        let reaction_dmg = Gaming::damage::<SimpleDamageBuilder>(
            &context, S::E1, &CONFIG, None
        );

        let normal_dmg = dmg_e.normal.expectation;
        let melt_dmg = reaction_dmg.melt.unwrap().expectation;
        let vaporize_dmg = reaction_dmg.vaporize.unwrap().expectation;

        let avg_dmg = normal_dmg * (1.0 - self.melt_rate - self.vaporize_rate)
            + melt_dmg * self.melt_rate
            + vaporize_dmg * self.vaporize_rate;

        avg_dmg
    }
}
