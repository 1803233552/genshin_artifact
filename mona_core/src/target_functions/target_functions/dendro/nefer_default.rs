use crate::attribute::{Attribute, AttributeName, AttributeCommon, SimpleAttributeGraph2};
use crate::character::{CharacterName, CharacterStaticData, Character};
use crate::character::character_common_data::CharacterCommonData;
use crate::character::characters::Nefer;
use crate::character::skill_config::CharacterSkillConfig;
use crate::character::traits::CharacterTrait;
use crate::common::i18n::locale;
use crate::common::item_config_type::{ItemConfig, ItemConfigType};
use crate::common::{StatName, WeaponType, Element, SkillType, DamageResult};
use crate::damage::{DamageContext, SimpleDamageBuilder};
use crate::damage::level_coefficient::LEVEL_MULTIPLIER;
use crate::target_functions::{TargetFunction, TargetFunctionConfig, TargetFunctionName};
use crate::target_functions::target_function::TargetFunctionMetaTrait;
use crate::target_functions::target_function_meta::{TargetFunctionFor, TargetFunctionMeta, TargetFunctionMetaImage};
use crate::target_functions::target_function_opt_config::TargetFunctionOptConfig;
use crate::team::TeamQuantization;
use crate::weapon::{weapon_common_data::WeaponCommonData, Weapon};
use crate::artifacts::{Artifact, ArtifactSetName};
use crate::artifacts::effect_config::{ArtifactEffectConfig, ArtifactEffectConfigBuilder};
use crate::enemies::Enemy;

pub struct NeferDefaultTargetFunction {
    pub full_moon: bool,
}

impl TargetFunctionMetaTrait for NeferDefaultTargetFunction {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: TargetFunctionMeta = TargetFunctionMeta {
        name: TargetFunctionName::NeferDefault,
        name_locale: locale!(
            zh_cn: "奈芙尔-密谋者",
            en: "Nefer-Conspirator"
        ),
        description: locale!(
            zh_cn: "总期望伤害：2×弈术·千夜一舞 + 6×幻戏完整循环 + 圣约·真眸幻戏",
            en: "Total DMG: 2×Skill + 6×Illusion Full Combo + Burst"
        ),
        tags: "输出",
        four: TargetFunctionFor::SomeWho(CharacterName::Nefer),
        image: TargetFunctionMetaImage::Avatar
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "full_moon",
            title: locale!(
                zh_cn: "月兆·满辉",
                en: "Full Moon"
            ),
            config: ItemConfigType::Bool { default: true }
        }
    ]);

    fn create(character: &CharacterCommonData, weapon: &WeaponCommonData, config: &TargetFunctionConfig) -> Box<dyn TargetFunction> {
        let full_moon = match *config {
            TargetFunctionConfig::NeferDefault { full_moon } => full_moon,
            _ => true
        };
        
        Box::new(NeferDefaultTargetFunction {
            full_moon
        })
    }
}

impl TargetFunction for NeferDefaultTargetFunction {
    fn get_target_function_opt_config(&self) -> TargetFunctionOptConfig {
        TargetFunctionOptConfig {
            atk_fixed: 0.0,
            atk_percentage: 1.0,
            hp_fixed: 0.0,
            hp_percentage: 0.0,
            def_fixed: 0.0,
            def_percentage: 0.0,
            recharge: 0.3,
            elemental_mastery: 1.5,
            critical: 1.0,
            critical_damage: 1.0,
            healing_bonus: 0.0,
            bonus_electro: 0.0,
            bonus_pyro: 0.0,
            bonus_hydro: 0.0,
            bonus_anemo: 0.0,
            bonus_cryo: 0.0,
            bonus_geo: 0.0,
            bonus_dendro: 1.0,
            bonus_physical: 0.0,
            sand_main_stats: vec![
                StatName::ElementalMastery,
                StatName::ATKPercentage,
            ],
            goblet_main_stats: vec![
                StatName::DendroBonus,
                StatName::ElementalMastery,
            ],
            head_main_stats: vec![
                StatName::CriticalRate,
                StatName::CriticalDamage,
                StatName::ElementalMastery,
            ],
            set_names: Some(vec![
                ArtifactSetName::GildedDreams,
                ArtifactSetName::WanderersTroupe,
                ArtifactSetName::DeepwoodMemories,
                ArtifactSetName::FlowerOfParadiseLost,
            ]),
            very_critical_set_names: None,
            normal_threshold: TargetFunctionOptConfig::DEFAULT_NORMAL_THRESHOLD,
            critical_threshold: TargetFunctionOptConfig::DEFAULT_CRITICAL_THRESHOLD,
            very_critical_threshold: TargetFunctionOptConfig::DEFAULT_VERY_CRITICAL_THRESHOLD,
        }
    }

    fn get_default_artifact_config(&self, team_config: &TeamQuantization) -> ArtifactEffectConfig {
        // 根据 full_moon 设置穹境示现之夜和纺月的夜歌的月兆状态
        // moon_state: 0=无, 1=初辉, 2=满辉
        // moon_reaction_bonus: 默认设置为1（假设队伍中有1种不同的月辉明光效果）
        let moon_state = if self.full_moon { 2 } else { 1 };
        
        ArtifactEffectConfigBuilder::new()
            .realm_mirror_night(moon_state, 1) // 穹境示现之夜：满辉/初辉 + 1层月曜反应增伤
            .spin_moon_serenade(moon_state, 1) // 纺月的夜歌：满辉/初辉 + 1层月曜反应增伤
            .build()
    }

    fn target(&self, attribute: &SimpleAttributeGraph2, character: &Character<SimpleAttributeGraph2>, weapon: &Weapon<SimpleAttributeGraph2>, artifacts: &[&Artifact], enemy: &Enemy) -> f64 {
        let context: DamageContext<'_, SimpleAttributeGraph2> = DamageContext {
            character_common_data: &character.common_data,
            attribute, enemy
        };

        type S = <Nefer as CharacterTrait>::DamageEnumType;
        let config = CharacterSkillConfig::Nefer { veil_stacks: 3.0 };

        // 2×弈术·千夜一舞技能伤害
        let dmg_skill = Nefer::damage_internal::<SimpleDamageBuilder>(&context, S::Skill as usize, &config, None);
        let skill_total = dmg_skill.normal.expectation * 2.0;

        // 幻戏完整循环伤害（自身一段 + 自身二段 + 虚影一段 + 虚影二段 + 虚影三段）
        let dmg_illusion_self1 = Nefer::damage_internal::<SimpleDamageBuilder>(&context, S::IllusionSelf1 as usize, &config, None);
        let dmg_illusion_self2 = Nefer::damage_internal::<SimpleDamageBuilder>(&context, S::IllusionSelf2 as usize, &config, None);
        let dmg_illusion_shadow1 = Nefer::damage_internal::<SimpleDamageBuilder>(&context, S::IllusionShadow1 as usize, &config, None);
        let dmg_illusion_shadow2 = Nefer::damage_internal::<SimpleDamageBuilder>(&context, S::IllusionShadow2 as usize, &config, None);
        let dmg_illusion_shadow3 = Nefer::damage_internal::<SimpleDamageBuilder>(&context, S::IllusionShadow3 as usize, &config, None);

        // 幻戏自身使用普通伤害，幻戏虚影使用直伤月绽放
        let illusion_single_combo = dmg_illusion_self1.normal.expectation +
                                    dmg_illusion_self2.normal.expectation +
                                    dmg_illusion_shadow1.direct_moonbloom.unwrap_or(DamageResult { critical: 0.0, non_critical: 0.0, expectation: 0.0, is_heal: false, is_shield: false }).expectation +
                                    dmg_illusion_shadow2.direct_moonbloom.unwrap_or(DamageResult { critical: 0.0, non_critical: 0.0, expectation: 0.0, is_heal: false, is_shield: false }).expectation +
                                    dmg_illusion_shadow3.direct_moonbloom.unwrap_or(DamageResult { critical: 0.0, non_critical: 0.0, expectation: 0.0, is_heal: false, is_shield: false }).expectation;
        
        let illusion_total = illusion_single_combo * 6.0;

        // 圣约·真眸幻戏伤害（一段 + 二段）
        let dmg_burst1 = Nefer::damage_internal::<SimpleDamageBuilder>(&context, S::Burst1 as usize, &config, None);
        let dmg_burst2 = Nefer::damage_internal::<SimpleDamageBuilder>(&context, S::Burst2 as usize, &config, None);
        let burst_total = dmg_burst1.normal.expectation + dmg_burst2.normal.expectation;

        // 总伤害
        skill_total + illusion_total + burst_total
    }
}
