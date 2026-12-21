use crate::attribute::{Attribute, AttributeCommon, AttributeName};
use crate::character::character_common_data::CharacterCommonData;
use crate::character::character_sub_stat::CharacterSubStatFamily;
use crate::character::macros::{damage_enum, skill_map};
use crate::character::skill_config::CharacterSkillConfig;
use crate::character::traits::{CharacterSkillMap, CharacterSkillMapItem, CharacterTrait};
use crate::character::{CharacterConfig, CharacterName, CharacterStaticData};
use crate::common::i18n::{charged_dmg, hit_n_dmg, locale, plunging_dmg};
use crate::common::item_config_type::{ItemConfig, ItemConfigType};
use crate::common::{ChangeAttribute, Element, SkillType, WeaponType};
use crate::damage::damage_builder::DamageBuilder;
use crate::damage::DamageContext;
use crate::target_functions::target_functions::electro::MityaDefaultTargetFunction;
use crate::target_functions::TargetFunction;
use crate::team::TeamQuantization;
use crate::weapon::weapon_common_data::WeaponCommonData;

pub struct MityaSkillType {
    pub normal_dmg1: [f64; 15],
    pub normal_dmg2: [f64; 15],
    pub normal_dmg3: [f64; 15],
    pub charged_dmg: [f64; 15],
    pub blast_atk: [f64; 15],
    pub blast_em_stellar: [f64; 15],
    pub plunging_dmg: [f64; 15],
    pub plunging_low: [f64; 15],
    pub plunging_high: [f64; 15],
    pub skill_tap: [f64; 15],
    pub skill_hold: [f64; 15],
    pub core_steady_dmg: [f64; 15],
    pub core_steady_beacon_em: [f64; 15],
    pub core_steady_explode_em: [f64; 15],
    pub burst_atk: [f64; 15],
    pub burst_em: [f64; 15],
}

pub const MITYA_SKILL: MityaSkillType = MityaSkillType {
    normal_dmg1: [0.587984, 0.632083, 0.676182, 0.73498, 0.779079, 0.823178, 0.881976, 0.940774, 0.999573, 1.058371, 1.11717, 1.175968, 1.249466, 1.322964, 1.396462],
    normal_dmg2: [0.483008, 0.519234, 0.555459, 0.60376, 0.639986, 0.676211, 0.724512, 0.772813, 0.821114, 0.869414, 0.917715, 0.966016, 1.026392, 1.086768, 1.147144],
    normal_dmg3: [0.690224, 0.741991, 0.793758, 0.86278, 0.914547, 0.966314, 1.035336, 1.104358, 1.173381, 1.242403, 1.311426, 1.380448, 1.466726, 1.553004, 1.639282],
    charged_dmg: [1.3688, 1.47146, 1.57412, 1.711, 1.81366, 1.91632, 2.0532, 2.19008, 2.32696, 2.46384, 2.60072, 2.7376, 2.9087, 3.0798, 3.2509],
    blast_atk: [1.68, 1.806, 1.932, 2.1, 2.226, 2.352, 2.52, 2.688, 2.856, 3.024, 3.192, 3.36, 3.57, 3.78, 3.99],
    blast_em_stellar: [2.24, 2.408, 2.576, 2.8, 2.968, 3.136, 3.36, 3.584, 3.808, 4.032, 4.256, 4.48, 4.76, 5.04, 5.32],
    plunging_dmg: [0.568288, 0.614544, 0.6608, 0.72688, 0.773136, 0.826, 0.898688, 0.971376, 1.044064, 1.12336, 1.202656, 1.281952, 1.361248, 1.440544, 1.51984],
    plunging_low: [1.136335, 1.228828, 1.32132, 1.453452, 1.545944, 1.65165, 1.796995, 1.94234, 2.087686, 2.246244, 2.404802, 2.563361, 2.721919, 2.880478, 3.039036],
    plunging_high: [1.419344, 1.534872, 1.6504, 1.81544, 1.930968, 2.063, 2.244544, 2.426088, 2.607632, 2.80568, 3.003728, 3.201776, 3.399824, 3.597872, 3.79592],
    skill_tap: [0.9072, 0.97524, 1.04328, 1.134, 1.20204, 1.27008, 1.3608, 1.45152, 1.54224, 1.63296, 1.72368, 1.8144, 1.9278, 2.0412, 2.1546],
    skill_hold: [1.296, 1.3932, 1.4904, 1.62, 1.7172, 1.8144, 1.944, 2.0736, 2.2032, 2.3328, 2.4624, 2.592, 2.754, 2.916, 3.078],
    core_steady_dmg: [0.72, 0.774, 0.828, 0.9, 0.954, 1.008, 1.08, 1.152, 1.224, 1.296, 1.368, 1.44, 1.53, 1.62, 1.71],
    core_steady_beacon_em: [0.8, 0.86, 0.92, 1.0, 1.06, 1.12, 1.2, 1.28, 1.36, 1.44, 1.52, 1.6, 1.7, 1.8, 1.9],
    core_steady_explode_em: [0.92, 0.989, 1.058, 1.15, 1.219, 1.288, 1.38, 1.472, 1.564, 1.656, 1.748, 1.84, 1.955, 2.07, 2.185],
    burst_atk: [3.336, 3.5862, 3.8364, 4.17, 4.4202, 4.6704, 5.004, 5.3376, 5.6712, 6.0048, 6.3384, 6.672, 7.089, 7.506, 7.923],
    burst_em: [6.672, 7.1724, 7.6728, 8.34, 8.8404, 9.3408, 10.008, 10.6752, 11.3424, 12.0096, 12.6768, 13.344, 14.178, 15.012, 15.846],
};

damage_enum!(
    MityaDamageEnum
    Normal1
    Normal2
    Normal3
    Charged
    BlastCharged
    BlastStellar
    Plunging
    PlungingLow
    PlungingHigh
    SkillTap
    SkillHold
    CoreSteadyDmg
    CoreSteadyBeaconStellar
    CoreSteadyExplodeStellar
    Burst
    C4Stellar
);

impl MityaDamageEnum {
    pub fn get_skill_type(&self) -> SkillType {
        use MityaDamageEnum::*;
        match *self {
            Normal1 | Normal2 | Normal3 => SkillType::NormalAttack,
            Charged | BlastCharged | BlastStellar => SkillType::ChargedAttack,
            Plunging => SkillType::PlungingAttackInAction,
            PlungingLow | PlungingHigh => SkillType::PlungingAttackOnGround,
            SkillTap | SkillHold | CoreSteadyDmg | CoreSteadyBeaconStellar | CoreSteadyExplodeStellar | C4Stellar => SkillType::ElementalSkill,
            Burst => SkillType::ElementalBurst,
        }
    }

    pub fn get_element(&self) -> Element {
        Element::Electro
    }
}

pub struct MityaEffect {
    pub core_mode: usize,
    pub beacon_stacks: usize,
    pub crit_stacks: usize,
    pub constellation: usize,
    pub has_talent1: bool,
    pub has_talent2: bool,
}

impl<A: Attribute> ChangeAttribute<A> for MityaEffect {
    fn change_attribute(&self, attribute: &mut A) {
        attribute.set_value_by(AttributeName::MityaCoreMode, "米提亚侦测炉心状态", self.core_mode as f64);

        // 星耀祝礼·极密协议：基于米提亚元素精通提升队伍星超导基础伤害，每点 +0.028%，上限 14%。
        // 该效果为星耀祝礼被动，不依赖突破天赋或辉映状态。
        attribute.add_edge1(
            AttributeName::ElementalMastery,
            AttributeName::EnhanceStellarConductBase,
            Box::new(|em, _| (em * 0.00028).min(0.14)),
            Box::new(|grad, em, _| {
                let g = if em * 0.00028 >= 0.14 { 0.0 } else { grad * 0.00028 };
                (g, 0.0)
            }),
            "米提亚天赋：星耀祝礼·极密协议",
        );

        // 基准承压测验（突破 1 解锁）：稳态侦测炉心存在时，每携带一枚递变信标使附近所有角色元素精通提升 30 点。
        if self.has_talent1 && self.core_mode == 1 && self.beacon_stacks > 0 {
            attribute.set_value_by(
                AttributeName::ElementalMastery,
                "米提亚天赋：基准承压测验（稳态炉心）",
                30.0 * self.beacon_stacks as f64,
            );
        }

        // 超限易爆试剂：创造递变信标后 15 秒内，暴击率提升 5%，至多 4 层。
        if self.has_talent2 && self.crit_stacks > 0 {
            attribute.set_value_by(
                AttributeName::CriticalBase,
                "米提亚天赋：超限易爆试剂",
                0.05 * self.crit_stacks.min(4) as f64,
            );
        }

        // 一命：侦测炉心存在期间，当前场上角色暴击伤害提升 40%。
        if self.constellation >= 1 && self.core_mode != 0 {
            attribute.set_value_by(AttributeName::CriticalDamageBase, "米提亚一命：缺位寻踪的观察者", 0.40);
        }

        // 二命：侦测炉心存在期间，极星辉域内敌人雷/冰抗性降低 20%；
        // 稳态：附近所有角色元素精通 +123；过载：当前场上角色元素精通 +234。
        if self.constellation >= 2 && self.core_mode != 0 {
            attribute.set_value_by(AttributeName::ResMinusElectro, "米提亚二命：惰性之外的沉寂物", 0.20);
            attribute.set_value_by(AttributeName::ResMinusCryo, "米提亚二命：惰性之外的沉寂物", 0.20);
            if self.core_mode == 1 {
                attribute.set_value_by(AttributeName::ElementalMastery, "米提亚二命：惰性之外的沉寂物（稳态）", 123.0);
            } else if self.core_mode == 2 {
                attribute.set_value_by(AttributeName::ElementalMastery, "米提亚二命：惰性之外的沉寂物（过载）", 234.0);
            }
        }

        if self.constellation >= 6 {
            // 六命：全队星超导反应伤害擢升 20%。
            attribute.set_value_by(AttributeName::ElevateStellarConduct, "米提亚六命：元素阶跃的理之门", 0.20);
        }
    }
}

pub struct Mitya;

impl CharacterTrait for Mitya {
    const STATIC_DATA: CharacterStaticData = CharacterStaticData {
        name: CharacterName::Mitya,
        internal_name: "Mitya",
        name_locale: locale!(zh_cn: "米提亚", en: "Mitya"),
        element: Element::Electro,
        hp: [906.0, 2349.0, 3126.0, 4677.0, 5229.0, 6016.0, 6751.0, 7547.0, 8098.0, 8901.0, 9453.0, 10264.0, 10816.0, 11633.0, 12460.0],
        atk: [20.48, 53.13, 70.69, 105.78, 118.25, 136.05, 152.69, 170.67, 183.15, 201.3, 213.77, 232.12, 244.6, 263.09, 322.29],
        def: [62.0, 160.0, 213.0, 318.0, 356.0, 409.0, 459.0, 514.0, 551.0, 606.0, 643.0, 698.0, 736.0, 792.0, 848.0],
        sub_stat: CharacterSubStatFamily::CriticalDamage384,
        weapon_type: WeaponType::Catalyst,
        star: 5,
        skill_name1: locale!(zh_cn: "普通攻击·链式反应", en: "Normal Attack: Chain Reaction"),
        skill_name2: locale!(zh_cn: "律定·变量侦测", en: "Principle: Variable Detection"),
        skill_name3: locale!(zh_cn: "解析·递变之理", en: "Analysis: Gradient Theory"),
    };
    type SkillType = MityaSkillType;
    const SKILL: Self::SkillType = MITYA_SKILL;
    type DamageEnumType = MityaDamageEnum;
    type RoleEnum = ();

    #[cfg(not(target_family = "wasm"))]
    const SKILL_MAP: CharacterSkillMap = CharacterSkillMap {
        skill1: skill_map!(
            MityaDamageEnum
            Normal1 hit_n_dmg!(1)
            Normal2 hit_n_dmg!(2)
            Normal3 hit_n_dmg!(3)
            Charged charged_dmg!()
            BlastCharged locale!(zh_cn: "特殊重击「递变聚爆」伤害", en: "Special Charged Attack: Gradient Burst DMG")
            BlastStellar locale!(zh_cn: "递变聚爆·星超导伤害", en: "Gradient Burst Stellar-Conduct DMG")
            Plunging plunging_dmg!(1)
            PlungingLow plunging_dmg!(2)
            PlungingHigh plunging_dmg!(3)
        ),
        skill2: skill_map!(
            MityaDamageEnum
            SkillTap locale!(zh_cn: "短按技能伤害", en: "Tap Skill DMG")
            SkillHold locale!(zh_cn: "长按技能伤害", en: "Hold Skill DMG")
            CoreSteadyDmg locale!(zh_cn: "稳态炉心伤害", en: "Steady Core DMG")
            CoreSteadyBeaconStellar locale!(zh_cn: "稳态炉心消耗信标·星超导伤害", en: "Steady Core Beacon Consumption Stellar-Conduct DMG")
            CoreSteadyExplodeStellar locale!(zh_cn: "稳态炉心引爆·星超导伤害（每枚信标）", en: "Steady Core Detonation Stellar-Conduct DMG (per Beacon)")
            C4Stellar locale!(zh_cn: "四命：每消耗5枚信标·星超导伤害", en: "C4: Per 5 Beacons Consumed Stellar-Conduct DMG")
        ),
        skill3: skill_map!(
            MityaDamageEnum
            Burst locale!(zh_cn: "技能伤害（攻击力 + 元素精通）", en: "Skill DMG (ATK + EM)")
        ),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG_DATA: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "core_mode",
            title: locale!(zh_cn: "侦测炉心状态", en: "Detection Core Mode"),
            config: ItemConfigType::Option { options: "无,稳态,过载", default: 1 },
        },
        ItemConfig {
            name: "beacon_stacks",
            title: locale!(zh_cn: "递变信标数量（0-5，一命前上限4）", en: "Gradient Beacons (0-5, max 4 without C1)"),
            config: ItemConfigType::Int { min: 0, max: 5, default: 3 },
        },
        ItemConfig {
            name: "crit_stacks",
            title: locale!(zh_cn: "超限易爆试剂：暴击率层数（0-4）", en: "Explosive Reagent: CRIT Rate Stacks (0-4)"),
            config: ItemConfigType::Int { min: 0, max: 4, default: 0 },
        },
    ]);

    #[cfg(not(target_family = "wasm"))]
    const CONFIG_SKILL: Option<&'static [ItemConfig]> = None;

    fn damage_internal<D: DamageBuilder>(context: &DamageContext<'_, D::AttributeType>, s: usize, _config: &CharacterSkillConfig, fumo: Option<Element>) -> D::Result {
        let s: MityaDamageEnum = num::FromPrimitive::from_usize(s).unwrap();
        let (s1, s2, s3) = context.character_common_data.get_3_skill();
        let constellation = context.character_common_data.constellation.max(0) as usize;
        let core_mode = context.attribute.get_value(AttributeName::MityaCoreMode).round() as usize;
        use MityaDamageEnum::*;

        let mut builder = D::new();
        match s {
            Normal1 => builder.add_atk_ratio("一段伤害", MITYA_SKILL.normal_dmg1[s1]),
            Normal2 => builder.add_atk_ratio("二段伤害", MITYA_SKILL.normal_dmg2[s1]),
            Normal3 => builder.add_atk_ratio("三段伤害", MITYA_SKILL.normal_dmg3[s1]),
            Charged => builder.add_atk_ratio("重击伤害", MITYA_SKILL.charged_dmg[s1]),
            BlastCharged => builder.add_atk_ratio("递变聚爆伤害", MITYA_SKILL.blast_atk[s1]),
            BlastStellar => {
                builder.add_em_ratio("递变聚爆·星超导伤害", MITYA_SKILL.blast_em_stellar[s1]);
                builder.add_direct_stellarconduct_ratio("递变聚爆·星超导伤害", 1.0);
            }
            Plunging => builder.add_atk_ratio("下坠期间伤害", MITYA_SKILL.plunging_dmg[s1]),
            PlungingLow => builder.add_atk_ratio("低空坠地冲击伤害", MITYA_SKILL.plunging_low[s1]),
            PlungingHigh => builder.add_atk_ratio("高空坠地冲击伤害", MITYA_SKILL.plunging_high[s1]),
            SkillTap => builder.add_atk_ratio("短按技能伤害", MITYA_SKILL.skill_tap[s2]),
            SkillHold => builder.add_atk_ratio("长按技能伤害", MITYA_SKILL.skill_hold[s2]),
            CoreSteadyDmg => builder.add_atk_ratio("稳态炉心伤害", MITYA_SKILL.core_steady_dmg[s2]),
            CoreSteadyBeaconStellar => {
                builder.add_em_ratio("稳态炉心消耗信标·星超导伤害", MITYA_SKILL.core_steady_beacon_em[s2]);
                builder.add_direct_stellarconduct_ratio("稳态炉心消耗信标·星超导伤害", 1.0);
            }
            CoreSteadyExplodeStellar => {
                builder.add_em_ratio("稳态炉心引爆·星超导伤害", MITYA_SKILL.core_steady_explode_em[s2]);
                builder.add_direct_stellarconduct_ratio("稳态炉心引爆·星超导伤害", 1.0);
            }
            C4Stellar => {
                // 四命：每消耗 5 枚递变信标，侦测炉心造成一次相当于米提亚元素精通 300% 的星超导反应伤害。
                builder.add_em_ratio("米提亚四命：衰变相生的同位素", 3.0);
                builder.add_direct_stellarconduct_ratio("米提亚四命：衰变相生的同位素", 1.0);
            }
            Burst => {
                builder.add_atk_ratio("技能伤害（攻击力）", MITYA_SKILL.burst_atk[s3]);
                builder.add_em_ratio("技能伤害（元素精通）", MITYA_SKILL.burst_em[s3]);
            }
        }

        if constellation >= 6 && core_mode == 1 && matches!(s, CoreSteadyDmg | CoreSteadyBeaconStellar | CoreSteadyExplodeStellar | C4Stellar) {
            // 六命：稳态侦测炉心造成原本 115% 的伤害。
            builder.add_extra_independent_multiplier("米提亚六命：元素阶跃的理之门", 0.15);
        }

        builder.damage(
            &context.attribute,
            &context.enemy,
            s.get_element(),
            s.get_skill_type(),
            context.character_common_data.level,
            fumo,
        )
    }

    fn new_effect<A: Attribute>(common_data: &CharacterCommonData, config: &CharacterConfig) -> Option<Box<dyn ChangeAttribute<A>>> {
        let constellation = common_data.constellation.max(0) as usize;
        // 递变信标携带上限：初始 4 枚，一命提升至 5 枚。
        let max_beacons = if constellation >= 1 { 5 } else { 4 };
        let (core_mode, beacon_stacks, crit_stacks) = match config {
            CharacterConfig::Mitya { core_mode, beacon_stacks, crit_stacks } => {
                ((*core_mode).min(2), (*beacon_stacks).min(max_beacons), (*crit_stacks).min(4))
            }
            _ => (1, 3, 0),
        };
        Some(Box::new(MityaEffect {
            core_mode,
            beacon_stacks,
            crit_stacks,
            constellation,
            has_talent1: common_data.has_talent1,
            has_talent2: common_data.has_talent2,
        }))
    }

    fn get_target_function_by_role(_role_index: usize, _team: &TeamQuantization, _c: &CharacterCommonData, _w: &WeaponCommonData) -> Box<dyn TargetFunction> {
        Box::new(MityaDefaultTargetFunction)
    }
}
