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
use crate::target_functions::target_functions::anemo::VesnaStellarSwirlTargetFunction;
use crate::target_functions::TargetFunction;
use crate::team::TeamQuantization;
use crate::weapon::weapon_common_data::WeaponCommonData;

pub struct VesnaSkillType {
    pub normal_dmg1: [f64; 15],
    pub normal_dmg2: [f64; 15],
    pub normal_dmg3: [f64; 15],
    pub normal_dmg4: [f64; 15],
    pub normal_dmg5: [f64; 15],
    pub normal_dmg6: [f64; 15],
    pub charged_dmg: [f64; 15],
    pub plunging_dmg: [f64; 15],
    pub plunging_low: [f64; 15],
    pub plunging_high: [f64; 15],
    pub elemental_skill_dmg: [f64; 15],
    pub sword_dmg1: [f64; 15],
    pub sword_dmg2: [f64; 15],
    pub sword_spirit2_dmg: [f64; 15],
    pub sword_spirit3_dmg: [f64; 15],
    pub sword_spirit3_final_dmg: [f64; 15],
    pub wind_feather_dmg: [f64; 15],
    pub elemental_burst_dmg: [f64; 15],
}

pub const VESNA_SKILL: VesnaSkillType = VesnaSkillType {
    normal_dmg1: [0.4042,0.4371,0.47,0.517,0.5499,0.5875,0.6392,0.6909,0.7426,0.799,0.8554,0.9118,0.9682,1.0246,1.081],
    normal_dmg2: [0.4868,0.5264,0.566,0.6226,0.6622,0.7075,0.7698,0.832,0.8943,0.9622,1.0301,1.098,1.166,1.2339,1.3018],
    normal_dmg3: [0.2808,0.3036,0.3265,0.3592,0.382,0.4081,0.444,0.48,0.5159,0.5551,0.5942,0.6334,0.6726,0.7118,0.751],
    normal_dmg4: [0.5917,0.6398,0.688,0.7568,0.805,0.86,0.9357,1.0114,1.087,1.1696,1.2522,1.3347,1.4173,1.4998,1.5824],
    normal_dmg5: [0.6244,0.6752,0.726,0.7986,0.8494,0.9075,0.9874,1.0672,1.1471,1.2342,1.3213,1.4084,1.4956,1.5827,1.6698],
    normal_dmg6: [0.7224,0.7812,0.84,0.924,0.9828,1.05,1.1424,1.2348,1.3272,1.428,1.5288,1.6296,1.7304,1.8312,1.932],
    charged_dmg: [1.3304,1.4387,1.547,1.7017,1.81,1.9338,2.1039,2.2741,2.4443,2.6299,2.8155,3.0012,3.1868,3.3725,3.5581],
    plunging_dmg: [0.6393,0.6914,0.7434,0.8177,0.8698,0.9293,1.011,1.0928,1.1746,1.2638,1.353,1.4422,1.5314,1.6206,1.7098],
    plunging_low: [1.2784,1.3824,1.4865,1.6351,1.7392,1.8581,2.0216,2.1851,2.3486,2.527,2.7054,2.8838,3.0622,3.2405,3.4189],
    plunging_high: [1.5968,1.7267,1.8567,2.0424,2.1723,2.3209,2.5251,2.7293,2.9336,3.1564,3.3792,3.602,3.8248,4.0476,4.2704],
    elemental_skill_dmg: [0.4,0.43,0.46,0.5,0.53,0.56,0.6,0.64,0.68,0.72,0.76,0.8,0.85,0.9,0.95],
    sword_dmg1: [0.4,0.43,0.46,0.5,0.53,0.56,0.6,0.64,0.68,0.72,0.76,0.8,0.85,0.9,0.95],
    sword_dmg2: [0.6,0.645,0.69,0.75,0.795,0.84,0.9,0.96,1.02,1.08,1.14,1.2,1.275,1.35,1.425],
    sword_spirit2_dmg: [1.12,1.204,1.288,1.4,1.484,1.568,1.68,1.792,1.904,2.016,2.128,2.24,2.38,2.52,2.66],
    sword_spirit3_dmg: [0.448,0.4816,0.5152,0.56,0.5936,0.6272,0.672,0.7168,0.7616,0.8064,0.8512,0.896,0.952,1.008,1.064],
    sword_spirit3_final_dmg: [1.568,1.6856,1.8032,1.96,2.0776,2.1952,2.352,2.5088,2.6656,2.8224,2.9792,3.136,3.332,3.528,3.724],
    wind_feather_dmg: [0.104,0.1118,0.1196,0.13,0.1378,0.1456,0.156,0.1664,0.1768,0.1872,0.1976,0.208,0.221,0.234,0.247],
    elemental_burst_dmg: [2.632,2.8294,3.0268,3.29,3.4874,3.6848,3.948,4.2112,4.4744,4.7376,5.0008,5.264,5.593,5.922,6.251],
};

damage_enum!(
    VesnaDamageEnum
    Normal1
    Normal2
    Normal3_1
    Normal4
    Normal5
    Normal6
    Charged
    Plunging
    PlungingLow
    PlungingHigh
    Skill
    Sword1
    Sword2
    SwordSpirit2
    SwordSpirit3_1
    SwordSpirit3Final
    WindFeather
    Burst
    BurstStellarSwirl
    C6Shift
    C6SpiritSword
    SwordSpirit2StellarSwirl
    SwordSpirit3StellarSwirl
    SwordSpirit3FinalStellarSwirl
);

impl VesnaDamageEnum {
    pub fn get_skill_type(&self) -> SkillType {
        use VesnaDamageEnum::*;
        match self {
            Normal1 | Normal2 | Normal3_1 | Normal4 | Normal5 | Normal6 => SkillType::NormalAttack,
            Charged => SkillType::ChargedAttack,
            Plunging => SkillType::PlungingAttackInAction,
            PlungingLow | PlungingHigh => SkillType::PlungingAttackOnGround,
            Skill | Sword1 | Sword2 | SwordSpirit2 | SwordSpirit3_1
            | SwordSpirit3Final | WindFeather | C6Shift | C6SpiritSword | SwordSpirit2StellarSwirl | SwordSpirit3StellarSwirl | SwordSpirit3FinalStellarSwirl => SkillType::ElementalSkill,
            Burst => SkillType::ElementalBurst,
            BurstStellarSwirl => SkillType::ElementalBurst,
        }
    }

    pub fn get_element(&self, windrider_mode: bool) -> Element {
        use VesnaDamageEnum::*;
        match *self {
            Normal1 | Normal2 | Normal3_1 | Normal4 | Normal5 | Normal6 | Charged | Plunging | PlungingLow | PlungingHigh => {
                if windrider_mode { Element::Anemo } else { Element::Physical }
            }
            _ => Element::Anemo,
        }
    }
}

pub struct VesnaEffect {
    pub windrider_mode: bool,
    pub sword_aura_stacks: usize,
    pub team_cryo_anemo_count: usize,
    pub team_other_count: usize,
    pub constellation: usize,
    pub has_talent1: bool,
    pub has_talent2: bool,
}

impl<A: Attribute> ChangeAttribute<A> for VesnaEffect {
    fn change_attribute(&self, attribute: &mut A) {
        attribute.set_value_by(AttributeName::VesnaWindriderMode, "薇斯纳巡风列装状态", if self.windrider_mode { 1.0 } else { 0.0 });
        attribute.set_value_by(AttributeName::VesnaSwordAuraStacks, "薇斯纳整肃层数", self.sword_aura_stacks as f64);
        if self.has_talent1 {
            attribute.add_edge1(
                AttributeName::ATK,
                AttributeName::EnhanceStellarSwirlBase,
                Box::new(|atk, _| (atk / 100.0 * 0.007).min(0.14)),
                Box::new(|grad, atk, _| {
                    let atk_grad = if atk / 100.0 * 0.007 >= 0.14 { 0.0 } else { grad * 0.007 / 100.0 };
                    (atk_grad, 0.0)
                }),
                "薇斯纳天赋：星耀祝礼·散华序饰",
            );
        }
        if self.has_talent2 {
            let cryo_anemo_count = self.team_cryo_anemo_count.clamp(1, 4);
            let other_count = self.team_other_count.min(4usize.saturating_sub(cryo_anemo_count));
            let multiplier = if self.constellation >= 4 { 3.0 } else { 1.0 };
            if cryo_anemo_count > 0 {
                attribute.add_atk_percentage("薇斯纳天赋：理典·冬之凯风", 0.06 * cryo_anemo_count as f64 * multiplier);
            }
            if other_count > 0 {
                attribute.set_value_by(AttributeName::ElementalMastery, "薇斯纳天赋：理典·冬之凯风", 25.0 * other_count as f64 * multiplier);
            }
        }
        if self.constellation >= 2 && self.has_talent1 && self.sword_aura_stacks >= 6 {
            attribute.add_atk_percentage("薇斯纳二命：迎春的轮舞", 0.40);
        }
        if self.constellation >= 6 {
            attribute.set_value_by(AttributeName::ElevateStellarSwirl, "薇斯纳六命：不移的赤忱", 0.20);
        }
    }
}

pub const VESNA_STATIC_DATA: CharacterStaticData = CharacterStaticData {
    name: CharacterName::Vesna,
    internal_name: "Vesna",
    element: Element::Anemo,
    hp: [1032.0, 2678.0, 3563.0, 5332.0, 5961.0, 6858.0, 7697.0, 8603.0, 9232.0, 10147.0, 10776.0, 11701.0, 12330.0, 13262.0, 14205.0],
    atk: [27.56, 71.48, 95.11, 142.32, 159.1, 183.05, 205.43, 229.63, 246.42, 270.83, 287.62, 312.31, 329.1, 353.98, 433.63],
    def: [56.84, 147.44, 196.17, 293.54, 328.17, 377.56, 423.73, 473.63, 508.26, 558.62, 593.25, 644.17, 678.8, 730.13, 782.02],
    sub_stat: CharacterSubStatFamily::CriticalRate192,
    weapon_type: WeaponType::Sword,
    star: 5,
    skill_name1: locale!(zh_cn: "普通攻击·巡风剑舞", en: "Normal Attack: Windrider Sword Dance"),
    skill_name2: locale!(zh_cn: "操典·制胜有道", en: "Manual of Victory"),
    skill_name3: locale!(zh_cn: "致礼·献予女皇陛下", en: "Tribute to Her Majesty"),
    name_locale: locale!(zh_cn: "薇斯纳", en: "Vesna"),
};

pub struct Vesna;

impl CharacterTrait for Vesna {
    const STATIC_DATA: CharacterStaticData = VESNA_STATIC_DATA;
    type SkillType = VesnaSkillType;
    const SKILL: Self::SkillType = VESNA_SKILL;
    type DamageEnumType = VesnaDamageEnum;
    type RoleEnum = ();

    #[cfg(not(target_family = "wasm"))]
    const SKILL_MAP: CharacterSkillMap = CharacterSkillMap {
        skill1: skill_map!(
            VesnaDamageEnum
            Normal1 hit_n_dmg!(1) Normal2 hit_n_dmg!(2)
            Normal3_1 locale!(zh_cn: "三段伤害 (1/2)", en: "3-Hit DMG (1/2)")
            Normal4 hit_n_dmg!(4) Normal5 hit_n_dmg!(5) Normal6 hit_n_dmg!(6)
            Charged charged_dmg!() Plunging plunging_dmg!(1) PlungingLow plunging_dmg!(2) PlungingHigh plunging_dmg!(3)
        ),
        skill2: skill_map!(
            VesnaDamageEnum
            Skill locale!(zh_cn: "技能伤害", en: "Skill DMG")
            Sword1 locale!(zh_cn: "翔风剑·一阶", en: "Gale Sword: Tier 1")
            Sword2 locale!(zh_cn: "翔风剑·二阶", en: "Gale Sword: Tier 2")
            SwordSpirit2 locale!(zh_cn: "二阶灵剑", en: "Tier 2 Spirit Sword")
            SwordSpirit2StellarSwirl locale!(zh_cn: "二阶灵剑·星扩散", en: "Tier 2 Spirit Sword: Stellar Swirl")
            SwordSpirit3_1 locale!(zh_cn: "三阶灵剑 (1/4)", en: "Tier 3 Spirit Sword (1/4)")
            SwordSpirit3StellarSwirl locale!(zh_cn: "三阶灵剑·星扩散 (1/4)", en: "Tier 3 Spirit Sword: Stellar Swirl (1/4)")
            SwordSpirit3Final locale!(zh_cn: "三阶灵剑最终段", en: "Tier 3 Spirit Sword Final Hit")
            SwordSpirit3FinalStellarSwirl locale!(zh_cn: "三阶灵剑最终段·星扩散", en: "Tier 3 Spirit Sword Final Hit: Stellar Swirl")
            WindFeather locale!(zh_cn: "风翎", en: "Wind Feather")
            C6Shift locale!(zh_cn: "六命：翔风剑·变移", en: "C6: Gale Sword Shift")
            C6SpiritSword locale!(zh_cn: "六命：灵剑额外伤害", en: "C6: Spirit Sword Additional DMG")
        ),
        skill3: skill_map!(
            VesnaDamageEnum
            Burst locale!(zh_cn: "灵剑伤害", en: "Spirit Sword DMG")
            BurstStellarSwirl locale!(zh_cn: "灵剑·星扩散", en: "Spirit Sword: Stellar Swirl")
        ),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG_DATA: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig { name: "windrider_mode", title: locale!(zh_cn: "巡风列装状态", en: "Windrider Mode"), config: ItemConfigType::Bool { default: true } },
        ItemConfig { name: "sword_aura_stacks", title: locale!(zh_cn: "整肃层数", en: "Order Stacks"), config: ItemConfigType::Int { min: 0, max: 6, default: 6 } },
        ItemConfig { name: "team_cryo_anemo_count", title: locale!(zh_cn: "队伍冰/风角色数量", en: "Team Cryo/Anemo Count"), config: ItemConfigType::Int { min: 1, max: 5, default: 4 } },
        ItemConfig { name: "team_other_count", title: locale!(zh_cn: "队伍其他元素角色数量", en: "Team Other Element Count"), config: ItemConfigType::Int { min: 0, max: 4, default: 0 } },
    ]);

    #[cfg(not(target_family = "wasm"))]
    const CONFIG_SKILL: Option<&'static [ItemConfig]> = None;

    fn damage_internal<D: DamageBuilder>(context: &DamageContext<'_, D::AttributeType>, s: usize, _config: &CharacterSkillConfig, fumo: Option<Element>) -> D::Result {
        let s: VesnaDamageEnum = num::FromPrimitive::from_usize(s).unwrap();
        let (s1, s2, s3) = context.character_common_data.get_3_skill();
        let constellation = context.character_common_data.constellation;
        let windrider_mode = context.attribute.get_value(AttributeName::VesnaWindriderMode) > 0.5;
        let sword_aura_stacks = context.attribute.get_value(AttributeName::VesnaSwordAuraStacks).round().clamp(0.0, 6.0) as usize;
        let order_multiplier = 1.0 + 0.10 * sword_aura_stacks as f64;
        let ratio = match s {
            VesnaDamageEnum::Normal1 => VESNA_SKILL.normal_dmg1[s1], VesnaDamageEnum::Normal2 => VESNA_SKILL.normal_dmg2[s1],
            VesnaDamageEnum::Normal3_1 => VESNA_SKILL.normal_dmg3[s1], VesnaDamageEnum::Normal4 => VESNA_SKILL.normal_dmg4[s1],
            VesnaDamageEnum::Normal5 => VESNA_SKILL.normal_dmg5[s1], VesnaDamageEnum::Normal6 => VESNA_SKILL.normal_dmg6[s1],
            VesnaDamageEnum::Charged => VESNA_SKILL.charged_dmg[s1], VesnaDamageEnum::Plunging => VESNA_SKILL.plunging_dmg[s1],
            VesnaDamageEnum::PlungingLow => VESNA_SKILL.plunging_low[s1], VesnaDamageEnum::PlungingHigh => VESNA_SKILL.plunging_high[s1],
            VesnaDamageEnum::Skill => VESNA_SKILL.elemental_skill_dmg[s2], VesnaDamageEnum::Sword1 => VESNA_SKILL.sword_dmg1[s2],
            VesnaDamageEnum::Sword2 => VESNA_SKILL.sword_dmg2[s2],
            VesnaDamageEnum::SwordSpirit2 | VesnaDamageEnum::SwordSpirit2StellarSwirl => VESNA_SKILL.sword_spirit2_dmg[s2] * order_multiplier,
            VesnaDamageEnum::SwordSpirit3_1 | VesnaDamageEnum::SwordSpirit3StellarSwirl => VESNA_SKILL.sword_spirit3_dmg[s2] * order_multiplier,
            VesnaDamageEnum::SwordSpirit3Final | VesnaDamageEnum::SwordSpirit3FinalStellarSwirl => VESNA_SKILL.sword_spirit3_final_dmg[s2] * order_multiplier,
            VesnaDamageEnum::WindFeather => VESNA_SKILL.wind_feather_dmg[s2],
            VesnaDamageEnum::Burst => VESNA_SKILL.elemental_burst_dmg[s3] * order_multiplier,
            VesnaDamageEnum::BurstStellarSwirl => VESNA_SKILL.elemental_burst_dmg[s3] * order_multiplier,
            VesnaDamageEnum::C6Shift => if constellation >= 6 { 1.50 } else { 0.0 },
            VesnaDamageEnum::C6SpiritSword => if constellation >= 6 { 2.00 * order_multiplier } else { 0.0 },
        };
        let mut builder = D::new();
        if constellation >= 1 && windrider_mode && matches!(s,
            VesnaDamageEnum::SwordSpirit2StellarSwirl
                | VesnaDamageEnum::SwordSpirit3StellarSwirl
                | VesnaDamageEnum::SwordSpirit3FinalStellarSwirl
                | VesnaDamageEnum::BurstStellarSwirl
        ) {
            builder.add_extra_enhance_direct_stellarswirl("薇斯纳一命：送冬的华宴", 0.20);
        }
        match s {
            VesnaDamageEnum::SwordSpirit2StellarSwirl
            | VesnaDamageEnum::SwordSpirit3StellarSwirl
            | VesnaDamageEnum::SwordSpirit3FinalStellarSwirl
            | VesnaDamageEnum::BurstStellarSwirl => builder.add_direct_stellarswirl_ratio("星扩散技能倍率", ratio),
            _ => builder.add_atk_ratio("技能倍率", ratio),
        }
        let skill_type = s.get_skill_type();
        let infused_normal_attack = matches!(skill_type, SkillType::NormalAttack | SkillType::ChargedAttack) || skill_type.is_plunging();
        let fumo = if windrider_mode && infused_normal_attack {
            None
        } else {
            fumo
        };
        builder.damage(&context.attribute, &context.enemy, s.get_element(windrider_mode), skill_type, context.character_common_data.level, fumo)
    }

    fn new_effect<A: Attribute>(common_data: &CharacterCommonData, config: &CharacterConfig) -> Option<Box<dyn ChangeAttribute<A>>> {
        let (windrider_mode, sword_aura_stacks, team_cryo_anemo_count, team_other_count) = match config {
            CharacterConfig::Vesna { windrider_mode, sword_aura_stacks, team_cryo_anemo_count, team_other_count } => {
                (*windrider_mode, (*sword_aura_stacks).min(6), (*team_cryo_anemo_count).clamp(1, 4), (*team_other_count).min(3))
            }
            _ => (false, 0, 1, 0),
        };
        Some(Box::new(VesnaEffect {
            windrider_mode,
            sword_aura_stacks,
            team_cryo_anemo_count,
            team_other_count,
            constellation: common_data.constellation.clamp(0, 6) as usize,
            has_talent1: common_data.has_talent1,
            has_talent2: common_data.has_talent2,
        }))
    }

    fn get_target_function_by_role(_role_index: usize, _team: &TeamQuantization, _c: &CharacterCommonData, _w: &WeaponCommonData) -> Box<dyn TargetFunction> {
        Box::new(VesnaStellarSwirlTargetFunction)
    }
}
