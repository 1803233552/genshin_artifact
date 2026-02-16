use crate::artifacts::{Artifact, ArtifactSetName};
use crate::artifacts::effect_config::{ArtifactEffectConfig, ArtifactEffectConfigBuilder};
use crate::attribute::{SimpleAttributeGraph2};
use crate::character::{Character, CharacterName};
use crate::character::character_common_data::CharacterCommonData;
use crate::character::characters::Chasca;
use crate::character::skill_config::CharacterSkillConfig;
use crate::character::traits::CharacterTrait;
use crate::common::{StatName};
use crate::common::i18n::locale;
use crate::common::item_config_type::{ItemConfig, ItemConfigType};
use crate::damage::{DamageContext, SimpleDamageBuilder};
use crate::enemies::Enemy;
use crate::target_functions::target_function::TargetFunctionMetaTrait;
use crate::target_functions::target_function_meta::{TargetFunctionFor, TargetFunctionMeta, TargetFunctionMetaImage};
use crate::target_functions::target_function_opt_config::TargetFunctionOptConfig;
use crate::target_functions::{TargetFunction, TargetFunctionConfig, TargetFunctionName};
use crate::team::TeamQuantization;
use crate::weapon::Weapon;
use crate::weapon::weapon_common_data::WeaponCommonData;

pub struct ChascaReactionTargetFunction {
    pub pyro_vaporize_rate: f64,
    pub pyro_melt_rate: f64,
    pub hydro_vaporize_rate: f64,
    pub cryo_melt_rate: f64,
    pub electro_overload_rate: f64,
    pub shadowhunt_shell_count: f64,
}

impl ChascaReactionTargetFunction {
    pub fn new(config: &TargetFunctionConfig) -> ChascaReactionTargetFunction {
        match *config {
            TargetFunctionConfig::ChascaReaction { 
                pyro_vaporize_rate, 
                pyro_melt_rate, 
                hydro_vaporize_rate, 
                cryo_melt_rate, 
                electro_overload_rate, 
                shadowhunt_shell_count 
            } => ChascaReactionTargetFunction {
                pyro_vaporize_rate,
                pyro_melt_rate,
                hydro_vaporize_rate,
                cryo_melt_rate,
                electro_overload_rate,
                shadowhunt_shell_count,
            },
            _ => ChascaReactionTargetFunction {
                pyro_vaporize_rate: 0.0,
                pyro_melt_rate: 0.0,
                hydro_vaporize_rate: 0.0,
                cryo_melt_rate: 0.0,
                electro_overload_rate: 0.0,
                shadowhunt_shell_count: 0.0,
            }
        }
    }
}

impl TargetFunctionMetaTrait for ChascaReactionTargetFunction {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: TargetFunctionMeta = TargetFunctionMeta {
        name: TargetFunctionName::ChascaReaction,
        name_locale: locale!(
            zh_cn: "恰斯卡-绒翎焕光",
            en: "Chasca-Reaction Output"
        ),
        description: locale!(
            zh_cn: "计算恰斯卡一轮完整攻击的期望伤害总和。总伤害 = 追影弹(风) * 数量 + 扩散 * 数量 * 0.5 + 转化弹加权期望(火/水/冰/雷各1颗)。具体比例：火弹(常规/蒸发/融化)、水弹(常规/蒸发)、冰弹(常规/融化)、雷弹(常规+超载次数)。",
            en: "Calculates the total expected damage of Chasca's full attack cycle. Total = Shadowhunt (Anemo) * count + Swirl * count * 0.5 + weighted expectation of one shell of each element (Pyro/Hydro/Cryo/Electro). Ratios apply to: Pyro (Normal/Vap/Melt), Hydro (Normal/Vap), Cryo (Normal/Melt), Electro (Normal + Overload count)."
        ),
        tags: "输出",
        four: TargetFunctionFor::SomeWho(CharacterName::Chasca),
        image: TargetFunctionMetaImage::Avatar,
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "pyro_vaporize_rate",
            title: locale!(
                zh_cn: "火弹-蒸发占比",
                en: "Pyro Shell - Vaporize Ratio",
            ),
            config: ItemConfigType::Float { min: 0.0, max: 1.0, default: 0.4 }
        },
        ItemConfig {
            name: "pyro_melt_rate",
            title: locale!(
                zh_cn: "火弹-融化占比",
                en: "Pyro Shell - Melt Ratio",
            ),
            config: ItemConfigType::Float { min: 0.0, max: 1.0, default: 0.4 }
        },
        ItemConfig {
            name: "hydro_vaporize_rate",
            title: locale!(
                zh_cn: "水弹-蒸发占比",
                en: "Hydro Shell - Vaporize Ratio",
            ),
            config: ItemConfigType::Float { min: 0.0, max: 1.0, default: 0.5 }
        },
        ItemConfig {
            name: "cryo_melt_rate",
            title: locale!(
                zh_cn: "冰弹-融化占比",
                en: "Cryo Shell - Melt Ratio",
            ),
            config: ItemConfigType::Float { min: 0.0, max: 1.0, default: 0.5 }
        },
        ItemConfig {
            name: "electro_overload_rate",
            title: locale!(
                zh_cn: "雷弹-超载次数",
                en: "Electro Shell - Overload Count",
            ),
            config: ItemConfigType::Float { min: 0.0, max: 2.0, default: 0.5 }
        },
        ItemConfig {
            name: "shadowhunt_shell_count",
            title: locale!(
                zh_cn: "追影弹数量",
                en: "Shadowhunt Shell Count",
            ),
            config: ItemConfigType::Float { min: 0.0, max: 6.0, default: 2.0 }
        }
    ]);

    fn create(_character: &CharacterCommonData, _weapon: &WeaponCommonData, config: &TargetFunctionConfig) -> Box<dyn TargetFunction> {
        Box::new(ChascaReactionTargetFunction::new(config))
    }
}

impl TargetFunction for ChascaReactionTargetFunction {
    fn get_target_function_opt_config(&self) -> TargetFunctionOptConfig {
        unimplemented!()
    }

    fn get_default_artifact_config(&self, _team_config: &TeamQuantization) -> ArtifactEffectConfig {
        ArtifactEffectConfigBuilder::new()
            .obsidian_codex(1.0, 1.0)
            .build()
    }

    fn target(&self, attribute: &SimpleAttributeGraph2, character: &Character<SimpleAttributeGraph2>, _weapon: &Weapon<SimpleAttributeGraph2>, _artifacts: &[&Artifact], enemy: &Enemy) -> f64 {
        let context: DamageContext<'_, SimpleAttributeGraph2> = DamageContext {
            character_common_data: &character.common_data,
            attribute, enemy
        };

        type S = <Chasca as CharacterTrait>::DamageEnumType;
        let skill_config = CharacterSkillConfig::Chasca { element_count: 0, c6_rate: 0.0 };

        let dmg_e3 = Chasca::damage::<SimpleDamageBuilder>(&context, S::E3, &skill_config, None);
        let dmg_e4_pyro = Chasca::damage::<SimpleDamageBuilder>(&context, S::E4Pyro, &skill_config, None);
        let dmg_e4_hydro = Chasca::damage::<SimpleDamageBuilder>(&context, S::E4Hydro, &skill_config, None);
        let dmg_e4_cryo = Chasca::damage::<SimpleDamageBuilder>(&context, S::E4Cryo, &skill_config, None);
        let dmg_e4_electro = Chasca::damage::<SimpleDamageBuilder>(&context, S::E4Electro, &skill_config, None);

        let transformative = context.transformative();
        
        let mut total_dmg = dmg_e3.normal.expectation * self.shadowhunt_shell_count;
        // Swirl (approximate, assume 0.5 swirls per anemo shell)
        total_dmg += transformative.swirl_pyro * self.shadowhunt_shell_count * 0.5;

        // Pyro shell
        {
            let normal_rate = (1.0 - self.pyro_vaporize_rate - self.pyro_melt_rate).max(0.0);
            total_dmg += dmg_e4_pyro.normal.expectation * normal_rate;
            total_dmg += dmg_e4_pyro.vaporize.map(|x| x.expectation).unwrap_or(0.0) * self.pyro_vaporize_rate;
            total_dmg += dmg_e4_pyro.melt.map(|x| x.expectation).unwrap_or(0.0) * self.pyro_melt_rate;
        }

        // Hydro shell
        {
            let normal_rate = (1.0 - self.hydro_vaporize_rate).max(0.0);
            total_dmg += dmg_e4_hydro.normal.expectation * normal_rate;
            total_dmg += dmg_e4_hydro.vaporize.map(|x| x.expectation).unwrap_or(0.0) * self.hydro_vaporize_rate;
        }

        // Cryo shell
        {
            let normal_rate = (1.0 - self.cryo_melt_rate).max(0.0);
            total_dmg += dmg_e4_cryo.normal.expectation * normal_rate;
            total_dmg += dmg_e4_cryo.melt.map(|x| x.expectation).unwrap_or(0.0) * self.cryo_melt_rate;
        }

        // Electro shell
        {
            total_dmg += dmg_e4_electro.normal.expectation;
            total_dmg += transformative.overload * self.electro_overload_rate;
        }

        total_dmg
    }
}
