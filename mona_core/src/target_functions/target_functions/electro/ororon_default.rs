use crate::artifacts::Artifact;
use crate::artifacts::effect_config::ArtifactEffectConfig;
use crate::attribute::SimpleAttributeGraph2;
use crate::character::{Character, CharacterName};
use crate::character::character_common_data::CharacterCommonData;
use crate::character::characters::electro::ororon::Ororon;
use crate::character::prelude::CharacterTrait;
use crate::character::skill_config::CharacterSkillConfig;
use crate::common::StatName;
use crate::common::i18n::locale;
use crate::damage::{DamageContext, SimpleDamageBuilder};
use crate::enemies::Enemy;
use crate::target_functions::target_function::TargetFunctionMetaTrait;
use crate::target_functions::target_function_meta::{TargetFunctionFor, TargetFunctionMeta, TargetFunctionMetaImage};
use crate::target_functions::target_function_opt_config::TargetFunctionOptConfig;
use crate::target_functions::{TargetFunction, TargetFunctionConfig, TargetFunctionName};
use crate::team::TeamQuantization;
use crate::weapon::Weapon;
use crate::weapon::weapon_common_data::WeaponCommonData;

/// 欧洛伦默认目标函数
/// 最大化突破天赋「夜翳的通感」触发的「显象超感」伤害期望
/// 该技能使用 SkillType::NoneType，不吃普攻/重击/下落/战技/爆发任何技能类型增伤
/// 仅吃雷元素伤害加成和全局通用增伤
pub struct OroronDefaultTargetFunction;

impl TargetFunction for OroronDefaultTargetFunction {
    fn get_target_function_opt_config(&self) -> TargetFunctionOptConfig {
        TargetFunctionOptConfig {
            atk_fixed: 0.1,
            atk_percentage: 1.0,
            hp_fixed: 0.0,
            hp_percentage: 0.0,
            def_fixed: 0.0,
            def_percentage: 0.0,
            recharge: 0.0,
            elemental_mastery: 0.0,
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
            ],
            goblet_main_stats: vec![
                StatName::ElectroBonus,
                StatName::ATKPercentage,
            ],
            head_main_stats: vec![
                StatName::CriticalRate,
                StatName::CriticalDamage,
            ],
            set_names: None,
            very_critical_set_names: None,
            normal_threshold: TargetFunctionOptConfig::DEFAULT_NORMAL_THRESHOLD,
            critical_threshold: TargetFunctionOptConfig::DEFAULT_CRITICAL_THRESHOLD,
            very_critical_threshold: TargetFunctionOptConfig::DEFAULT_VERY_CRITICAL_THRESHOLD,
        }
    }

    fn get_default_artifact_config(&self, _team_config: &TeamQuantization) -> ArtifactEffectConfig {
        Default::default()
    }

    fn target(
        &self,
        attribute: &SimpleAttributeGraph2,
        character: &Character<SimpleAttributeGraph2>,
        _weapon: &Weapon<SimpleAttributeGraph2>,
        _artifacts: &[&Artifact],
        enemy: &Enemy,
    ) -> f64 {
        let context: DamageContext<'_, SimpleAttributeGraph2> = DamageContext {
            character_common_data: &character.common_data,
            attribute,
            enemy,
        };

        type S = <Ororon as CharacterTrait>::DamageEnumType;

        // 假设一命已激活且目标处于夜暝效果（产生最具参考价值的最大化场景）
        let c1_nightming = character.common_data.constellation >= 1;
        let config = CharacterSkillConfig::Ororon { c1_nightming };

        let dmg = Ororon::damage::<SimpleDamageBuilder>(&context, S::Passive1, &config, None);

        dmg.normal.expectation
    }
}

impl TargetFunctionMetaTrait for OroronDefaultTargetFunction {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: TargetFunctionMeta = TargetFunctionMeta {
        name: TargetFunctionName::OroronDefault,
        name_locale: locale!(
            zh_cn: "欧洛伦-显象超感",
            en: "Ororon-Spiritvessel Manifestation"
        ),
        description: locale!(
            zh_cn: "最大化突破天赋「夜翳的通感」「显象超感」伤害期望",
            en: "Maximize Spiritvessel Manifestation Expected Damage"
        ),
        tags: "输出",
        four: TargetFunctionFor::SomeWho(CharacterName::Ororon),
        image: TargetFunctionMetaImage::Avatar,
    };

    fn create(
        _character: &CharacterCommonData,
        _weapon: &WeaponCommonData,
        _config: &TargetFunctionConfig,
    ) -> Box<dyn TargetFunction> {
        Box::new(OroronDefaultTargetFunction)
    }
}
