use crate::artifacts::Artifact;
use crate::artifacts::effect_config::{ArtifactEffectConfig, ArtifactEffectConfigBuilder};
use crate::attribute::{Attribute, AttributeName, SimpleAttributeGraph2};
use crate::character::{Character, CharacterName};
use crate::character::character_common_data::CharacterCommonData;
use crate::character::characters::pyro::nicole::NICOLE_SKILL;
use crate::common::{Element, StatName};
use crate::common::i18n::locale;
use crate::common::item_config_type::{ItemConfig, ItemConfigType};
use crate::enemies::Enemy;
use crate::target_functions::target_function::TargetFunctionMetaTrait;
use crate::target_functions::target_function_meta::{TargetFunctionFor, TargetFunctionMeta, TargetFunctionMetaImage};
use crate::target_functions::target_function_opt_config::TargetFunctionOptConfig;
use crate::target_functions::{TargetFunction, TargetFunctionConfig, TargetFunctionName};
use crate::team::TeamQuantization;
use crate::weapon::Weapon;
use crate::weapon::weapon_common_data::WeaponCommonData;

pub struct NicoleDefaultTargetFunction {
    /// 充能软需求（内部 rate，例如 1.6 = 160%）
    pub recharge_demand: f64,
    /// 场上接受赐福角色的攻击力（不含尼可 buff）
    pub field_atk: f64,
    /// 场上角色暴击率（内部 rate，0~1）
    pub field_crit: f64,
    /// 场上角色暴击伤害（内部 rate）
    pub field_crit_dmg: f64,
    /// 场上角色元素伤害加成（内部 rate）
    pub field_bonus: f64,
    /// 敌人额外减防比例（内部 rate）
    pub enemy_def_minus: f64,
    /// 场上角色穿防比例（内部 rate）
    pub enemy_def_pen: f64,
    /// 敌人额外减抗值（内部 rate）
    pub enemy_res_minus: f64,
}

impl NicoleDefaultTargetFunction {
    pub fn new(config: &TargetFunctionConfig) -> Self {
        match *config {
            TargetFunctionConfig::NicoleDefault {
                recharge_demand,
                field_atk,
                field_crit,
                field_crit_dmg,
                field_bonus,
                enemy_def_minus,
                enemy_def_pen,
                enemy_res_minus,
            } => Self {
                recharge_demand: recharge_demand / 100.0,
                field_atk,
                field_crit: field_crit / 100.0,
                field_crit_dmg: field_crit_dmg / 100.0,
                field_bonus: field_bonus / 100.0,
                enemy_def_minus: enemy_def_minus / 100.0,
                enemy_def_pen: enemy_def_pen / 100.0,
                enemy_res_minus: enemy_res_minus / 100.0,
            },
            _ => Self {
                recharge_demand: 1.6,
                field_atk: 2800.0,
                field_crit: 0.8,
                field_crit_dmg: 2.2,
                field_bonus: 0.5,
                enemy_def_minus: 0.0,
                enemy_def_pen: 0.0,
                enemy_res_minus: 0.0,
            },
        }
    }
}

impl TargetFunctionMetaTrait for NicoleDefaultTargetFunction {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: TargetFunctionMeta = TargetFunctionMeta {
        name: TargetFunctionName::NicoleDefault,
        name_locale: locale!(
            zh_cn: "尼可-奥迹造影",
            en: "Nicole-Mystery Image"
        ),
        description: locale!(
            zh_cn: "最大化奥迹造影协同攻击伤害。场上角色攻击力（不含尼可 buff）+ 尼可提供的 ATK buff（虚己之赐+圣祝+C2）自动叠加；暴击/爆伤/增伤使用「场上角色面板」，防御/抗性使用敌人原本设置加上场上角色穿防减抗；尼可自动加成：秘仪 +300% 尼可ATK、C2 火抗 -25%、C6 防穿 40%。",
            en: "Maximize Mystery Image co-op damage. On-field ally ATK (excluding Nicole buffs) plus Nicole's ATK buffs (Divine Blessing + Ascended Blessing + C2 +300) auto-combined; Crit/CritDMG/Bonus from configured ally panel; enemy DEF/RES use enemy settings plus configured ally def-pen/res-minus; Nicole auto buffs: Arcane Rite +300% Nicole ATK, C2 Pyro RES -25%, C6 40% DEF ignore."
        ),
        tags: "辅助,输出",
        four: TargetFunctionFor::SomeWho(CharacterName::Nicole),
        image: TargetFunctionMetaImage::Avatar,
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "recharge_demand",
            title: ItemConfig::DEFAULT_RECHARGE_TITLE,
            config: ItemConfigType::Float { min: 100.0, max: 300.0, default: 160.0 },
        },
        ItemConfig {
            name: "field_atk",
            title: locale!(
                zh_cn: "场上角色攻击力（不含尼可 buff）",
                en: "On-field Ally ATK (excluding Nicole buffs)"
            ),
            config: ItemConfigType::Float { min: 0.0, max: 10000.0, default: 2800.0 },
        },
        ItemConfig {
            name: "field_crit",
            title: locale!(
                zh_cn: "场上角色暴击率（%）",
                en: "On-field Ally Crit Rate (%)"
            ),
            config: ItemConfigType::Float { min: 0.0, max: 100.0, default: 80.0 },
        },
        ItemConfig {
            name: "field_crit_dmg",
            title: locale!(
                zh_cn: "场上角色暴击伤害（%）",
                en: "On-field Ally Crit DMG (%)"
            ),
            config: ItemConfigType::Float { min: 0.0, max: 500.0, default: 220.0 },
        },
        ItemConfig {
            name: "field_bonus",
            title: locale!(
                zh_cn: "场上角色元素伤害加成（%）",
                en: "On-field Ally DMG Bonus (%)"
            ),
            config: ItemConfigType::Float { min: 0.0, max: 500.0, default: 50.0 },
        },
        ItemConfig {
            name: "enemy_def_minus",
            title: locale!(
                zh_cn: "敌人额外减防比例（%）",
                en: "Extra Enemy DEF Reduction (%)"
            ),
            config: ItemConfigType::Float { min: 0.0, max: 100.0, default: 0.0 },
        },
        ItemConfig {
            name: "enemy_def_pen",
            title: locale!(
                zh_cn: "场上角色穿防比例（%）",
                en: "On-field Ally DEF Ignore (%)"
            ),
            config: ItemConfigType::Float { min: 0.0, max: 100.0, default: 0.0 },
        },
        ItemConfig {
            name: "enemy_res_minus",
            title: locale!(
                zh_cn: "敌人额外减抗值（%）",
                en: "Extra Enemy RES Reduction (%)"
            ),
            config: ItemConfigType::Float { min: 0.0, max: 100.0, default: 0.0 },
        },
    ]);

    fn create(_character: &CharacterCommonData, _weapon: &WeaponCommonData, config: &TargetFunctionConfig) -> Box<dyn TargetFunction> {
        Box::new(NicoleDefaultTargetFunction::new(config))
    }
}

impl TargetFunction for NicoleDefaultTargetFunction {
    fn get_target_function_opt_config(&self) -> TargetFunctionOptConfig {
        TargetFunctionOptConfig {
            atk_fixed: 0.1,
            atk_percentage: 1.0,
            hp_fixed: 0.0,
            hp_percentage: 0.0,
            def_fixed: 0.0,
            def_percentage: 0.0,
            recharge: 0.8,
            elemental_mastery: 0.0,
            critical: 0.0,
            critical_damage: 0.0,
            healing_bonus: 0.0,
            bonus_electro: 0.0,
            bonus_pyro: 0.0,
            bonus_hydro: 0.0,
            bonus_anemo: 0.0,
            bonus_cryo: 0.0,
            bonus_geo: 0.0,
            bonus_dendro: 0.0,
            bonus_physical: 0.0,
            sand_main_stats: vec![
                StatName::ATKPercentage,
                StatName::Recharge,
            ],
            goblet_main_stats: vec![
                StatName::ATKPercentage,
            ],
            head_main_stats: vec![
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

    fn target(
        &self,
        attribute: &SimpleAttributeGraph2,
        character: &Character<SimpleAttributeGraph2>,
        _weapon: &Weapon<SimpleAttributeGraph2>,
        _artifacts: &[&Artifact],
        enemy: &Enemy,
    ) -> f64 {
        // ───── 「奥迹造影」目标函数 ─────
        //
        // 奥迹造影 = 尼可Q召唤物，伤害归属"接受赐福"的场上角色：
        //   * 攻击力 = 场上角色ATK（不含尼可 buff） + 尼可提供的全部 ATK buff（虚己之赐+圣祝+C2）
        //   * 暴击 / 爆伤 / 火伤 = 场上角色面板（手动填写）
        //   * 防御 / 抗性 = 敌人原本设置 + 场上角色穿防减抗 + 尼可的 C2/C6
        //   * 秘仪：奥迹造影伤害 +300% 尼可ATK
        //
        // 「尼可侧 buff」通过 attribute 自动反映：
        //   * ATKFromSecondaryConversion = 虚己之赐 buff + 圣祝 +300 + C2 +300
        //   * ResMinusPyro 含 C2 火抗 -25%
        //   * USER2 bit0 = 秘仪开关, bit1 = C6 防穿开关

        let nicole_atk = attribute.get_value(AttributeName::ATK);
        let nicole_atk_buff = attribute.get_value(AttributeName::ATKFromSecondaryConversion);

        let field_total_atk = self.field_atk + nicole_atk_buff;

        let q_idx = (character.common_data.skill3 as usize).min(14);
        let summon_ratio = NICOLE_SKILL.q_summon_dmg[q_idx];

        let user2 = attribute.get_value(AttributeName::USER2).round() as i32;
        let magus_arcane_on = (user2 & 1) != 0;
        let c6_def_ignore_on = (user2 & 2) != 0;
        let cons = character.common_data.constellation;

        let mut base = field_total_atk * summon_ratio;
        if magus_arcane_on {
            base += 3.0 * nicole_atk;
        }

        let crit = self.field_crit.clamp(0.0, 1.0);
        let crit_dmg = self.field_crit_dmg.max(0.0);
        let crit_mult = 1.0 + crit * crit_dmg;

        let bonus_mult = 1.0 + self.field_bonus.max(0.0);

        let def_pen_extra = if c6_def_ignore_on && cons >= 6 { 0.40 } else { 0.0 };
        let def_pen_total = (self.enemy_def_pen + def_pen_extra).clamp(0.0, 1.0);
        let def_minus_total = self.enemy_def_minus.clamp(0.0, 1.0);
        let def_factor = enemy.get_defensive_ratio(90, def_minus_total, def_pen_total);

        let nicole_res_minus = attribute.get_value(AttributeName::ResMinusPyro);
        let res_minus_total = self.enemy_res_minus + nicole_res_minus;
        let res_factor = enemy.get_resistance_ratio(Element::Pyro, res_minus_total);

        let recharge = attribute.get_value(AttributeName::Recharge);
        let recharge_eff = recharge.min(self.recharge_demand);

        base * crit_mult * bonus_mult * def_factor * res_factor * recharge_eff
    }
}
