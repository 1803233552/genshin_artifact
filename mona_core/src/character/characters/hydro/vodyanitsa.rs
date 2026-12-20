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
use crate::target_functions::TargetFunction;
use crate::target_functions::target_functions::hydro::VodyanitsaMaxHPTargetFunction;
use crate::team::TeamQuantization;
use crate::weapon::weapon_common_data::WeaponCommonData;

pub struct VodyanitsaSkillType {
    pub normal1: [f64; 15],
    pub normal2: [f64; 15],
    pub normal3: [f64; 15],
    pub normal4: [f64; 15],
    pub charged: [f64; 15],
    pub plunge: [f64; 15],
    pub plunge_low: [f64; 15],
    pub plunge_high: [f64; 15],

    pub e: [f64; 15],
    pub horn: [f64; 15],
    pub heal: [f64; 15],
    pub heal_flat: [f64; 15],

    pub q: [f64; 15],
    pub q_bonus: [f64; 15],
    pub e_res_minus: [f64; 15],
}

pub const VODYANITSA_SKILL: VodyanitsaSkillType = VodyanitsaSkillType {
    normal1: [0.4338,0.4664,0.4989,0.5423,0.5748,0.6074,0.6508,0.6942,0.7375,0.7809,0.8243,0.8677,0.9219,0.9762,1.0304],
    normal2: [0.4023,0.4325,0.4627,0.5029,0.5331,0.5632,0.6035,0.6437,0.6839,0.7242,0.7644,0.8046,0.8549,0.9052,0.9555],
    normal3: [0.4930,0.5300,0.5670,0.6163,0.6532,0.6902,0.7395,0.7888,0.8381,0.8874,0.9367,0.9860,1.0477,1.1093,1.1709],
    normal4: [0.6556,0.7048,0.7540,0.8195,0.8687,0.9179,0.9834,1.0490,1.1146,1.1801,1.2457,1.3113,1.3932,1.4752,1.5571],
    charged: [1.2376,1.3304,1.4232,1.5470,1.6398,1.7326,1.8564,1.9802,2.1039,2.2277,2.3514,2.4752,2.6299,2.7846,2.9393],
    plunge: [0.5683,0.6145,0.6608,0.7269,0.7731,0.8260,0.8987,0.9714,1.0441,1.1234,1.2027,1.2820,1.3612,1.4405,1.5198],
    plunge_low: [1.1363,1.2288,1.3213,1.4535,1.5459,1.6517,1.7970,1.9423,2.0877,2.2462,2.4048,2.5634,2.7219,2.8805,3.0390],
    plunge_high: [1.4193,1.5349,1.6504,1.8154,1.9310,2.0630,2.2445,2.4261,2.6076,2.8057,3.0037,3.2018,3.3998,3.5979,3.7959],
    e: [0.0327,0.0352,0.0376,0.0409,0.0434,0.0458,0.0491,0.0524,0.0556,0.0589,0.0622,0.0654,0.0695,0.0736,0.0777],
    horn: [0.0327,0.0352,0.0376,0.0409,0.0434,0.0458,0.0491,0.0524,0.0556,0.0589,0.0622,0.0654,0.0695,0.0736,0.0777],
    heal: [0.0280,0.0301,0.0322,0.0350,0.0371,0.0392,0.0420,0.0448,0.0476,0.0504,0.0532,0.0560,0.0595,0.0630,0.0665],
    heal_flat: [269.63,296.60,325.81,357.27,390.98,426.93,465.14,505.59,548.28,593.23,640.42,689.86,741.54,795.48,851.66],
    q: [0.4568,0.4910,0.5253,0.5710,0.6052,0.6395,0.6852,0.7308,0.7765,0.8222,0.8679,0.9135,0.9706,1.0277,1.0848],
    q_bonus: [0.48,0.516,0.552,0.60,0.636,0.672,0.72,0.768,0.816,0.864,0.912,0.96,1.02,1.08,1.14],
    e_res_minus: [0.165,0.18,0.195,0.21,0.225,0.24,0.255,0.27,0.285,0.30,0.318,0.336,0.354,0.372,0.39],
};

damage_enum!(
    VodyanitsaDamageEnum
    Normal1
    Normal2
    Normal3
    Normal4
    Charged
    Plunging
    PlungingLow
    PlungingHigh
    Skill
    Horn
    Heal
    Burst
);
impl VodyanitsaDamageEnum {
    pub fn get_element(&self) -> Element {
        Element::Hydro
    }

    pub fn get_skill_type(&self) -> SkillType {
        use VodyanitsaDamageEnum::*;
        match *self {
            Normal1 | Normal2 | Normal3 | Normal4 => SkillType::NormalAttack,
            Charged => SkillType::ChargedAttack,
            Plunging => SkillType::PlungingAttackInAction,
            PlungingLow | PlungingHigh => SkillType::PlungingAttackOnGround,
            Skill | Horn | Heal => SkillType::ElementalSkill,
            Burst => SkillType::ElementalBurst,
        }
    }
}

pub struct VodyanitsaEffect {
    pub e_active: bool,
    pub e_res_minus: f64,
    pub talent_active: bool,
    pub p2_active: bool,
    pub c1_active: bool,
    pub c2_active: bool,
    pub c2_stellar_swirl_active: bool,
    pub c4_hp_stacks: usize,
    pub c4_low_hp_active: bool,
    pub c6_active: bool,
}

impl<A: Attribute> ChangeAttribute<A> for VodyanitsaEffect {
    fn change_attribute(&self, attribute: &mut A) {
        if self.e_active {
            // 实际效果持续 6 秒；当前 ChangeAttribute 模型只能表示当前生效状态。
            // 抗性降低数值由战技等级决定，在 new_effect 中传入。
            attribute.set_value_by(AttributeName::ResMinusHydro, "沃雅妮莎：遥久之歌", self.e_res_minus);
            attribute.set_value_by(AttributeName::ResMinusCryo, "沃雅妮莎：遥久之歌", self.e_res_minus);
        }
        if self.talent_active {
            // 「十二弦的泪歌」：此处按简化模型忽略领唱/重唱层数、触发者位置和持续时间。
            // 每 1000 点超过 40000 的生命值，提升水/冰伤害 140 点，提升星扩散伤害 260 点。
            attribute.add_edge1(
                AttributeName::HP,
                AttributeName::ExtraDmgHydro,
                Box::new(|hp, _| ((hp - 40000.0).max(0.0) / 1000.0).floor().min(25.0) * 140.0),
                Box::new(|_grad, _, _| (0.0, 0.0)),
                "沃雅妮莎天赋：十二弦的泪歌（水元素）",
            );
            attribute.add_edge1(
                AttributeName::HP,
                AttributeName::ExtraDmgCryo,
                Box::new(|hp, _| ((hp - 40000.0).max(0.0) / 1000.0).floor().min(25.0) * 140.0),
                Box::new(|_grad, _, _| (0.0, 0.0)),
                "沃雅妮莎天赋：十二弦的泪歌（冰元素）",
            );
            attribute.add_edge1(
                AttributeName::HP,
                AttributeName::StellarSwirlExtraFixedDmg,
                Box::new(|hp, _| ((hp - 40000.0).max(0.0) / 1000.0).floor().min(25.0) * 260.0),
                Box::new(|_grad, _, _| (0.0, 0.0)),
                "沃雅妮莎天赋：十二弦的泪歌（星扩散）",
            );
        }
        if self.p2_active {
            // 固有天赋「最后的塑诗者」：流荡风旋相关效果中的风元素抗性降低。
            // 风旋的创建/引爆事件和 6 秒持续时间需要事件系统支持，这里只保留可表达的抗性状态。
            attribute.set_value_by(AttributeName::ResMinusAnemo, "沃雅妮莎天赋：最后的塑诗者", 0.35);
        }
        if self.c1_active {
            attribute.add_edge1(
                AttributeName::HP,
                AttributeName::ATKFixed,
                Box::new(|hp, _| hp * 0.008),
                Box::new(|grad, _, _| (grad * 0.008, 0.0)),
                "沃雅妮莎一命：聚光灯下的水华",
            );
        }
        if self.c2_active {
            if self.c2_stellar_swirl_active {
                attribute.set_value_by(
                    AttributeName::CriticalDamageStellarSwirl,
                    "沃雅妮莎二命：黑与白的双音",
                    0.60,
                );
            } else {
                attribute.set_value_by(AttributeName::CriticalDamageHydro, "沃雅妮莎二命：黑与白的双音", 0.50);
                attribute.set_value_by(AttributeName::CriticalDamageCryo, "沃雅妮莎二命：黑与白的双音", 0.50);
            }
        }
        if self.c4_hp_stacks > 0 {
            attribute.add_hp_percentage(
                "沃雅妮莎四命：柔波摇漾的低诉",
                0.20 * self.c4_hp_stacks.min(3) as f64,
            );
        }
        if self.c4_low_hp_active {
            attribute.set_value_by(
                AttributeName::HealingBonus,
                "沃雅妮莎四命：柔波摇漾的低诉",
                0.50,
            );
        }
        if self.c6_active {
            attribute.set_value_by(AttributeName::BonusHydro, "沃雅妮莎六命：永不落幕的盛歌", 0.60);
            attribute.set_value_by(AttributeName::BonusCryo, "沃雅妮莎六命：永不落幕的盛歌", 0.60);
            attribute.set_value_by(AttributeName::ElevateStellarSwirl, "沃雅妮莎六命：永不落幕的盛歌", 0.25);
        }
    }
}

pub const VODYANITSA_STATIC_DATA: CharacterStaticData = CharacterStaticData {
    name: CharacterName::Vodyanitsa,
    internal_name: "Vodyanitsa",
    element: Element::Hydro,
    hp: [1154.0, 2992.0, 3981.0, 5957.0, 6660.0, 7662.0, 8599.0, 9612.0, 10315.0, 11337.0, 12040.0, 13073.0, 13776.0, 14818.0, 15871.0],
    atk: [8.38, 21.74, 28.92, 43.27, 48.38, 55.66, 62.46, 69.82, 74.92, 82.35, 87.45, 94.96, 100.06, 107.63, 131.85],
    def: [37.69, 97.78, 130.09, 194.66, 217.63, 250.38, 281.0, 314.09, 337.06, 370.45, 393.42, 427.19, 450.15, 484.19, 518.6],
    sub_stat: CharacterSubStatFamily::HP288,
    weapon_type: WeaponType::Catalyst,
    star: 5,
    skill_name1: locale!(
        zh_cn: "普通攻击·水色咏叹",
        en: "Normal Attack: Aquatic Aria",
    ),
    skill_name2: locale!(
        zh_cn: "宣叙·晨声纷流",
        en: "Recitative: Flowing Morning Voice",
    ),
    skill_name3: locale!(
        zh_cn: "终奏·伴尔沉沦",
        en: "Finale: With You into the Deep",
    ),
    name_locale: locale!(
        zh_cn: "沃雅妮莎",
        en: "Vodyanitsa",
    ),
};

pub struct Vodyanitsa;

impl CharacterTrait for Vodyanitsa {
    const STATIC_DATA: CharacterStaticData = VODYANITSA_STATIC_DATA;
    type SkillType = VodyanitsaSkillType;
    const SKILL: Self::SkillType = VODYANITSA_SKILL;
    type DamageEnumType = VodyanitsaDamageEnum;
    type RoleEnum = ();

    #[cfg(not(target_family = "wasm"))]
    const SKILL_MAP: CharacterSkillMap = CharacterSkillMap {
        skill1: skill_map!(
            VodyanitsaDamageEnum
            Normal1 hit_n_dmg!(1)
            Normal2 hit_n_dmg!(2)
            Normal3 hit_n_dmg!(3)
            Normal4 hit_n_dmg!(4)
            Charged charged_dmg!()
            Plunging plunging_dmg!(1)
            PlungingLow plunging_dmg!(2)
            PlungingHigh plunging_dmg!(3)
        ),
        skill2: skill_map!(
            VodyanitsaDamageEnum
            Skill locale!(zh_cn: "技能伤害", en: "Skill DMG")
            Horn locale!(zh_cn: "唤春角笛伤害", en: "Springhorn DMG")
            Heal locale!(zh_cn: "遥久之歌治疗量", en: "Healing")
        ),
        skill3: skill_map!(
            VodyanitsaDamageEnum
            Burst locale!(zh_cn: "终奏伤害", en: "Finale DMG")
        ),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG_DATA: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "e_active",
            title: locale!(zh_cn: "遥久之歌状态", en: "Song of Long Ago"),
            config: ItemConfigType::Bool { default: true },
        },
        ItemConfig {
            name: "talent_active",
            title: locale!(zh_cn: "天赋：十二弦的泪歌", en: "Talent: Song of Twelve Strings"),
            config: ItemConfigType::Bool { default: true },
        },
        ItemConfig {
            name: "p2_active",
            title: locale!(zh_cn: "天赋：最后的塑诗者", en: "Talent: The Final Poet"),
            config: ItemConfigType::Bool { default: true },
        },
        ItemConfig {
            name: "c1_active",
            title: locale!(zh_cn: "一命：治疗后的生命值转攻击力", en: "C1: HP to ATK after healing"),
            config: ItemConfigType::Bool { default: true },
        },
        ItemConfig {
            name: "c2_active",
            title: locale!(zh_cn: "二命：黑与白的双音", en: "C2: Black and White Duet"),
            config: ItemConfigType::Bool { default: true },
        },
        ItemConfig {
            name: "c2_stellar_swirl_active",
            title: locale!(zh_cn: "二命：存在流荡风旋或引爆后5秒内", en: "C2: Stellar Swirl Active"),
            config: ItemConfigType::Bool { default: true },
        },
        ItemConfig {
            name: "c4_hp_stacks",
            title: locale!(zh_cn: "四命：生命值提升层数", en: "C4: Max HP stacks"),
            config: ItemConfigType::Int { min: 0, max: 3, default: 3 },
        },
        ItemConfig {
            name: "c4_low_hp_active",
            title: locale!(zh_cn: "四命：受治疗角色生命值低于40%", en: "C4: Target HP below 40%"),
            config: ItemConfigType::Bool { default: true },
        },
        ItemConfig {
            name: "c6_active",
            title: locale!(zh_cn: "六命：永不落幕的盛歌", en: "C6: Never-Ending Song"),
            config: ItemConfigType::Bool { default: true },
        },
    ]);

    #[cfg(not(target_family = "wasm"))]
    const CONFIG_SKILL: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "e_active",
            title: locale!(zh_cn: "处于遥久之歌状态", en: "In Song of Ages Past State"),
            config: ItemConfigType::Bool { default: true },
        },
    ]);

    fn damage_internal<D: DamageBuilder>(
        context: &DamageContext<'_, D::AttributeType>,
        s: usize,
        config: &CharacterSkillConfig,
        fumo: Option<Element>,
    ) -> D::Result {
        let s: VodyanitsaDamageEnum = num::FromPrimitive::from_usize(s).unwrap();
        let (s1, s2, s3) = context.character_common_data.get_3_skill();
        let mut b = D::new();
        match s {
            VodyanitsaDamageEnum::Normal1 => b.add_atk_ratio("一段伤害", Self::SKILL.normal1[s1]),
            VodyanitsaDamageEnum::Normal2 => b.add_atk_ratio("二段伤害", Self::SKILL.normal2[s1]),
            VodyanitsaDamageEnum::Normal3 => b.add_atk_ratio("三段伤害", Self::SKILL.normal3[s1]),
            VodyanitsaDamageEnum::Normal4 => b.add_atk_ratio("四段伤害", Self::SKILL.normal4[s1]),
            VodyanitsaDamageEnum::Charged => b.add_atk_ratio("重击伤害", Self::SKILL.charged[s1]),
            VodyanitsaDamageEnum::Plunging => b.add_atk_ratio("下坠期间伤害", Self::SKILL.plunge[s1]),
            VodyanitsaDamageEnum::PlungingLow => b.add_atk_ratio("低空坠地冲击伤害", Self::SKILL.plunge_low[s1]),
            VodyanitsaDamageEnum::PlungingHigh => b.add_atk_ratio("高空坠地冲击伤害", Self::SKILL.plunge_high[s1]),
            VodyanitsaDamageEnum::Skill => b.add_hp_ratio("技能伤害", Self::SKILL.e[s2]),
            VodyanitsaDamageEnum::Horn => b.add_hp_ratio("唤春角笛伤害", Self::SKILL.horn[s2]),
            VodyanitsaDamageEnum::Heal => {
                b.add_hp_ratio("治疗倍率", Self::SKILL.heal[s2]);
                b.add_extra_damage("基础治疗量", Self::SKILL.heal_flat[s2]);
                return b.heal(&context.attribute);
            }
            VodyanitsaDamageEnum::Burst => {
                b.add_hp_ratio("终奏伤害", Self::SKILL.q[s3]);
                let e_active = match config {
                    CharacterSkillConfig::Vodyanitsa { e_active } => *e_active,
                    _ => true,
                };
                if e_active {
                    b.add_extra_independent_multiplier("遥久之歌伤害加成", Self::SKILL.q_bonus[s3]);
                }
            }
        }
        b.damage(
            &context.attribute,
            &context.enemy,
            s.get_element(),
            s.get_skill_type(),
            context.character_common_data.level,
            fumo,
        )
    }
    fn new_effect<A: Attribute>(
        common_data: &CharacterCommonData,
        config: &CharacterConfig,
    ) -> Option<Box<dyn ChangeAttribute<A>>> {
        let (e_active, talent_active, p2_active, c1_active, c2_active, c2_stellar_swirl_active, c4_hp_stacks, c4_low_hp_active, c6_active) = match config {
            CharacterConfig::Vodyanitsa {
                e_active,
            talent_active,
                p2_active,
                c1_active,
                c2_active,
                c2_stellar_swirl_active,
                c4_hp_stacks,
                c4_low_hp_active,
                c6_active,
            } => (*e_active, *talent_active, *p2_active, *c1_active, *c2_active, *c2_stellar_swirl_active, *c4_hp_stacks, *c4_low_hp_active, *c6_active),
            _ => (true, true, false, false, false, false, 0, false, false),
        };
        let (_, skill_level, _) = common_data.get_3_skill();
        Some(Box::new(VodyanitsaEffect {
            e_active,
            e_res_minus: VODYANITSA_SKILL.e_res_minus[skill_level],
            talent_active,
            p2_active,
            c1_active: c1_active && common_data.constellation >= 1,
            c2_active: c2_active && common_data.constellation >= 2,
            c2_stellar_swirl_active,
            c4_hp_stacks: if common_data.constellation >= 4 { c4_hp_stacks } else { 0 },
            c4_low_hp_active: c4_low_hp_active && common_data.constellation >= 4,
            c6_active: c6_active && common_data.constellation >= 6,
        }))
    }
    fn get_target_function_by_role(
        _role_index: usize,
        _team: &TeamQuantization,
        _c: &CharacterCommonData,
        _w: &WeaponCommonData,
    ) -> Box<dyn TargetFunction> {
        Box::new(VodyanitsaMaxHPTargetFunction)
    }
}
