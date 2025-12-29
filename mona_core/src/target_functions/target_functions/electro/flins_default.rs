use crate::attribute::{Attribute, AttributeName, AttributeCommon, SimpleAttributeGraph2};
use crate::character::{CharacterName, CharacterStaticData, Character};
use crate::character::character_common_data::CharacterCommonData;
use crate::character::characters::Flins;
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

pub struct FlinsDefaultTargetFunction {
    pub full_moon: bool,
}

impl TargetFunctionMetaTrait for FlinsDefaultTargetFunction {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: TargetFunctionMeta = TargetFunctionMeta {
        name: TargetFunctionName::FlinsDefault,
        name_locale: locale!(
            zh_cn: "菲林斯-执灯人",
            en: "Flins-Lightkeeper"
        ),
        description: locale!(
            zh_cn: "一轮输出：北国枪阵+雷霆交响+幽焰显迹普攻(1-5段)",
            en: "One Round: Spearstorm + Symphony + Flame Normal Attacks (1-5)"
        ),
        tags: "输出",
        four: TargetFunctionFor::SomeWho(CharacterName::Flins),
        image: TargetFunctionMetaImage::Avatar
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "full_moon",
            title: locale!(
                zh_cn: "月兆·满辉",
                en: "Full Moon"
            ),
            config: ItemConfigType::Bool { default: true }
        }
    ]);

    fn create(character: &CharacterCommonData, weapon: &WeaponCommonData, config: &TargetFunctionConfig) -> Box<dyn TargetFunction> {
        let full_moon = match *config {
            TargetFunctionConfig::FlinsDefault { full_moon } => full_moon,
            _ => true
        };
        
        Box::new(FlinsDefaultTargetFunction {
            full_moon
        })
    }
}

impl TargetFunction for FlinsDefaultTargetFunction {
    fn get_target_function_opt_config(&self) -> TargetFunctionOptConfig {
        TargetFunctionOptConfig {
            atk_fixed: 0.0,
            atk_percentage: 1.0,
            hp_fixed: 0.0,
            hp_percentage: 0.0,
            def_fixed: 0.0,
            def_percentage: 0.0,
            recharge: 0.3,
            elemental_mastery: 1.0,
            critical: 1.0,
            critical_damage: 1.0,
            healing_bonus: 0.0,
            bonus_electro: 1.0,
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

        type S = <Flins as CharacterTrait>::DamageEnumType;
        let config = CharacterSkillConfig::Flins;

        // 北国枪阵伤害
        let dmg_spearstorm = Flins::damage_internal::<SimpleDamageBuilder>(&context, S::NorthlandSpearstorm as usize, &config, None);
        let spearstorm_damage = dmg_spearstorm.normal.expectation;

        // 幽焰显迹模式普通攻击伤害 (1-5段)
        let dmg_flame_normal1 = Flins::damage_internal::<SimpleDamageBuilder>(&context, S::FlameNormal1 as usize, &config, None);
        let dmg_flame_normal2 = Flins::damage_internal::<SimpleDamageBuilder>(&context, S::FlameNormal2 as usize, &config, None);
        let dmg_flame_normal3 = Flins::damage_internal::<SimpleDamageBuilder>(&context, S::FlameNormal3 as usize, &config, None);
        let dmg_flame_normal4 = Flins::damage_internal::<SimpleDamageBuilder>(&context, S::FlameNormal4 as usize, &config, None);
        let dmg_flame_normal5 = Flins::damage_internal::<SimpleDamageBuilder>(&context, S::FlameNormal5 as usize, &config, None);
        
        let flame_normal_total = dmg_flame_normal1.normal.expectation +
                                 dmg_flame_normal2.normal.expectation +
                                 dmg_flame_normal3.normal.expectation +
                                 dmg_flame_normal4.normal.expectation +
                                 dmg_flame_normal5.normal.expectation;

        // 雷霆交响月感电伤害 (基础伤害)
        let dmg_symphony = Flins::damage_internal::<SimpleDamageBuilder>(&context, S::SymphonyMoonelectro as usize, &config, None);
        let symphony_damage = dmg_symphony.direct_moonelectro.map(|d| d.expectation).unwrap_or(0.0);

        // 雷霆交响额外伤害 (月兆·满辉时额外2次中间段月感电)
        let symphony_extra_damage = if self.full_moon {
            let dmg_extra = Flins::damage_internal::<SimpleDamageBuilder>(&context, S::SymphonyExtraMoonelectro as usize, &config, None);
            dmg_extra.direct_moonelectro.map(|d| d.expectation).unwrap_or(0.0)
        } else {
            0.0
        };

        // 总伤害 = 北国枪阵 + 幽焰普攻(1-5段) + 雷霆交响 + 雷霆交响额外伤害(如果满辉)
        spearstorm_damage + flame_normal_total + symphony_damage + symphony_extra_damage
    }
}