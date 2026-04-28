use crate::artifacts::{Artifact, ArtifactSetName};
use crate::artifacts::effect_config::{ArtifactEffectConfig, ArtifactEffectConfigBuilder, ConfigArchaicPetra, ConfigLevel, ConfigRate};
use crate::attribute::{SimpleAttributeGraph2};
use crate::character::{Character, CharacterName, CharacterConfig};
use crate::character::character_common_data::CharacterCommonData;
use crate::character::characters::pyro::durin::{Durin, DurinDamageEnum};
use crate::character::skill_config::CharacterSkillConfig;
use crate::character::traits::CharacterTrait;
use crate::common::i18n::locale;
use crate::common::{Element, StatName};
use crate::common::item_config_type::{ItemConfig, ItemConfigType};
use crate::damage::{DamageContext, SimpleDamageBuilder};
use crate::enemies::Enemy;
use crate::target_functions::target_function_opt_config::TargetFunctionOptConfig;
use crate::target_functions::{TargetFunction, TargetFunctionConfig, TargetFunctionName};
use crate::target_functions::target_function::TargetFunctionMetaTrait;
use crate::target_functions::target_function_meta::{TargetFunctionFor, TargetFunctionMeta, TargetFunctionMetaImage};
use crate::team::TeamQuantization;
use crate::weapon::Weapon;
use crate::weapon::weapon_common_data::WeaponCommonData;

pub struct DurinDefaultTargetFunction {
    pub vaporize_rate: f64,
    pub melt_rate: f64,
}

impl TargetFunctionMetaTrait for DurinDefaultTargetFunction {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: TargetFunctionMeta = TargetFunctionMeta {
        name: TargetFunctionName::DurinDefault,
        name_locale: locale!(
            zh_cn: "杜林-默认目标函数",
            en: "Durin-Default"
        ),
        description: locale!(
            zh_cn: "一轮伤害：转变·黑度之否伤害+黑度法·如星阴燃伤害+黑蚀之龙伤害x16；其中 e1/q1 与 8 次黑蚀之龙参与蒸发/融化加权",
            en: "Rotation DMG: Black Transmutation + Black Burst + Black Dragon DMG x16. e1/q1 and 8 of Black Dragon hits participate in Vaporize/Melt weighting"
        ),
        tags: "输出",
        four: TargetFunctionFor::SomeWho(CharacterName::Durin),
        image: TargetFunctionMetaImage::Avatar
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "vaporize_rate",
            title: locale!(zh_cn: "蒸发比例", en: "Vaporize Ratio"),
            config: ItemConfigType::Float { min: 0.0, max: 1.0, default: 0.0 },
        },
        ItemConfig {
            name: "melt_rate",
            title: locale!(zh_cn: "融化比例", en: "Melt Ratio"),
            config: ItemConfigType::Float { min: 0.0, max: 1.0, default: 0.0 },
        },
    ]);

    fn create(_character: &CharacterCommonData, _weapon: &WeaponCommonData, config: &TargetFunctionConfig) -> Box<dyn TargetFunction> {
        let (vaporize_rate, melt_rate) = match *config {
            TargetFunctionConfig::DurinDefault { vaporize_rate, melt_rate } => (vaporize_rate, melt_rate),
            _ => (0.0, 0.0),
        };
        Box::new(DurinDefaultTargetFunction {
            vaporize_rate: vaporize_rate.clamp(0.0, 1.0),
            melt_rate: melt_rate.clamp(0.0, 1.0),
        })
    }
}

impl TargetFunction for DurinDefaultTargetFunction {
    fn get_target_function_opt_config(&self) -> TargetFunctionOptConfig {
        unimplemented!()
    }

    fn get_default_artifact_config(&self, _team_config: &TeamQuantization) -> ArtifactEffectConfig {
        ArtifactEffectConfigBuilder::new()
            .a_day_carved_from_rising_winds(1.0, true)
            .build()
    }

    fn target(
        &self,
        attribute: &SimpleAttributeGraph2,
        character: &Character<SimpleAttributeGraph2>,
        _weapon: &Weapon<SimpleAttributeGraph2>,
        _artifacts: &[&Artifact],
        enemy: &Enemy
    ) -> f64 {
        let context: DamageContext<SimpleAttributeGraph2> = DamageContext {
            character_common_data: &character.common_data,
            attribute,
            enemy,
        };

        type D = SimpleDamageBuilder;

        let e1 = Durin::damage_internal::<D>(&context, DurinDamageEnum::EBlack1 as usize, &CharacterSkillConfig::NoConfig, None);
        let e2 = Durin::damage_internal::<D>(&context, DurinDamageEnum::EBlack2 as usize, &CharacterSkillConfig::NoConfig, None);
        let e3 = Durin::damage_internal::<D>(&context, DurinDamageEnum::EBlack3 as usize, &CharacterSkillConfig::NoConfig, None);

        let q1 = Durin::damage_internal::<D>(&context, DurinDamageEnum::QBlack1 as usize, &CharacterSkillConfig::NoConfig, None);
        let q2 = Durin::damage_internal::<D>(&context, DurinDamageEnum::QBlack2 as usize, &CharacterSkillConfig::NoConfig, None);
        let q3 = Durin::damage_internal::<D>(&context, DurinDamageEnum::QBlack3 as usize, &CharacterSkillConfig::NoConfig, None);

        let q_dragon = Durin::damage_internal::<D>(&context, DurinDamageEnum::QBlackDragon as usize, &CharacterSkillConfig::NoConfig, None);

        let v = self.vaporize_rate;
        let m = self.melt_rate;

        // 缓存复用，避免重复访问字段
        let e1_n = e1.normal.expectation;
        let e2_n = e2.normal.expectation;
        let e3_n = e3.normal.expectation;
        let q1_n = q1.normal.expectation;
        let q2_n = q2.normal.expectation;
        let q3_n = q3.normal.expectation;
        let q_dragon_n = q_dragon.normal.expectation;

        // fast-path：v=0 && m=0 时退化为原始直伤公式，跳过反应取值与权重计算
        if v == 0.0 && m == 0.0 {
            return e1_n + e2_n + e3_n + q1_n + q2_n + q3_n + q_dragon_n * 16.0;
        }

        // 与胡桃一致：normal 权重 = max(0, 1 - v - m)；v + m > 1 时 normal=0、vap+melt 权重之和 > 1（视为多场景叠加估计）
        let normal_w = 0.0_f64.max(1.0 - v - m);
        let mix = |normal: f64, vap: Option<f64>, melt: Option<f64>| -> f64 {
            let vap_val = vap.unwrap_or(normal);
            let melt_val = melt.unwrap_or(normal);
            normal * normal_w + vap_val * v + melt_val * m
        };

        let e1_hit = mix(e1_n, e1.vaporize.map(|x| x.expectation), e1.melt.map(|x| x.expectation));
        let q1_hit = mix(q1_n, q1.vaporize.map(|x| x.expectation), q1.melt.map(|x| x.expectation));
        let q_dragon_reactive = mix(
            q_dragon_n,
            q_dragon.vaporize.map(|x| x.expectation),
            q_dragon.melt.map(|x| x.expectation),
        );

        // 16 次黑蚀之龙：8 次参与反应加权 + 8 次纯直伤
        let q_dragon_total = q_dragon_reactive * 8.0 + q_dragon_n * 8.0;

        e1_hit + e2_n + e3_n + q1_hit + q2_n + q3_n + q_dragon_total
    }
}
