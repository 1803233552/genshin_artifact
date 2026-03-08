use crate::attribute::{Attribute, AttributeName, AttributeCommon};
use crate::character::CharacterName;
use crate::common::item_config_type::{ItemConfig, ItemConfigType};
use crate::common::StatName;
use crate::target_functions::target_function_meta::{TargetFunctionFor, TargetFunctionMeta, TargetFunctionMetaImage};
use crate::target_functions::target_function_opt_config::TargetFunctionOptConfig;
use crate::target_functions::{TargetFunction, TargetFunctionConfig, TargetFunctionName};
use crate::target_functions::target_function::TargetFunctionMetaTrait;
use crate::team::TeamQuantization;
use crate::common::i18n::{locale, I18nLocale};
use crate::character::traits::CharacterTrait;
use crate::damage::{DamageContext, SimpleDamageBuilder};
use crate::character::Character;
use crate::weapon::Weapon;
use crate::artifacts::Artifact;
use crate::enemies::Enemy;
use crate::character::characters::geo::zibai::Zibai;
use crate::character::skill_config::CharacterSkillConfig;
use crate::artifacts::effect_config::{ArtifactEffectConfig, ArtifactEffectConfigBuilder};

pub struct ZibaiDefaultTargetFunction;

impl TargetFunctionMetaTrait for ZibaiDefaultTargetFunction {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: TargetFunctionMeta = TargetFunctionMeta {
        name: TargetFunctionName::ZibaiDefault,
        name_locale: locale!(
            zh_cn: "兹白-肃清之时",
            en: "Zibai-Time of Purging"
        ),
        description: locale!(
            zh_cn: "兹白默认目标函数，月转时隙一到四段伤害+月转时隙第四段额外伤害+灵驹飞踏第一段伤害+灵驹飞踏第二段伤害",
            en: "Zibai default target function, maximizes Moon Crystallize and skill DMG"
        ),
        tags: "输出",
        four: TargetFunctionFor::SomeWho(CharacterName::Zibai),
        image: TargetFunctionMetaImage::Avatar,
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = None;

    fn create(_character: &crate::character::character_common_data::CharacterCommonData, _weapon: &crate::weapon::weapon_common_data::WeaponCommonData, _config: &TargetFunctionConfig) -> Box<dyn TargetFunction> {
        Box::new(ZibaiDefaultTargetFunction)
    }
}

impl TargetFunction for ZibaiDefaultTargetFunction {
    fn get_target_function_opt_config(&self) -> TargetFunctionOptConfig {
        TargetFunctionOptConfig {
            atk_fixed: 0.0,
            atk_percentage: 0.0,
            hp_fixed: 0.0,
            hp_percentage: 0.0,
            def_fixed: 0.0,
            def_percentage: 1.0,
            recharge: 0.0,
            elemental_mastery: 0.5,
            critical: 1.0,
            critical_damage: 1.0,
            healing_bonus: 0.0,
            bonus_electro: 0.0,
            bonus_pyro: 0.0,
            bonus_hydro: 0.0,
            bonus_anemo: 0.0,
            bonus_cryo: 0.0,
            bonus_geo: 1.0,
            bonus_dendro: 0.0,
            bonus_physical: 0.0,
            sand_main_stats: vec![StatName::DEFPercentage, StatName::ElementalMastery],
            goblet_main_stats: vec![StatName::GeoBonus, StatName::DEFPercentage],
            head_main_stats: vec![StatName::CriticalRate, StatName::CriticalDamage, StatName::DEFPercentage],
            set_names: None,
            very_critical_set_names: None,
            normal_threshold: TargetFunctionOptConfig::DEFAULT_NORMAL_THRESHOLD,
            critical_threshold: TargetFunctionOptConfig::DEFAULT_CRITICAL_THRESHOLD,
            very_critical_threshold: TargetFunctionOptConfig::DEFAULT_VERY_CRITICAL_THRESHOLD,
        }
    }

    fn get_default_artifact_config(&self, _team_config: &TeamQuantization) -> ArtifactEffectConfig {
        ArtifactEffectConfigBuilder::new()
            .realm_mirror_night(2, 1)
            .build()
    }

    fn target(&self, attribute: &crate::attribute::SimpleAttributeGraph2, character: &Character<crate::attribute::SimpleAttributeGraph2>, _weapon: &Weapon<crate::attribute::SimpleAttributeGraph2>, _artifacts: &[&Artifact], enemy: &Enemy) -> f64 {
        let context: DamageContext<'_, crate::attribute::SimpleAttributeGraph2> = DamageContext {
            attribute,
            character_common_data: &character.common_data,
            enemy,
        };

        let config = CharacterSkillConfig::Zibai { c1_rate: 0.0 };

        use crate::character::characters::geo::zibai::ZibaiDamageEnum;
        let d1 = Zibai::damage::<SimpleDamageBuilder>(&context, ZibaiDamageEnum::IntervalNormal1, &config, None);
        let d2 = Zibai::damage::<SimpleDamageBuilder>(&context, ZibaiDamageEnum::IntervalNormal2, &config, None);
        let d3 = Zibai::damage::<SimpleDamageBuilder>(&context, ZibaiDamageEnum::IntervalNormal3, &config, None);
        let d4 = Zibai::damage::<SimpleDamageBuilder>(&context, ZibaiDamageEnum::IntervalNormal4, &config, None);
        let d5 = Zibai::damage::<SimpleDamageBuilder>(&context, ZibaiDamageEnum::IntervalExtra, &config, None);
        let e1 = Zibai::damage::<SimpleDamageBuilder>(&context, ZibaiDamageEnum::Kick1, &config, None);
        let e2 = Zibai::damage::<SimpleDamageBuilder>(&context, ZibaiDamageEnum::Kick2, &config, None);

        d1.normal.expectation + d2.normal.expectation + d3.normal.expectation * 2.0 + d4.normal.expectation
            + d5.direct_mooncrystallize.as_ref().map(|x| x.expectation).unwrap_or(0.0)
            + e1.normal.expectation
            + e2.direct_mooncrystallize.as_ref().map(|x| x.expectation).unwrap_or(0.0)
    }
}
