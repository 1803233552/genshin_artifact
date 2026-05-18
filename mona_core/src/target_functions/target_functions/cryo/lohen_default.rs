use crate::artifacts::effect_config::{ArtifactEffectConfig, ArtifactEffectConfigBuilder};
use crate::attribute::SimpleAttributeGraph2;
use crate::character::Character;
use crate::character::character_common_data::CharacterCommonData;
use crate::character::characters::cryo::lohen::Lohen;
use crate::character::prelude::CharacterTrait;
use crate::character::{CharacterName};
use crate::character::skill_config::CharacterSkillConfig;
use crate::damage::{DamageContext, SimpleDamageBuilder};
use crate::enemies::Enemy;
use crate::target_functions::target_function::TargetFunctionMetaTrait;
use crate::target_functions::target_function_meta::{TargetFunctionFor, TargetFunctionMeta, TargetFunctionMetaImage};
use crate::target_functions::target_function_opt_config::TargetFunctionOptConfig;
use crate::target_functions::{TargetFunction, TargetFunctionConfig, TargetFunctionName};
use crate::team::TeamQuantization;
use crate::weapon::Weapon;
use crate::weapon::weapon_common_data::WeaponCommonData;
use crate::artifacts::Artifact;
use crate::common::StatName;

pub struct LohenDefaultTargetFunction;

impl TargetFunctionMetaTrait for LohenDefaultTargetFunction {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: TargetFunctionMeta = TargetFunctionMeta {
        name: TargetFunctionName::LohenDefault,
        name_locale: crate::common::i18n::locale!(
            zh_cn: "洛恩-奇谋诡道",
            en: "Lohen-Covert Stratagem"
        ),
        description: crate::common::i18n::locale!(
            zh_cn: "一轮奇谋循环伤害（裁罚遂成 + 镂骨彻心 ×3）",
            en: "Burst rotation: Verdict + Carve ×3"
        ),
        tags: "伤害",
        four: TargetFunctionFor::SomeWho(CharacterName::Lohen),
        image: TargetFunctionMetaImage::Avatar
    };

    fn create(_character: &CharacterCommonData, _weapon: &WeaponCommonData, _config: &TargetFunctionConfig) -> Box<dyn TargetFunction> {
        Box::new(LohenDefaultTargetFunction)
    }
}

impl TargetFunction for LohenDefaultTargetFunction {
    fn get_target_function_opt_config(&self) -> TargetFunctionOptConfig {
        TargetFunctionOptConfig {
            atk_fixed: 0.0,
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
            bonus_electro: 0.0,
            bonus_pyro: 0.0,
            bonus_hydro: 0.0,
            bonus_anemo: 0.0,
            bonus_cryo: 1.0,
            bonus_geo: 0.0,
            bonus_dendro: 0.0,
            bonus_physical: 0.0,
            sand_main_stats: vec![
                StatName::ATKPercentage,
                StatName::CriticalRate,
                StatName::CriticalDamage,
            ],
            goblet_main_stats: vec![
                StatName::CryoBonus,
                StatName::ATKPercentage,
            ],
            head_main_stats: vec![
                StatName::CriticalRate,
                StatName::CriticalDamage,
                StatName::ATKPercentage,
            ],
            set_names: None,
            very_critical_set_names: None,
            normal_threshold: TargetFunctionOptConfig::DEFAULT_NORMAL_THRESHOLD,
            critical_threshold: TargetFunctionOptConfig::DEFAULT_CRITICAL_THRESHOLD,
            very_critical_threshold: TargetFunctionOptConfig::DEFAULT_VERY_CRITICAL_THRESHOLD,
        }
    }

    fn get_default_artifact_config(&self, _team_config: &TeamQuantization) -> ArtifactEffectConfig {
        ArtifactEffectConfigBuilder::new().build()
    }

    fn target(&self, attribute: &SimpleAttributeGraph2, character: &Character<SimpleAttributeGraph2>, _weapon: &Weapon<SimpleAttributeGraph2>, _artifacts: &[&Artifact], _enemy: &Enemy) -> f64 {
        let context = DamageContext {
            character_common_data: &character.common_data,
            attribute, enemy: _enemy
        };

        type S = <Lohen as CharacterTrait>::DamageEnumType;
        let config = CharacterSkillConfig::NoConfig;

        // Q: 裁罚遂成 (6 段)
        let dmg_q = Lohen::damage_internal::<SimpleDamageBuilder>(&context, S::Q1 as usize, &config, None);
        // ECarve: 镂骨彻心 (4 段) ×3 (奇谋至多3次)
        let dmg_e = Lohen::damage_internal::<SimpleDamageBuilder>(&context, S::ECarve as usize, &config, None);

        // 奇谋普攻一套 1+2+3+4+5(2段)
        let n1 = Lohen::damage_internal::<SimpleDamageBuilder>(&context, S::CovertNormal1 as usize, &config, None);
        let n2 = Lohen::damage_internal::<SimpleDamageBuilder>(&context, S::CovertNormal2 as usize, &config, None);
        let n3 = Lohen::damage_internal::<SimpleDamageBuilder>(&context, S::CovertNormal3 as usize, &config, None);
        let n4 = Lohen::damage_internal::<SimpleDamageBuilder>(&context, S::CovertNormal4 as usize, &config, None);
        let n51 = Lohen::damage_internal::<SimpleDamageBuilder>(&context, S::CovertNormal51 as usize, &config, None);
        let n52 = Lohen::damage_internal::<SimpleDamageBuilder>(&context, S::CovertNormal52 as usize, &config, None);

        let combo = n1.normal.expectation
            + n2.normal.expectation
            + n3.normal.expectation
            + n4.normal.expectation
            + n51.normal.expectation
            + n52.normal.expectation;

        // 一轮: Q (6段) + ECarve (4段) ×3 + 一套奇谋普攻
        dmg_q.normal.expectation * 6.0
            + dmg_e.normal.expectation * 4.0 * 3.0
            + combo
    }
}
