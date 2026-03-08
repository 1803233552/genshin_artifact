use crate::artifacts::Artifact;
use crate::artifacts::effect_config::{ArtifactEffectConfig, ArtifactEffectConfigBuilder};
use crate::attribute::{Attribute, AttributeName, SimpleAttributeGraph2};
use crate::character::character_common_data::CharacterCommonData;
use crate::character::{Character, CharacterName};
use crate::character::characters::anemo::varka::Varka;
use crate::character::skill_config::CharacterSkillConfig;
use crate::character::traits::CharacterTrait;
use crate::common::i18n::locale;
use crate::common::item_config_type::{ItemConfig, ItemConfigType};
use crate::damage::{DamageContext, SimpleDamageBuilder};
use crate::enemies::Enemy;
use crate::target_functions::target_function::TargetFunctionMetaTrait;
use crate::target_functions::target_function_meta::{TargetFunctionFor, TargetFunctionMeta, TargetFunctionMetaImage};
use crate::target_functions::{TargetFunction, TargetFunctionConfig, TargetFunctionName};
use crate::target_functions::target_function_opt_config::TargetFunctionOptConfig;
use crate::team::TeamQuantization;
use crate::weapon::Weapon;
use crate::weapon::weapon_common_data::WeaponCommonData;

pub struct VarkaDefaultTargetFunction {
    pub recharge_demand: f64,
}

impl TargetFunctionMetaTrait for VarkaDefaultTargetFunction {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: TargetFunctionMeta = TargetFunctionMeta {
        name: TargetFunctionName::VarkaDefault,
        name_locale: locale!(zh_cn: "法尔伽-北风之龙", en: "Varka-Knight of Boreas"),
        description: locale!(zh_cn: "使得期望伤害最大：E + (狂飙突进1-5 + 四风将起) * 2 + Q1 + Q2", en: "Maximize expectation: E + (Mode Normal 1-5 + Special E) * 2 + Q1 + Q2"),
        tags: "输出",
        four: TargetFunctionFor::SomeWho(CharacterName::Varka),
        image: TargetFunctionMetaImage::Avatar,
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "recharge_demand",
            title: ItemConfig::DEFAULT_RECHARGE_TITLE,
            config: ItemConfigType::Float { min: 1.0, max: 3.0, default: 1.0 }
        }
    ]);

    fn create(character: &CharacterCommonData, weapon: &WeaponCommonData, config: &TargetFunctionConfig) -> Box<dyn TargetFunction> {
        let recharge_demand = match *config {
            TargetFunctionConfig::VarkaDefault { recharge_demand } => recharge_demand,
            _ => 1.0
        };
        Box::new(VarkaDefaultTargetFunction {
            recharge_demand,
        })
    }
}

impl TargetFunction for VarkaDefaultTargetFunction {
    fn get_target_function_opt_config(&self) -> TargetFunctionOptConfig {
        unimplemented!()
    }

    fn get_default_artifact_config(&self, _team_config: &TeamQuantization) -> ArtifactEffectConfig {
        ArtifactEffectConfigBuilder::new()
            .a_day_carved_from_rising_winds(1.0, true)
            .build()
    }

    fn target(&self, attribute: &SimpleAttributeGraph2, character: &Character<SimpleAttributeGraph2>, _weapon: &Weapon<SimpleAttributeGraph2>, _artifacts: &[&Artifact], enemy: &Enemy) -> f64 {
        let context = DamageContext {
            character_common_data: &character.common_data,
            attribute,
            enemy,
        };

        type AD = crate::character::characters::anemo::varka::VarkaDamageEnum;
        let get_dmg = |s: AD| {
            Varka::damage::<SimpleDamageBuilder>(
                &context,
                s,
                &CharacterSkillConfig::Varka,
                None
            ).normal.expectation
        };

        let e_dmg = get_dmg(AD::E);
        let q1_dmg = get_dmg(AD::Q1);
        let q2_dmg = get_dmg(AD::Q2);

        let mut mode_dmg = 0.0;
        mode_dmg += get_dmg(AD::ModeNormal1);
        mode_dmg += get_dmg(AD::ModeNormal2_1);
        mode_dmg += get_dmg(AD::ModeNormal2_2);
        mode_dmg += get_dmg(AD::ModeNormal3_1);
        mode_dmg += get_dmg(AD::ModeNormal3_2);
        mode_dmg += get_dmg(AD::ModeNormal4_1);
        mode_dmg += get_dmg(AD::ModeNormal4_2);
        mode_dmg += get_dmg(AD::ModeNormal5_1);
        mode_dmg += get_dmg(AD::ModeNormal5_2);
        mode_dmg += get_dmg(AD::SpecialE1);
        mode_dmg += get_dmg(AD::SpecialE2);

        let total_dmg = e_dmg + mode_dmg * 2.0 + q1_dmg + q2_dmg;

        let recharge = attribute.get_value(AttributeName::Recharge);
        let recharge_ratio = recharge.min(self.recharge_demand);

        total_dmg * recharge_ratio
    }
}
