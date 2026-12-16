use crate::artifacts::effect_config::{ArtifactEffectConfig, ArtifactEffectConfigBuilder};
use crate::artifacts::{Artifact, ArtifactSetName};
use crate::attribute::SimpleAttributeGraph2;
use crate::character::character_common_data::CharacterCommonData;
use crate::character::characters::anemo::vesna::Vesna;
use crate::character::skill_config::CharacterSkillConfig;
use crate::character::traits::CharacterTrait;
use crate::character::{Character, CharacterName};
use crate::common::i18n::locale;
use crate::common::{Element, StatName};
use crate::damage::{DamageContext, SimpleDamageBuilder};
use crate::enemies::Enemy;
use crate::target_functions::target_function::TargetFunctionMetaTrait;
use crate::target_functions::target_function_meta::{
    TargetFunctionFor, TargetFunctionMeta, TargetFunctionMetaImage,
};
use crate::target_functions::target_function_opt_config::TargetFunctionOptConfig;
use crate::target_functions::{TargetFunction, TargetFunctionConfig, TargetFunctionName};
use crate::team::TeamQuantization;
use crate::weapon::weapon_common_data::WeaponCommonData;
use crate::weapon::Weapon;

/// 翔风剑·三阶灵剑最终段「星扩散」的期望伤害。
///
/// 直伤星扩散只吃攻击力、元素精通、暴击区与星扩散增伤，
/// 不吃风元素伤害加成，因此主词条优先级为重击/攻击力、精通与暴击。
pub struct VesnaStellarSwirlTargetFunction;

impl TargetFunction for VesnaStellarSwirlTargetFunction {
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
            bonus_electro: 0.0,
            bonus_pyro: 0.0,
            bonus_hydro: 0.0,
            bonus_anemo: 0.0,
            bonus_cryo: 0.0,
            bonus_geo: 0.0,
            bonus_dendro: 0.0,
            bonus_physical: 0.0,
            sand_main_stats: vec![StatName::ATKPercentage, StatName::ElementalMastery],
            goblet_main_stats: vec![StatName::ATKPercentage, StatName::ElementalMastery],
            head_main_stats: vec![StatName::CriticalRate, StatName::CriticalDamage],
            set_names: Some(vec![
                ArtifactSetName::ViridescentVenerer,
                ArtifactSetName::ScarletProof,
            ]),
            very_critical_set_names: None,
            normal_threshold: TargetFunctionOptConfig::DEFAULT_NORMAL_THRESHOLD,
            critical_threshold: TargetFunctionOptConfig::DEFAULT_CRITICAL_THRESHOLD,
            very_critical_threshold: TargetFunctionOptConfig::DEFAULT_VERY_CRITICAL_THRESHOLD,
        }
    }

    fn get_default_artifact_config(&self, _team_config: &TeamQuantization) -> ArtifactEffectConfig {
        ArtifactEffectConfigBuilder::new()
            // 星扩散触发翠绿之影四件套时额外降低冰元素抗性；
            // 不能传入 Anemo，否则会错误地降低风抗。
            .viridescent_venerer(Element::Cryo, 1.0)
            .scarlet_proof(1.0)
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

        type S = <Vesna as CharacterTrait>::DamageEnumType;

        Vesna::damage::<SimpleDamageBuilder>(
            &context,
            S::SwordSpirit3FinalStellarSwirl,
            &CharacterSkillConfig::NoConfig,
            None,
        )
        .direct_stellarswirl
        .map(|damage| damage.expectation)
        .unwrap_or(0.0)
    }
}

impl TargetFunctionMetaTrait for VesnaStellarSwirlTargetFunction {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: TargetFunctionMeta = TargetFunctionMeta {
        name: TargetFunctionName::VesnaStellarSwirl,
        name_locale: locale!(
            zh_cn: "薇斯纳-雪宴之锋",
            en: "Vesna-Snow Feast's Edge"
        ),
        description: locale!(
            zh_cn: "最大化翔风剑·三阶灵剑最终段「星扩散」的期望伤害",
            en: "Maximize expected DMG of Gale Sword Tier 3 Spirit Sword Final Hit: Stellar Swirl"
        ),
        tags: "输出,星烁",
        four: TargetFunctionFor::SomeWho(CharacterName::Vesna),
        image: TargetFunctionMetaImage::Avatar,
    };

    fn create(
        _character: &CharacterCommonData,
        _weapon: &WeaponCommonData,
        _config: &TargetFunctionConfig,
    ) -> Box<dyn TargetFunction> {
        Box::new(VesnaStellarSwirlTargetFunction)
    }
}
