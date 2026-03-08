use crate::artifacts::Artifact;
use crate::artifacts::effect_config::{ArtifactEffectConfig, ArtifactEffectConfigBuilder};
use crate::attribute::{Attribute, AttributeName, SimpleAttributeGraph2};
use crate::character::{Character, CharacterName};
use crate::character::character_common_data::CharacterCommonData;
use crate::character::characters::Columbina;
use crate::character::traits::CharacterTrait;
use crate::character::skill_config::CharacterSkillConfig;
use crate::common::i18n::{locale, I18nLocale};
use crate::common::StatName;
use crate::damage::{DamageContext, SimpleDamageBuilder};
use crate::enemies::Enemy;
use crate::target_functions::target_function::TargetFunctionMetaTrait;
use crate::target_functions::target_function_meta::{TargetFunctionFor, TargetFunctionMeta, TargetFunctionMetaImage};
use crate::target_functions::target_function_opt_config::TargetFunctionOptConfig;
use crate::target_functions::{TargetFunction, TargetFunctionConfig, TargetFunctionName};
use crate::team::TeamQuantization;
use crate::weapon::weapon_common_data::WeaponCommonData;
use crate::weapon::Weapon;
use crate::common::item_config_type::{ItemConfig, ItemConfigType};

pub struct ColumbinaDefaultTargetFunction {
    pub recharge_demand: f64,
    pub moonelectro_ratio: f64,
    pub moonbloom_ratio: f64,
    pub mooncrystallize_ratio: f64,
}

impl ColumbinaDefaultTargetFunction {
    pub fn new(config: &TargetFunctionConfig) -> Self {
        let (recharge_demand, moonelectro_ratio, moonbloom_ratio, mooncrystallize_ratio) = match *config {
            TargetFunctionConfig::ColumbinaDefault {
                recharge_demand,
                moonelectro_ratio,
                moonbloom_ratio,
                mooncrystallize_ratio,
            } => (recharge_demand, moonelectro_ratio, moonbloom_ratio, mooncrystallize_ratio),
            _ => (1.2, 0.0, 0.0, 0.0)
        };

        ColumbinaDefaultTargetFunction {
            recharge_demand,
            moonelectro_ratio,
            moonbloom_ratio,
            mooncrystallize_ratio,
        }
    }
}

impl TargetFunction for ColumbinaDefaultTargetFunction {
    fn get_target_function_opt_config(&self) -> TargetFunctionOptConfig {
        TargetFunctionOptConfig {
            atk_fixed: 0.1,
            atk_percentage: 0.1,
            hp_fixed: 0.5,
            hp_percentage: 1.0,
            def_fixed: 0.0,
            def_percentage: 0.0,
            recharge: 0.2,
            elemental_mastery: 0.3,
            critical: 1.0,
            critical_damage: 1.0,
            healing_bonus: 0.0,
            bonus_electro: 0.0,
            bonus_pyro: 0.0,
            bonus_hydro: 1.0,
            bonus_anemo: 0.0,
            bonus_cryo: 0.0,
            bonus_geo: 0.0,
            bonus_dendro: 0.0,
            bonus_physical: 0.0,
            sand_main_stats: vec![StatName::HPPercentage, StatName::ElementalMastery],
            goblet_main_stats: vec![StatName::HydroBonus, StatName::HPPercentage],
            head_main_stats: vec![StatName::CriticalRate, StatName::CriticalDamage, StatName::HPPercentage],
            set_names: None,
            very_critical_set_names: None,
            normal_threshold: TargetFunctionOptConfig::DEFAULT_NORMAL_THRESHOLD,
            critical_threshold: TargetFunctionOptConfig::DEFAULT_CRITICAL_THRESHOLD,
            very_critical_threshold: TargetFunctionOptConfig::DEFAULT_VERY_CRITICAL_THRESHOLD,
        }
    }

    fn get_default_artifact_config(&self, _team_config: &TeamQuantization) -> ArtifactEffectConfig {
        ArtifactEffectConfigBuilder::new()
            .realm_mirror_night(2, 1)
            .spin_moon_serenade(2, 1)
            .aubade_of_morningstar_and_moon(1.0, true)
            .build()
    }

    fn target(&self, attribute: &SimpleAttributeGraph2, character: &Character<SimpleAttributeGraph2>, _weapon: &Weapon<SimpleAttributeGraph2>, _artifacts: &[&Artifact], enemy: &Enemy) -> f64 {
        let recharge_demand = self.recharge_demand;

        let recharge = attribute.get_value(AttributeName::Recharge);
        let recharge_ratio = recharge.min(recharge_demand) / recharge_demand;

        let context = DamageContext {
            character_common_data: &character.common_data,
            attribute,
            enemy,
        };

        type S = <Columbina as CharacterTrait>::DamageEnumType;
        let dmg_e = Columbina::damage::<SimpleDamageBuilder>(&context, S::EDmg, &CharacterSkillConfig::NoConfig, None).normal.expectation;
        let dmg_q = Columbina::damage::<SimpleDamageBuilder>(&context, S::QDmg, &CharacterSkillConfig::NoConfig, None).normal.expectation;
        let dmg_e_continuous = Columbina::damage::<SimpleDamageBuilder>(&context, S::EContinuous, &CharacterSkillConfig::NoConfig, None).normal.expectation;
        
        let res_moonelectro = Columbina::damage::<SimpleDamageBuilder>(&context, S::EInterferenceCharged, &CharacterSkillConfig::NoConfig, None);
        let dmg_moonelectro = res_moonelectro.direct_moonelectro.unwrap_or(res_moonelectro.normal).expectation;

        let res_moonbloom = Columbina::damage::<SimpleDamageBuilder>(&context, S::EInterferenceBloom, &CharacterSkillConfig::NoConfig, None);
        let dmg_moonbloom = res_moonbloom.direct_moonbloom.unwrap_or(res_moonbloom.normal).expectation * 5.0;

        let res_mooncrystallize = Columbina::damage::<SimpleDamageBuilder>(&context, S::EInterferenceCrystallize, &CharacterSkillConfig::NoConfig, None);
        let dmg_mooncrystallize = res_mooncrystallize.direct_mooncrystallize.unwrap_or(res_mooncrystallize.normal).expectation;

        let dmg_interference = (dmg_moonelectro * self.moonelectro_ratio + dmg_moonbloom * self.moonbloom_ratio + dmg_mooncrystallize * self.mooncrystallize_ratio) * 4.0;

        (dmg_e + dmg_q + dmg_e_continuous * 12.0 + dmg_interference) * recharge_ratio
    }
}

impl TargetFunctionMetaTrait for ColumbinaDefaultTargetFunction {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: TargetFunctionMeta = TargetFunctionMeta {
        name: TargetFunctionName::ColumbinaDefault,
        name_locale: locale!(zh_cn: "哥伦比娅-默认", en: "Columbina-Default"),
        description: locale!(zh_cn: "一轮伤害=万古潮汐技能伤害+她的乡愁技能伤害+引力涟漪·持续伤害x12+(引力干涉·月感电伤害x月感电应用比例+引力干涉·月绽放伤害x5x月绽放应用比例+引力干涉·月结晶伤害x月结晶应用比例)x4", en: "Columbina Default Target Function"),
        tags: "输出",
        four: TargetFunctionFor::SomeWho(CharacterName::Columbina),
        image: TargetFunctionMetaImage::Avatar,
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "recharge_demand",
            title: locale!(zh_cn: "充能需求", en: "Recharge Demand"),
            config: ItemConfigType::Float { min: 1.0, max: 3.0, default: 1.9 },
        },
        ItemConfig {
            name: "moonelectro_ratio",
            title: locale!(zh_cn: "月感电应用比例", en: "Moon Electro Ratio"),
            config: ItemConfigType::Float { min: 0.0, max: 1.0, default: 1.0 },
        },
        ItemConfig {
            name: "moonbloom_ratio",
            title: locale!(zh_cn: "月绽放应用比例", en: "Moon Bloom Ratio"),
            config: ItemConfigType::Float { min: 0.0, max: 1.0, default: 0.0 },
        },
        ItemConfig {
            name: "mooncrystallize_ratio",
            title: locale!(zh_cn: "月结晶应用比例", en: "Moon Crystallize Ratio"),
            config: ItemConfigType::Float { min: 0.0, max: 1.0, default: 0.0 },
        }
    ]);

    fn create(_character: &CharacterCommonData, _weapon: &WeaponCommonData, config: &TargetFunctionConfig) -> Box<dyn TargetFunction> {
        Box::new(ColumbinaDefaultTargetFunction::new(config))
    }
}

