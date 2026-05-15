use crate::artifacts::Artifact;
use crate::artifacts::effect_config::{ArtifactEffectConfig, ArtifactEffectConfigBuilder};
use crate::attribute::{Attribute, AttributeName, SimpleAttributeGraph2};
use crate::character::character_common_data::CharacterCommonData;
use crate::character::{Character, CharacterName};
use crate::character::characters::anemo::prune::{Prune, PruneDamageEnum};
use crate::character::skill_config::CharacterSkillConfig;
use crate::character::traits::CharacterTrait;
use crate::common::i18n::locale;
use crate::common::item_config_type::ItemConfig;
use crate::damage::{DamageContext, SimpleDamageBuilder};
use crate::enemies::Enemy;
use crate::target_functions::target_function::TargetFunctionMetaTrait;
use crate::target_functions::target_function_meta::{TargetFunctionFor, TargetFunctionMeta, TargetFunctionMetaImage};
use crate::target_functions::target_function_opt_config::TargetFunctionOptConfig;
use crate::target_functions::{TargetFunction, TargetFunctionConfig, TargetFunctionName};
use crate::team::TeamQuantization;
use crate::weapon::Weapon;
use crate::weapon::weapon_common_data::WeaponCommonData;

pub struct PruneDefaultTargetFunction;

impl TargetFunctionMetaTrait for PruneDefaultTargetFunction {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: TargetFunctionMeta = TargetFunctionMeta {
        name: TargetFunctionName::PruneDefault,
        name_locale: locale!(
            zh_cn: "布伦妮-默认",
            en: "Prune-Default"
        ),
        description: locale!(
            zh_cn: "优先堆满 4000 攻击力(拉满「振铃同心」加成)，然后最大化期望伤害: E1 + Q1 + Q2 + 四元素裁魔锤(火/水/冰/雷各1次)",
            en: "Prioritize 4000 ATK (max A4 buff), then maximize damage: E1 + Q1 + Q2 + 4 hammer hits (Pyro/Hydro/Cryo/Electro)"
        ),
        tags: "输出",
        four: TargetFunctionFor::SomeWho(CharacterName::Prune),
        image: TargetFunctionMetaImage::Avatar,
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = None;

    fn create(_character: &CharacterCommonData, _weapon: &WeaponCommonData, _config: &TargetFunctionConfig) -> Box<dyn TargetFunction> {
        Box::new(PruneDefaultTargetFunction)
    }
}

impl TargetFunction for PruneDefaultTargetFunction {
    fn get_target_function_opt_config(&self) -> TargetFunctionOptConfig {
        unimplemented!()
    }

    fn get_default_artifact_config(&self, _team_config: &TeamQuantization) -> ArtifactEffectConfig {
        ArtifactEffectConfigBuilder::new()
            .build()
    }

    fn target(&self, attribute: &SimpleAttributeGraph2, character: &Character<SimpleAttributeGraph2>, _weapon: &Weapon<SimpleAttributeGraph2>, _artifacts: &[&Artifact], enemy: &Enemy) -> f64 {
        let context: DamageContext<'_, SimpleAttributeGraph2> = DamageContext {
            character_common_data: &character.common_data,
            attribute,
            enemy,
        };

        let skill_config = CharacterSkillConfig::Prune;
        let get_dmg = |s: PruneDamageEnum| {
            Prune::damage::<SimpleDamageBuilder>(&context, s, &skill_config, None).normal.expectation
        };

        let e1 = get_dmg(PruneDamageEnum::E1);
        let q1 = get_dmg(PruneDamageEnum::Q1);
        let q2 = get_dmg(PruneDamageEnum::Q2);
        let hammer = get_dmg(PruneDamageEnum::A1HammerPyro)
            + get_dmg(PruneDamageEnum::A1HammerHydro)
            + get_dmg(PruneDamageEnum::A1HammerCryo)
            + get_dmg(PruneDamageEnum::A1HammerElectro);

        let dmg = e1 + q1 + q2 + hammer;

        // 布伦妮为辅助定位: 优先保证 4000 攻击力，让「振铃同心」(A4)加成拉满(+50%)。
        // 未达到 4000 时，以 (atk/4000)² 作为伤害倒补与进度梯度；同时加上 atk 本身为梯度引导。
        let atk = attribute.get_value(AttributeName::ATK);
        let atk_factor = (atk / 4000.0).min(1.0);
        dmg * atk_factor * atk_factor + atk
    }
}
