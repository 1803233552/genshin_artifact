use crate::artifacts::effect_config::{ArtifactEffectConfig, ArtifactEffectConfigBuilder};
use crate::artifacts::Artifact;
use crate::attribute::SimpleAttributeGraph2;
use crate::character::character_common_data::CharacterCommonData;
use crate::character::characters::electro::yae_miko::YaeMiko;
use crate::character::skill_config::CharacterSkillConfig;
use crate::character::traits::CharacterTrait;
use crate::character::{Character, CharacterName};
use crate::common::i18n::locale;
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

/// 三次杀生樱攻击与一次「祓所之讬宣：落雷·星超导」的总期望伤害。
/// 二命及以上时，杀生樱由叁阶自动切换为肆阶。
pub struct YaeMikoSakuraStellarTargetFunction;

impl TargetFunction for YaeMikoSakuraStellarTargetFunction {
    fn get_target_function_opt_config(&self) -> TargetFunctionOptConfig {
        TargetFunctionOptConfig {
            atk_fixed: 0.1,
            atk_percentage: 1.0,
            hp_fixed: 0.0,
            hp_percentage: 0.0,
            def_fixed: 0.0,
            def_percentage: 0.0,
            recharge: 0.0,
            elemental_mastery: 1.0,
            critical: 1.0,
            critical_damage: 1.0,
            healing_bonus: 0.0,
            bonus_electro: 1.0,
            bonus_pyro: 0.0,
            bonus_hydro: 0.0,
            bonus_anemo: 0.0,
            bonus_cryo: 0.0,
            bonus_geo: 0.0,
            bonus_dendro: 0.0,
            bonus_physical: 0.0,
            sand_main_stats: vec![StatName::ATKPercentage, StatName::ElementalMastery],
            goblet_main_stats: vec![StatName::ElectroBonus, StatName::ATKPercentage, StatName::ElementalMastery],
            head_main_stats: vec![StatName::CriticalRate, StatName::CriticalDamage],
            set_names: None,
            very_critical_set_names: None,
            normal_threshold: TargetFunctionOptConfig::DEFAULT_NORMAL_THRESHOLD,
            critical_threshold: TargetFunctionOptConfig::DEFAULT_CRITICAL_THRESHOLD,
            very_critical_threshold: TargetFunctionOptConfig::DEFAULT_VERY_CRITICAL_THRESHOLD,
        }
    }

    fn get_default_artifact_config(&self, _team_config: &TeamQuantization) -> ArtifactEffectConfig {
        ArtifactEffectConfigBuilder::new()
            .thundersoother(1.0)
            .gilded_dreams(1, 2, 1.0)
            .disenchantment_in_deep_shadow(1.0)
            .build()
    }

    fn target(
        &self,
        attribute: &SimpleAttributeGraph2,
        character: &Character<SimpleAttributeGraph2>,
        _weapon: &Weapon<SimpleAttributeGraph2>,
        _artifacts: &[&Artifact],
        enemy: &Enemy,
    ) -> f64 {
        let context = DamageContext {
            character_common_data: &character.common_data,
            attribute,
            enemy,
        };
        type S = <YaeMiko as CharacterTrait>::DamageEnumType;
        let config = CharacterSkillConfig::NoConfig;
        let sakura = if character.common_data.constellation >= 2 {
            S::E4
        } else {
            S::E3
        };

        let sakura_damage = YaeMiko::damage::<SimpleDamageBuilder>(&context, sakura, &config, None)
            .normal
            .expectation;
        let stellar_damage = YaeMiko::damage::<SimpleDamageBuilder>(
            &context,
            S::A4LightningStellar,
            &config,
            None,
        )
        .direct_stellarconduct
        .map(|damage| damage.expectation)
        .unwrap_or(0.0);

        sakura_damage * 3.0 + stellar_damage
    }
}

impl TargetFunctionMetaTrait for YaeMikoSakuraStellarTargetFunction {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: TargetFunctionMeta = TargetFunctionMeta {
        name: TargetFunctionName::YaeMikoSakuraStellar,
        name_locale: locale!(
            zh_cn: "八重神子-杀生樱·星超导",
            en: "Yae Miko-Sesshou Sakura & Stellar Conduct"
        ),
        description: locale!(
            zh_cn: "三次杀生樱伤害与一次「祓所之讬宣：落雷·星超导」的总期望伤害；二命及以上自动使用肆阶杀生樱，否则使用叁阶",
            en: "Expected damage of three Sesshou Sakura strikes and one Wakizashi Stellar Conduct strike; uses Level 4 Sakura at C2+, otherwise Level 3"
        ),
        tags: "输出,星烁",
        four: TargetFunctionFor::SomeWho(CharacterName::YaeMiko),
        image: TargetFunctionMetaImage::Avatar,
    };

    fn create(
        _character: &CharacterCommonData,
        _weapon: &WeaponCommonData,
        _config: &TargetFunctionConfig,
    ) -> Box<dyn TargetFunction> {
        Box::new(YaeMikoSakuraStellarTargetFunction)
    }
}
