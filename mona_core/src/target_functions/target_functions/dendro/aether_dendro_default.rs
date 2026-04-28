use crate::artifacts::Artifact;
use crate::artifacts::effect_config::ArtifactEffectConfig;
use crate::attribute::SimpleAttributeGraph2;
use crate::character::{Character, CharacterName};
use crate::character::character_common_data::CharacterCommonData;
use crate::character::characters::traveller::aether_dendro::AetherDendro;
use crate::character::skill_config::CharacterSkillConfig;
use crate::character::traits::CharacterTrait;
use crate::common::i18n::locale;
use crate::common::item_config_type::{ItemConfig, ItemConfigType};
use crate::damage::{DamageContext, SimpleDamageBuilder};
use crate::enemies::Enemy;
use crate::target_functions::{TargetFunction, TargetFunctionConfig, TargetFunctionName};
use crate::target_functions::target_function::TargetFunctionMetaTrait;
use crate::target_functions::target_function_meta::{TargetFunctionFor, TargetFunctionMeta, TargetFunctionMetaImage};
use crate::target_functions::target_function_opt_config::TargetFunctionOptConfig;
use crate::team::TeamQuantization;
use crate::weapon::Weapon;
use crate::weapon::weapon_common_data::WeaponCommonData;

pub struct AetherDendroDefaultTargetFunction {
    pub spread_rate: f64,
}

impl TargetFunction for AetherDendroDefaultTargetFunction {
    fn get_target_function_opt_config(&self) -> TargetFunctionOptConfig {
        unimplemented!()
    }

    fn get_default_artifact_config(&self, _team_config: &TeamQuantization) -> ArtifactEffectConfig {
        ArtifactEffectConfig::default()
    }

    fn target(&self, attribute: &SimpleAttributeGraph2, character: &Character<SimpleAttributeGraph2>, _weapon: &Weapon<SimpleAttributeGraph2>, _artifacts: &[&Artifact], enemy: &Enemy) -> f64 {
        let context: DamageContext<'_, SimpleAttributeGraph2> = DamageContext {
            character_common_data: &character.common_data,
            attribute,
            enemy,
        };

        type S = <AetherDendro as CharacterTrait>::DamageEnumType;
        let dmg_lamp = AetherDendro::damage::<SimpleDamageBuilder>(&context, S::Lamp, &CharacterSkillConfig::NoConfig, None);
        let normal = dmg_lamp.normal.expectation;
        let r = self.spread_rate;
        // fast-path：纯直伤或纯蔓激化时跳过反应字段取值与权重计算
        if r == 0.0 { return normal; }
        let spread = dmg_lamp.spread.map(|x| x.expectation).unwrap_or(normal);
        if r == 1.0 { return spread; }
        normal * (1.0 - r) + spread * r
    }
}

impl TargetFunctionMetaTrait for AetherDendroDefaultTargetFunction {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: TargetFunctionMeta = TargetFunctionMeta {
        name: TargetFunctionName::AetherDendroDefault,
        name_locale: locale!(
            zh_cn: "空(草)-草灯莲输出",
            en: "Aether(Dendro)-Lea Lotus Lamp DPS"
        ),
        description: locale!(
            zh_cn: "最大化草灯莲攻击伤害，可设置蔓激化反应比例",
            en: "Maximize Lea Lotus Lamp Attack DMG, with configurable Spread reaction ratio"
        ),
        tags: "输出",
        four: TargetFunctionFor::SomeWho(CharacterName::AetherDendro),
        image: TargetFunctionMetaImage::Avatar,
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "spread_rate",
            title: locale!(zh_cn: "蔓激化比例", en: "Spread Ratio"),
            config: ItemConfigType::Float { min: 0.0, max: 1.0, default: 0.0 },
        }
    ]);

    fn create(_character: &CharacterCommonData, _weapon: &WeaponCommonData, config: &TargetFunctionConfig) -> Box<dyn TargetFunction> {
        let spread_rate = match *config {
            TargetFunctionConfig::AetherDendroDefault { spread_rate } => spread_rate,
            _ => 0.0,
        }.clamp(0.0, 1.0);
        Box::new(AetherDendroDefaultTargetFunction { spread_rate })
    }
}
