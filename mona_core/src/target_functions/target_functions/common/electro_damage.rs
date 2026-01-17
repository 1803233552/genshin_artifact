use crate::artifacts::{Artifact, ArtifactSetName};
use crate::artifacts::effect_config::ArtifactEffectConfig;
use crate::attribute::{SimpleAttributeGraph2, AttributeCommon, Attribute, AttributeName};
use crate::character::Character;
use crate::character::character_common_data::CharacterCommonData;
use crate::common::{Element, SkillType, StatName};
use crate::common::i18n::locale;
use crate::common::item_config_type::{ItemConfig, ItemConfigType};
use crate::damage::{SimpleDamageBuilder, damage_builder::DamageBuilder};
use crate::enemies::Enemy;
use crate::target_functions::target_function::TargetFunctionMetaTrait;
use crate::target_functions::target_function_meta::{TargetFunctionFor, TargetFunctionMeta, TargetFunctionMetaImage};
use crate::target_functions::{TargetFunction, TargetFunctionConfig, TargetFunctionName};
use crate::target_functions::target_function_opt_config::TargetFunctionOptConfig;
use crate::team::TeamQuantization;
use crate::weapon::Weapon;
use crate::weapon::weapon_common_data::WeaponCommonData;

pub struct ElectroDamageTargetFunction {
    pub t: usize,
    pub skill: usize,
    pub method: usize,
}

impl TargetFunctionMetaTrait for ElectroDamageTargetFunction {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: TargetFunctionMeta = TargetFunctionMeta {
        name: TargetFunctionName::ElectroDamage,
        name_locale: crate::common::i18n::locale!(
            zh_cn: "雷伤",
            en: "Electro DMG"
        ),
        description: crate::common::i18n::locale!(
            zh_cn: "雷元素伤害最大化 or 期望最大化",
            en: "Maximize Crit or Avg Electro Damage"
        ),
        tags: "输出",
        four: TargetFunctionFor::Common,
        image: TargetFunctionMetaImage::Custom("misc/thunder_slime")
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "t",
            title: locale!(
                zh_cn: "类型",
                en: "Type"
            ),
            config: ItemConfigType::Option {
                options: "期望,最大值",
                default: 0
            }
        },
        ItemConfig {
            name: "skill",
            title: locale!(
                zh_cn: "技能",
                en: "Skill"
            ),
            config: ItemConfigType::Option {
                options: "普通攻击,重击,下落攻击,元素战技,元素爆发",
                default: 0
            }
        },
        ItemConfig {
            name: "method",
            title: locale!(
                zh_cn: "基础属性",
                en: "Base Attribute"
            ),
            config: ItemConfigType::Option {
                options: "攻击力,防御力,生命值",
                default: 0
            }
        }
    ]);

    fn create(_character: &CharacterCommonData, _weapon: &WeaponCommonData, config: &TargetFunctionConfig) -> Box<dyn TargetFunction> {
        let (t, skill, method) = match *config {
            TargetFunctionConfig::ElectroDamage { t, skill, method } => (t, skill, method),
            _ => (0, 0, 0)
        };

        Box::new(ElectroDamageTargetFunction {
            t,
            skill,
            method
        })
    }
}

impl TargetFunction for ElectroDamageTargetFunction {
    fn get_target_function_opt_config(&self) -> TargetFunctionOptConfig {
        // TargetFunctionOptConfig {
        //     atk_fixed: 0.1,
        //     atk_percentage: 1.0,
        //     hp_fixed: 0.0,
        //     hp_percentage: 0.0,
        //     def_fixed: 0.0,
        //     def_percentage: 0.0,
        //     recharge: 0.0,
        //     elemental_mastery: 0.0,
        //     critical: 1.0,
        //     critical_damage: 1.0,
        //     healing_bonus: 0.0,
        //     bonus_electro: 1.0,
        //     bonus_pyro: 0.0,
        //     bonus_hydro: 0.0,
        //     bonus_anemo: 0.0,
        //     bonus_cryo: 0.0,
        //     bonus_geo: 0.0,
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
        //         ArtifactSetName::Thundersoother,
        //         ArtifactSetName::ThunderingFury,
        //         ArtifactSetName::ShimenawasReminiscence,
        //         ArtifactSetName::GladiatorsFinale,
        //     ]),
        //     very_critical_set_names: None,
        //     normal_threshold: TargetFunctionOptConfig::DEFAULT_NORMAL_THRESHOLD,
        //     critical_threshold: TargetFunctionOptConfig::DEFAULT_CRITICAL_THRESHOLD,
        //     very_critical_threshold: TargetFunctionOptConfig::DEFAULT_VERY_CRITICAL_THRESHOLD
        // }
        unimplemented!()
    }

    fn get_default_artifact_config(&self, _team_config: &TeamQuantization) -> ArtifactEffectConfig {
        Default::default()
    }

    fn target(&self, attribute: &SimpleAttributeGraph2, _character: &Character<SimpleAttributeGraph2>, _weapon: &Weapon<SimpleAttributeGraph2>, _artifacts: &[&Artifact], enemy: &Enemy) -> f64 {
        let skill_type = match self.skill {
            0 => SkillType::NormalAttack,
            1 => SkillType::ChargedAttack,
            2 => SkillType::PlungingAttackInAction,
            3 => SkillType::ElementalSkill,
            4 => SkillType::ElementalBurst,
            _ => SkillType::NormalAttack
        };

        let builder = match self.method {
            0 => SimpleDamageBuilder::new(3.0, 0.0, 0.0), // ATK
            1 => SimpleDamageBuilder::new(0.0, 3.0, 0.0), // DEF
            2 => SimpleDamageBuilder::new(0.0, 0.0, 3.0), // HP
            _ => SimpleDamageBuilder::new(3.0, 0.0, 0.0),
        };

        let result = builder.damage(&attribute, &enemy, Element::Electro, skill_type, 90, None);

        if self.t == 0 {
            result.normal.expectation
        } else {
            result.normal.critical
        }
    }
}
