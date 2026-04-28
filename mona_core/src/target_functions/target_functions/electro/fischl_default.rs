use crate::artifacts::{Artifact, ArtifactSetName};
use crate::artifacts::effect_config::{ArtifactEffectConfig, ArtifactEffectConfigBuilder};
use crate::attribute::SimpleAttributeGraph2;
use crate::character::{Character, CharacterName};
use crate::character::character_common_data::CharacterCommonData;
use crate::character::characters::Fischl;
use crate::character::skill_config::CharacterSkillConfig;
use crate::character::traits::CharacterTrait;
use crate::common::i18n::locale;
use crate::common::item_config_type::{ItemConfig, ItemConfigType};
use crate::common::StatName;
use crate::damage::{DamageContext, SimpleDamageBuilder};
use crate::enemies::Enemy;
use crate::target_functions::target_function_meta::{TargetFunctionFor, TargetFunctionMeta, TargetFunctionMetaImage};
use crate::target_functions::target_function_opt_config::TargetFunctionOptConfig;
use crate::target_functions::{TargetFunction, TargetFunctionConfig, TargetFunctionName};
use crate::target_functions::target_function::TargetFunctionMetaTrait;
use crate::team::TeamQuantization;
use crate::weapon::Weapon;
use crate::weapon::weapon_common_data::WeaponCommonData;

pub struct FischlDefaultTargetFunction {
    pub aggravate_rate: f64,
    pub hyperbloom_rate: f64,
}

impl TargetFunctionMetaTrait for FischlDefaultTargetFunction {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: TargetFunctionMeta = TargetFunctionMeta {
        name: TargetFunctionName::FischlDefault,
        name_locale: crate::common::i18n::locale!(
            zh_cn: "菲谢尔-断罪皇女！！",
            en: "Fischl-Prinzessin der Verurteilung"
        ),
        description: crate::common::i18n::locale!(
            zh_cn: "普通元素输出菲谢尔；可配置超激化与超绽放比例（0~1 表示每次 E 触发反应的概率）",
            en: "Elemental DPS Fischl with configurable Aggravate / Hyperbloom ratios (0-1 = trigger probability per E hit)"
        ),
        tags: "输出",
        four: TargetFunctionFor::SomeWho(CharacterName::Fischl),
        image: TargetFunctionMetaImage::Avatar
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "aggravate_rate",
            title: locale!(
                zh_cn: "超激化比例",
                en: "Aggravate Ratio",
            ),
            config: ItemConfigType::Float { min: 0.0, max: 1.0, default: 1.0 }
        },
        ItemConfig {
            name: "hyperbloom_rate",
            title: locale!(
                zh_cn: "超绽放比例",
                en: "Hyperbloom Ratio",
            ),
            // 每次 E 伴随一次超绽放的概率（0~1）
            config: ItemConfigType::Float { min: 0.0, max: 1.0, default: 0.0 }
        }
    ]);

    fn create(_character: &CharacterCommonData, _weapon: &WeaponCommonData, config: &TargetFunctionConfig) -> Box<dyn TargetFunction> {
        let (aggravate_rate, hyperbloom_rate) = match *config {
            TargetFunctionConfig::FischlDefault { aggravate_rate, hyperbloom_rate } => (aggravate_rate, hyperbloom_rate),
            _ => (1.0, 0.0),
        };
        Box::new(FischlDefaultTargetFunction {
            aggravate_rate: aggravate_rate.clamp(0.0, 1.0),
            hyperbloom_rate: hyperbloom_rate.clamp(0.0, 1.0),
        })
    }
}

impl TargetFunction for FischlDefaultTargetFunction {
    fn get_target_function_opt_config(&self) -> TargetFunctionOptConfig {
        // TargetFunctionOptConfig {
        //     atk_fixed: 0.1,
        //     atk_percentage: 1.0,
        //     hp_fixed: 0.0,
        //     hp_percentage: 0.0,
        //     def_fixed: 0.0,
        //     def_percentage: 0.0,
        //     recharge: 0.2,
        //     elemental_mastery: 0.3,
        //     critical: 1.0,
        //     critical_damage: 1.0,
        //     healing_bonus: 0.0,
        //     bonus_electro: 0.0,
        //     bonus_pyro: 0.0,
        //     bonus_hydro: 0.0,
        //     bonus_anemo: 0.0,
        //     bonus_cryo: 0.0,
        //     bonus_geo: 2.0,
        //     bonus_dendro: 0.0,
        //     bonus_physical: 0.0,
        //     sand_main_stats: vec![
        //         StatName::ATKPercentage,
        //     ],
        //     goblet_main_stats: vec![
        //         StatName::ElectroBonus,
        //         StatName::ATKPercentage,
        //     ],
        //     head_main_stats: vec![
        //         StatName::CriticalRate,
        //         StatName::CriticalDamage,
        //         StatName::ATKPercentage,
        //     ],
        //     set_names: Some(vec![
        //         ArtifactSetName::ThunderingFury,
        //         ArtifactSetName::WanderersTroupe,
        //         ArtifactSetName::GladiatorsFinale,
        //         ArtifactSetName::ShimenawasReminiscence,
        //     ]),
        //     very_critical_set_names: None,
        //     normal_threshold: TargetFunctionOptConfig::DEFAULT_NORMAL_THRESHOLD,
        //     critical_threshold: TargetFunctionOptConfig::DEFAULT_CRITICAL_THRESHOLD,
        //     very_critical_threshold: TargetFunctionOptConfig::DEFAULT_VERY_CRITICAL_THRESHOLD
        // }
        unimplemented!()
    }

    fn get_default_artifact_config(&self, _team_config: &TeamQuantization) -> ArtifactEffectConfig {
        ArtifactEffectConfigBuilder::new()
            .a_day_carved_from_rising_winds(1.0, true)
            .golden_troupe(1.0)
            .build()
    }

    fn target(&self, attribute: &SimpleAttributeGraph2, character: &Character<SimpleAttributeGraph2>, _weapon: &Weapon<SimpleAttributeGraph2>, _artifacts: &[&Artifact], enemy: &Enemy) -> f64 {
        let context: DamageContext<'_, SimpleAttributeGraph2> = DamageContext {
            character_common_data: &character.common_data,
            attribute, enemy
        };

        type S = <Fischl as CharacterTrait>::DamageEnumType;
        let damage = Fischl::damage::<SimpleDamageBuilder>(
            &context, S::E1, &CharacterSkillConfig::NoConfig, None
        );

        let normal = damage.normal.expectation;
        let r = self.aggravate_rate;
        // 奥兹啾击主伤：fast-path 跳过反应字段取值与权重计算
        let direct = if r == 0.0 {
            normal
        } else {
            let aggravate = damage.aggravate.map(|x| x.expectation).unwrap_or(normal);
            if r == 1.0 { aggravate } else { normal * (1.0 - r) + aggravate * r }
        };

        // 超绽放部分：每次 E 伴随 hyperbloom_rate 概率触发一次超绽放
        let hr = self.hyperbloom_rate;
        if hr == 0.0 {
            return direct;
        }
        let transformative = context.transformative();
        direct + transformative.hyperbloom * hr
    }
}
