use crate::artifacts::Artifact;
use crate::artifacts::effect_config::{ArtifactEffectConfig, ArtifactEffectConfigBuilder};
use crate::attribute::SimpleAttributeGraph2;
use crate::character::{Character, CharacterName};
use crate::character::character_common_data::CharacterCommonData;
use crate::character::characters::Arlecchino;
use crate::character::prelude::CharacterTrait;
use crate::character::skill_config::CharacterSkillConfig;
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

pub struct ArlecchinoDefaultTargetFunction {
    pub vaporize_rate: f64,
    pub melt_rate: f64,
}

impl ArlecchinoDefaultTargetFunction {
    pub fn new(config: &TargetFunctionConfig) -> ArlecchinoDefaultTargetFunction {
        let (vaporize_rate, melt_rate) = match *config {
            TargetFunctionConfig::ArlecchinoDefault { vaporize_rate, melt_rate } => (vaporize_rate, melt_rate),
            _ => (0.0, 0.0),
        };
        ArlecchinoDefaultTargetFunction { vaporize_rate, melt_rate }
    }
}

impl TargetFunction for ArlecchinoDefaultTargetFunction {
    fn get_target_function_opt_config(&self) -> TargetFunctionOptConfig {
        unimplemented!()
    }

    fn get_default_artifact_config(&self, _team_config: &TeamQuantization) -> ArtifactEffectConfig {
        ArtifactEffectConfigBuilder::new()
            .fragment_of_harmonic_whimsy(3.0)
            .build()
    }

    fn target(&self, attribute: &SimpleAttributeGraph2, character: &Character<SimpleAttributeGraph2>, _weapon: &Weapon<SimpleAttributeGraph2>, _artifacts: &[&Artifact], enemy: &Enemy) -> f64 {
        let context: DamageContext<'_, SimpleAttributeGraph2> = DamageContext {
            character_common_data: &character.common_data,
            attribute,
            enemy
        };

        type S = <Arlecchino as CharacterTrait>::DamageEnumType;
        let skill_config = CharacterSkillConfig::Arlecchino { bond_of_life: 0.65 };
        let damage = Arlecchino::damage::<SimpleDamageBuilder>(&context, S::Normal1, &skill_config, None);
        let normal_dmg = damage.normal.expectation;

        // fast-path：无反应权重时直接返回直伤
        let v = self.vaporize_rate;
        let m = self.melt_rate;
        if v == 0.0 && m == 0.0 {
            return normal_dmg;
        }

        // 反应不存在时退化为 normal_dmg（修复原 .unwrap_or(0.0) 会低估分数的 bug）
        let vaporize_dmg = damage.vaporize.map(|x| x.expectation).unwrap_or(normal_dmg);
        let melt_dmg = damage.melt.map(|x| x.expectation).unwrap_or(normal_dmg);
        let normal_rate = 0.0_f64.max(1.0 - v - m);

        normal_rate * normal_dmg + v * vaporize_dmg + m * melt_dmg
    }
}

impl TargetFunctionMetaTrait for ArlecchinoDefaultTargetFunction {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: TargetFunctionMeta = TargetFunctionMeta {
        name: TargetFunctionName::ArlecchinoDefault,
        name_locale: locale!(
            zh_cn: "阿蕾奇诺-「孤暝厄月」",
            en: "Arlecchino-「Dire Balemoon」"
        ),
        description: locale!(
            zh_cn: "最大化红死之宴平A:生命之契百分比0.65,一段伤害",
            en: "Maximize normal attack with 'Masque of the Red Death' damage"
        ),
        tags: "",
        four: TargetFunctionFor::SomeWho(CharacterName::Arlecchino),
        image: TargetFunctionMetaImage::Avatar,
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "vaporize_rate",
            title: locale!(
                zh_cn: "蒸发占比",
                en: "Vaporize Ratio",
            ),
            config: ItemConfigType::Float { min: 0.0, max: 1.0, default: 0.0 },
        },
        ItemConfig {
            name: "melt_rate",
            title: locale!(
                zh_cn: "融化占比",
                en: "Melt Ratio",
            ),
            config: ItemConfigType::Float { min: 0.0, max: 1.0, default: 0.0 },
        },
    ]);

    fn create(_character: &CharacterCommonData, _weapon: &WeaponCommonData, config: &TargetFunctionConfig) -> Box<dyn TargetFunction> {
        Box::new(ArlecchinoDefaultTargetFunction::new(config))
    }
}
