use crate::artifacts::effect_config::{ArtifactEffectConfig, ArtifactEffectConfigBuilder};
use crate::artifacts::Artifact;
use crate::attribute::SimpleAttributeGraph2;
use crate::character::character_common_data::CharacterCommonData;
use crate::character::characters::cryo::anastasya::{Anastasya, AnastasyaDamageEnum};
use crate::character::skill_config::CharacterSkillConfig;
use crate::character::traits::CharacterTrait;
use crate::character::{Character, CharacterName};
use crate::common::i18n::locale;
use crate::common::item_config_type::{ItemConfig, ItemConfigType};
use crate::common::{Element, StatName};
use crate::damage::{DamageContext, SimpleDamageBuilder};
use crate::enemies::Enemy;
use crate::target_functions::target_function::TargetFunctionMetaTrait;
use crate::target_functions::target_function_meta::{TargetFunctionFor, TargetFunctionMeta, TargetFunctionMetaImage};
use crate::target_functions::target_function_opt_config::TargetFunctionOptConfig;
use crate::target_functions::{TargetFunction, TargetFunctionConfig, TargetFunctionName};
use crate::team::TeamQuantization;
use crate::weapon::weapon_common_data::WeaponCommonData;
use crate::weapon::Weapon;

pub struct AnastasyaDefaultTargetFunction {
    pub damage_type: usize,
}

impl Default for AnastasyaDefaultTargetFunction {
    fn default() -> Self {
        Self { damage_type: 0 }
    }
}

impl AnastasyaDefaultTargetFunction {
    pub fn new(config: &TargetFunctionConfig) -> Self {
        let damage_type = match *config {
            TargetFunctionConfig::AnastasyaDefault { damage_type } => damage_type.min(1),
            _ => 0,
        };
        Self { damage_type }
    }
}

impl TargetFunction for AnastasyaDefaultTargetFunction {
    fn get_target_function_opt_config(&self) -> TargetFunctionOptConfig {
        TargetFunctionOptConfig {
            atk_fixed: 0.1,
            atk_percentage: 1.0,
            hp_fixed: 0.0,
            hp_percentage: 0.0,
            def_fixed: 0.0,
            def_percentage: 0.0,
            recharge: 0.1,
            elemental_mastery: 0.8,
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
            set_names: None,
            very_critical_set_names: None,
            normal_threshold: TargetFunctionOptConfig::DEFAULT_NORMAL_THRESHOLD,
            critical_threshold: TargetFunctionOptConfig::DEFAULT_CRITICAL_THRESHOLD,
            very_critical_threshold: TargetFunctionOptConfig::DEFAULT_VERY_CRITICAL_THRESHOLD,
        }
    }

    fn get_default_artifact_config(&self, _team_config: &TeamQuantization) -> ArtifactEffectConfig {
        // 肇史之遗对所有星烁反应伤害均提供 +20% 暴击率（冰伤另 +20%），两种伤害类型都默认启用。
        if self.damage_type == 1 {
            // 星扩散：血红之证（星扩散增伤+40%、暴击率+16%）+ 翠绿之影（星扩散增伤+20%、降冰抗40%）+ 肇史之遗
            ArtifactEffectConfigBuilder::new()
                .viridescent_venerer(Element::Cryo, 1.0)
                .scarlet_proof(1.0)
                .epochal_advent(1.0, true)
                .build()
        } else {
            // 星超导：影中沉凝的幻灭（星超导增伤+40%、暴击率+16%）+ 肇史之遗
            ArtifactEffectConfigBuilder::new()
                .disenchantment_in_deep_shadow(1.0)
                .epochal_advent(1.0, true)
                .build()
        }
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
        let skill_config = CharacterSkillConfig::NoConfig;
        let conduct = |s: AnastasyaDamageEnum| {
            Anastasya::damage::<SimpleDamageBuilder>(&context, s, &skill_config, None)
                .direct_stellarconduct
                .map(|d| d.expectation)
                .unwrap_or(0.0)
        };
        let swirl = |s: AnastasyaDamageEnum| {
            Anastasya::damage::<SimpleDamageBuilder>(&context, s, &skill_config, None)
                .direct_stellarswirl
                .map(|d| d.expectation)
                .unwrap_or(0.0)
        };

        if self.damage_type == 1 {
            // 星扩散：E·圣佑之枪1-5段 + Q·裁灭1-3段 + 永夜将明星扩散伤害
            swirl(AnastasyaDamageEnum::Spear1StellarSwirl)
                + swirl(AnastasyaDamageEnum::Spear2StellarSwirl)
                + swirl(AnastasyaDamageEnum::Spear3StellarSwirl)
                + swirl(AnastasyaDamageEnum::Spear4StellarSwirl)
                + swirl(AnastasyaDamageEnum::Spear5StellarSwirl)
                + swirl(AnastasyaDamageEnum::Slam1StellarSwirl)
                + swirl(AnastasyaDamageEnum::Slam2StellarSwirl)
                + swirl(AnastasyaDamageEnum::Slam3StellarSwirl)
                + swirl(AnastasyaDamageEnum::BurstGloryStellarSwirl)
        } else {
            // 星超导：E·圣佑之枪1-5段 + Q·裁灭1-3段 + 永夜将明星超导伤害
            conduct(AnastasyaDamageEnum::Spear1StellarConduct)
                + conduct(AnastasyaDamageEnum::Spear2StellarConduct)
                + conduct(AnastasyaDamageEnum::Spear3StellarConduct)
                + conduct(AnastasyaDamageEnum::Spear4StellarConduct)
                + conduct(AnastasyaDamageEnum::Spear5StellarConduct)
                + conduct(AnastasyaDamageEnum::Slam1StellarConduct)
                + conduct(AnastasyaDamageEnum::Slam2StellarConduct)
                + conduct(AnastasyaDamageEnum::Slam3StellarConduct)
                + conduct(AnastasyaDamageEnum::BurstGloryStellarConduct)
        }
    }
}

impl TargetFunctionMetaTrait for AnastasyaDefaultTargetFunction {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: TargetFunctionMeta = TargetFunctionMeta {
        name: TargetFunctionName::AnastasyaDefault,
        name_locale: locale!(zh_cn: "安娜丝塔夏-默认", en: "Anastasya-Default"),
        description: locale!(
            zh_cn: "默认输出：E·圣佑之枪1-5段 + Q·裁灭1-3段 + 永夜将明星超导/星扩散伤害",
            en: "Default: E Sanctified Lance 1-5 + Q Judgment 1-3 + Everdark Shall Dawn Stellar Conduct/Swirl DMG"
        ),
        tags: "输出,副C,星烁",
        four: TargetFunctionFor::SomeWho(CharacterName::Anastasya),
        image: TargetFunctionMetaImage::Avatar,
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[ItemConfig {
        name: "damage_type",
        title: locale!(zh_cn: "伤害类型", en: "Damage Type"),
        config: ItemConfigType::Option { options: "星超导,星扩散", default: 0 },
    }]);

    fn create(
        _character: &CharacterCommonData,
        _weapon: &WeaponCommonData,
        config: &TargetFunctionConfig,
    ) -> Box<dyn TargetFunction> {
        Box::new(AnastasyaDefaultTargetFunction::new(config))
    }
}
