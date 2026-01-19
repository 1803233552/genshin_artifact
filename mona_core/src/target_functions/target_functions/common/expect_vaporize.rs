use crate::artifacts::{Artifact, ArtifactSetName};
use crate::artifacts::effect_config::ArtifactEffectConfig;
use crate::attribute::{Attribute, SimpleAttributeGraph2, AttributeCommon, AttributeName};
use crate::character::Character;
use crate::character::character_common_data::CharacterCommonData;
use crate::common::{Element, SkillType, StatName};
use crate::common::i18n::locale;
use crate::common::item_config_type::{ItemConfig, ItemConfigType};
use crate::damage::damage_builder::DamageBuilder;
use crate::damage::SimpleDamageBuilder;
use crate::enemies::Enemy;
use crate::target_functions::target_function::TargetFunctionMetaTrait;
use crate::target_functions::target_function_meta::{TargetFunctionFor, TargetFunctionMeta, TargetFunctionMetaImage};
use crate::target_functions::{TargetFunction, TargetFunctionConfig, TargetFunctionName};
use crate::target_functions::target_function_opt_config::TargetFunctionOptConfig;
use crate::team::TeamQuantization;
use crate::weapon::Weapon;
use crate::weapon::weapon_common_data::WeaponCommonData;

pub struct ExpectVaporizeTargetFunction {
    pub t: usize,
    pub skill: usize,
    pub method: usize,
}

impl TargetFunctionMetaTrait for ExpectVaporizeTargetFunction {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: TargetFunctionMeta = TargetFunctionMeta {
        name: TargetFunctionName::ExpectVaporize,
        name_locale: crate::common::i18n::locale!(
            zh_cn: "期望蒸发伤害",
            en: "Expect Vaporize DMG"
        ),
        description: crate::common::i18n::locale!(
            zh_cn: "使得蒸发反应的期望伤害最高。<br><b>注意：</b>仅考虑最简单的情况，特殊机制不考虑（例如某些技能的属性转化等）",
            en: "Maximize vaporize DMG<br><b>Attention:</b>This function only calculates the simplest case, some attribute conversions are not considered, you may not use this unless you know what you're doing"
        ),
        tags: "输出",
        four: TargetFunctionFor::Common,
        image: TargetFunctionMetaImage::Custom("misc/sword")
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "t",
            title: locale!(
                zh_cn: "触发元素",
                en: "Trigger Element",
            ),
            config: ItemConfigType::Option {
                options: "火,水",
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
            TargetFunctionConfig::ExpectVaporize { t, skill, method } => (t, skill, method),
            _ => (0, 0, 0)
        };

        Box::new(ExpectVaporizeTargetFunction {
            t,
            skill,
            method
        })
    }
}

impl TargetFunction for ExpectVaporizeTargetFunction {
    fn get_target_function_opt_config(&self) -> TargetFunctionOptConfig {
        unimplemented!()
    }

    fn get_default_artifact_config(&self, _team_config: &TeamQuantization) -> ArtifactEffectConfig {
        Default::default()
    }

    fn target(&self, attribute: &SimpleAttributeGraph2, _character: &Character<SimpleAttributeGraph2>, _weapon: &Weapon<SimpleAttributeGraph2>, _artifacts: &[&Artifact], enemy: &Enemy) -> f64 {
        let element = if self.t == 0 {
            Element::Pyro
        } else {
            Element::Hydro
        };

        let skill_type = match self.skill {
            0 => SkillType::NormalAttack,
            1 => SkillType::ChargedAttack,
            2 => SkillType::PlungingAttackInAction,
            3 => SkillType::ElementalSkill,
            4 => SkillType::ElementalBurst,
            _ => SkillType::NormalAttack
        };

        let builder = match self.method {
            0 => SimpleDamageBuilder::new(3.0, 0.0, 0.0),
            1 => SimpleDamageBuilder::new(0.0, 3.0, 0.0),
            2 => SimpleDamageBuilder::new(0.0, 0.0, 3.0),
            _ => SimpleDamageBuilder::new(3.0, 0.0, 0.0),
        };
        let result = builder.damage(&attribute, &enemy, element, skill_type, 90, None);

        result.vaporize.unwrap().expectation
    }
}
