use crate::attribute::{Attribute, AttributeName, AttributeCommon};
use crate::character::{CharacterConfig, CharacterName, CharacterStaticData};
use crate::character::character_common_data::CharacterCommonData;
use crate::character::character_sub_stat::CharacterSubStatFamily;
use crate::character::macros::{damage_enum};
use crate::character::skill_config::CharacterSkillConfig;
use crate::character::traits::{CharacterSkillMap, CharacterSkillMapItem, CharacterTrait};
use crate::common::{ChangeAttribute, Element, SkillType, WeaponType, StatName};
use crate::common::i18n::locale;
use crate::common::item_config_type::{ItemConfig, ItemConfigType};
use crate::damage::damage_builder::DamageBuilder;
use crate::damage::DamageContext;
use crate::target_functions::TargetFunction;
use crate::team::TeamQuantization;
use crate::weapon::weapon_common_data::WeaponCommonData;

pub struct ZibaiSkillType {
    pub normal_dmg1: [f64; 15],
    pub normal_dmg2: [f64; 15],
    pub normal_dmg3: [f64; 15],
    pub normal_dmg4: [f64; 15],
    pub charged_dmg: [f64; 15],
    pub plunging_dmg: [f64; 15],
    pub plunging_low: [f64; 15],
    pub plunging_high: [f64; 15],

    // Moon Turning Interval (E)
    pub interval_normal1: [f64; 15],
    pub interval_normal2: [f64; 15],
    pub interval_normal3: [f64; 15],
    pub interval_normal4: [f64; 15],
    pub interval_charged: [f64; 15],
    pub interval_extra: [f64; 15],
    pub kick_dmg1: [f64; 15],
    pub kick_dmg2: [f64; 15],

    // Burst (Q)
    pub q_dmg1: [f64; 15],
    pub q_dmg2: [f64; 15],
}

pub const ZIBAI_SKILL: ZibaiSkillType = ZibaiSkillType {
    normal_dmg1: [0.5055, 0.5467, 0.5878, 0.6466, 0.6878, 0.7348, 0.7995, 0.8641, 0.9288, 0.9993, 1.0699, 1.1404, 1.2110, 1.2815, 1.3520],
    normal_dmg2: [0.4655, 0.5034, 0.5413, 0.5954, 0.6333, 0.6766, 0.7362, 0.7957, 0.8553, 0.9202, 0.9852, 1.0501, 1.1151, 1.1801, 1.2450],
    normal_dmg3: [0.3089, 0.3340, 0.3592, 0.3951, 0.4202, 0.4490, 0.4885, 0.5280, 0.5675, 0.6106, 0.6537, 0.6968, 0.7399, 0.7830, 0.8261],
    normal_dmg4: [0.7790, 0.8424, 0.9058, 0.9963, 1.0597, 1.1322, 1.2318, 1.3315, 1.4311, 1.5398, 1.6485, 1.7572, 1.8659, 1.9746, 2.0832],
    charged_dmg: [0.7366, 0.7965, 0.8565, 0.9422, 1.0021, 1.0706, 1.1648, 1.2591, 1.3533, 1.4561, 1.5588, 1.6616, 1.7644, 1.8672, 1.9700],
    plunging_dmg: [0.6393, 0.6914, 0.7434, 0.8177, 0.8698, 0.9293, 1.0110, 1.0928, 1.1746, 1.2638, 1.3530, 1.4422, 1.5314, 1.6206, 1.7098],
    plunging_low: [1.2784, 1.3824, 1.4865, 1.6351, 1.7392, 1.8581, 2.0216, 2.1851, 2.3486, 2.5270, 2.7054, 2.8838, 3.0622, 3.2405, 3.4189],
    plunging_high: [1.5968, 1.7267, 1.8567, 2.0424, 2.1723, 2.3209, 2.5251, 2.7293, 2.9336, 3.1564, 3.3792, 3.6020, 3.8248, 4.0476, 4.2704],

    interval_normal1: [0.5658, 0.6082, 0.6507, 0.7072, 0.7497, 0.7921, 0.8487, 0.9053, 0.9618, 1.0184, 1.0750, 1.1316, 1.2023, 1.2730, 1.3438],
    interval_normal2: [0.5210, 0.5601, 0.5992, 0.6513, 0.6903, 0.7294, 0.7815, 0.8336, 0.8857, 0.9378, 0.9899, 1.0420, 1.1071, 1.1723, 1.2374],
    interval_normal3: [0.3457, 0.3716, 0.3975, 0.4321, 0.4580, 0.4840, 0.5185, 0.5531, 0.5877, 0.6222, 0.6568, 0.6914, 0.7346, 0.7778, 0.8210],
    interval_normal4: [0.8718, 0.9372, 1.0026, 1.0897, 1.1551, 1.2205, 1.3077, 1.3949, 1.4820, 1.5692, 1.6564, 1.7436, 1.8525, 1.9615, 2.0705],
    interval_charged: [0.6595, 0.7090, 0.7584, 0.8244, 0.8738, 0.9233, 0.9893, 1.0552, 1.1212, 1.1871, 1.2531, 1.3190, 1.4014, 1.4839, 1.5663],
    interval_extra: [0.2946, 0.3167, 0.3387, 0.3682, 0.3903, 0.4124, 0.4418, 0.4713, 0.5008, 0.5302, 0.5597, 0.5891, 0.6259, 0.6628, 0.6996],
    kick_dmg1: [1.7253, 1.8547, 1.9841, 2.1566, 2.2860, 2.4154, 2.5879, 2.7604, 2.9330, 3.1055, 3.2780, 3.4506, 3.6662, 3.8819, 4.0975],
    kick_dmg2: [1.4097, 1.5154, 1.6211, 1.7621, 1.8678, 1.9736, 2.1145, 2.2555, 2.3965, 2.5374, 2.6784, 2.8194, 2.9956, 3.1718, 3.3480],

    q_dmg1: [1.2696, 1.3648, 1.4600, 1.5870, 1.6822, 1.7774, 1.9044, 2.0314, 2.1583, 2.2853, 2.4122, 2.5392, 2.6979, 2.8566, 3.0153],
    q_dmg2: [1.7774, 1.9107, 2.0441, 2.2218, 2.3551, 2.4884, 2.6662, 2.8439, 3.0216, 3.1994, 3.3771, 3.5549, 3.7771, 3.9992, 4.2214],
};

damage_enum!(ZibaiDamageEnum
    Normal1
    Normal2
    Normal3
    Normal4
    Charged
    Plunging
    PlungingLow
    PlungingHigh
    IntervalNormal1
    IntervalNormal2
    IntervalNormal3
    IntervalNormal4
    IntervalCharged
    IntervalExtra
    Kick1
    Kick2
    QDmg1
    QDmg2
);

impl ZibaiDamageEnum {
    pub fn get_skill_type(&self) -> SkillType {
        use ZibaiDamageEnum::*;
        match self {
            Normal1 | Normal2 | Normal3 | Normal4 | IntervalNormal1 | IntervalNormal2 | IntervalNormal3 | IntervalNormal4 => SkillType::NormalAttack,
            Charged | IntervalCharged => SkillType::ChargedAttack,
            Plunging => SkillType::PlungingAttackInAction,
            PlungingLow | PlungingHigh => SkillType::PlungingAttackOnGround,
            IntervalExtra | Kick1 | Kick2 => SkillType::ElementalSkill,
            QDmg1 | QDmg2 => SkillType::ElementalBurst,
        }
    }

    pub fn get_element(&self) -> Element {
        use ZibaiDamageEnum::*;
        match self {
            Normal1 | Normal2 | Normal3 | Normal4 | Charged | Plunging | PlungingLow | PlungingHigh => Element::Physical,
            _ => Element::Geo
        }
    }
}

pub const ZIBAI_STATIC_DATA: CharacterStaticData = CharacterStaticData {
    name: CharacterName::Zibai,
    internal_name: "Zibai",
    name_locale: locale!(zh_cn: "兹白", en: "Zibai"),
    element: Element::Geo,
    hp: [1006.0, 2609.0, 3471.0, 5194.0, 5807.0, 6681.0, 7498.0, 8381.0, 8994.0, 9885.0, 10497.0, 11399.0, 12011.0, 12919.0, 13838.0],
    atk: [17.0, 45.0, 60.0, 90.0, 101.0, 116.0, 130.0, 146.0, 156.0, 172.0, 183.0, 198.0, 209.0, 225.0, 275.0],
    def: [74.0, 193.0, 257.0, 385.0, 430.0, 495.0, 555.0, 621.0, 666.0, 732.0, 777.0, 844.0, 889.0, 957.0, 1025.0],
    sub_stat: CharacterSubStatFamily::CriticalDamage384,
    weapon_type: WeaponType::Sword,
    star: 5,
    skill_name1: locale!(zh_cn: "普通攻击·金铗点桂", en: "Normal Attack: Golden Snippers"),
    skill_name2: locale!(zh_cn: "天地忽然身", en: "Sudden Interval"), // E
    skill_name3: locale!(zh_cn: "三垣威仪法", en: "Three Enclosures Rite"), // Q
};

pub struct Zibai;

impl CharacterTrait for Zibai {
    const STATIC_DATA: CharacterStaticData = ZIBAI_STATIC_DATA;
    type SkillType = ZibaiSkillType;
    const SKILL: Self::SkillType = ZIBAI_SKILL;
    type DamageEnumType = ZibaiDamageEnum;
    type RoleEnum = ();

    #[cfg(not(target_family = "wasm"))]
    const SKILL_MAP: CharacterSkillMap = CharacterSkillMap {
        skill1: Some(&[
            CharacterSkillMapItem { index: ZibaiDamageEnum::Normal1 as usize, text: locale!(zh_cn: "一段伤害", en: "1-Hit DMG") },
            CharacterSkillMapItem { index: ZibaiDamageEnum::Normal2 as usize, text: locale!(zh_cn: "二段伤害", en: "2-Hit DMG") },
            CharacterSkillMapItem { index: ZibaiDamageEnum::Normal3 as usize, text: locale!(zh_cn: "三段伤害", en: "3-Hit DMG") },
            CharacterSkillMapItem { index: ZibaiDamageEnum::Normal4 as usize, text: locale!(zh_cn: "四段伤害", en: "4-Hit DMG") },
            CharacterSkillMapItem { index: ZibaiDamageEnum::Charged as usize, text: locale!(zh_cn: "重击伤害", en: "Charged Attack DMG") },
            CharacterSkillMapItem { index: ZibaiDamageEnum::Plunging as usize, text: locale!(zh_cn: "下坠期间伤害", en: "Plunge DMG") },
            CharacterSkillMapItem { index: ZibaiDamageEnum::PlungingLow as usize, text: locale!(zh_cn: "低空坠地冲击伤害", en: "Low Plunge DMG") },
            CharacterSkillMapItem { index: ZibaiDamageEnum::PlungingHigh as usize, text: locale!(zh_cn: "高空坠地冲击伤害", en: "High Plunge DMG") },
        ]),
        skill2: Some(&[
            CharacterSkillMapItem { index: ZibaiDamageEnum::IntervalNormal1 as usize, text: locale!(zh_cn: "月转时隙一段伤害", en: "Interval 1-Hit DMG") },
            CharacterSkillMapItem { index: ZibaiDamageEnum::IntervalNormal2 as usize, text: locale!(zh_cn: "月转时隙二段伤害", en: "Interval 2-Hit DMG") },
            CharacterSkillMapItem { index: ZibaiDamageEnum::IntervalNormal3 as usize, text: locale!(zh_cn: "月转时隙三段伤害", en: "Interval 3-Hit DMG") },
            CharacterSkillMapItem { index: ZibaiDamageEnum::IntervalNormal4 as usize, text: locale!(zh_cn: "月转时隙四段伤害", en: "Interval 4-Hit DMG") },
            CharacterSkillMapItem { index: ZibaiDamageEnum::IntervalCharged as usize, text: locale!(zh_cn: "月转时隙重击伤害", en: "Interval Charged DMG") },
            CharacterSkillMapItem { index: ZibaiDamageEnum::Kick1 as usize, text: locale!(zh_cn: "灵驹飞踏第一段伤害", en: "Spirit Steed Kick 1 DMG") },
            CharacterSkillMapItem { index: ZibaiDamageEnum::Kick2 as usize, text: locale!(zh_cn: "灵驹飞踏第二段伤害", en: "Spirit Steed Kick 2 DMG") },
            CharacterSkillMapItem { index: ZibaiDamageEnum::IntervalExtra as usize, text: locale!(zh_cn: "月转时隙第四段额外伤害", en: "Interval N4 Extra DMG") },
        ]),
        skill3: Some(&[
            CharacterSkillMapItem { index: ZibaiDamageEnum::QDmg1 as usize, text: locale!(zh_cn: "技能第一段伤害", en: "Skill 1st DMG") },
            CharacterSkillMapItem { index: ZibaiDamageEnum::QDmg2 as usize, text: locale!(zh_cn: "技能第二段伤害", en: "Skill 2nd DMG") },
        ])
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG_DATA: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "interval_mode",
            title: locale!(zh_cn: "处于月转时隙模式", en: "Moon Turning Interval Mode"),
            config: ItemConfigType::Bool { default: true }
        },
        ItemConfig {
            name: "talent1_enabled",
            title: locale!(zh_cn: "启用天赋「浮明若流」", en: "Talent: Floating Light Enabled"),
            config: ItemConfigType::Bool { default: true }
        },
        ItemConfig {
            name: "other_geo",
            title: locale!(zh_cn: "队伍中其他岩元素角色数量", en: "Other Geo Characters"),
            config: ItemConfigType::Int { min: 0, max: 4, default: 2 }
        },
        ItemConfig {
            name: "hydro",
            title: locale!(zh_cn: "队伍中水元素角色数量", en: "Hydro Characters"),
            config: ItemConfigType::Int { min: 0, max: 4, default: 1 }
        },
        ItemConfig {
            name: "kick2_rate",
            title: locale!(zh_cn: "「太阴降」效果应用比例", en: "Lunar Descent Rate"),
            config: ItemConfigType::Float { min: 0.0, max: 1.0, default: 1.0 }
        },
                ItemConfig {
            name: "c1_rate",
            title: locale!(zh_cn: "一命：初次灵驹飞踏应用比例", en: "C1: First Kick Rate"),
            config: ItemConfigType::Float { min: 0.0, max: 1.0, default: 1.0 }
        },
        ItemConfig {
            name: "c2_talent2_rate",
            title: locale!(zh_cn: "二命：月下素娥降仙强化应用比例", en: "C2: Enhanced Talent2 Rate"),
            config: ItemConfigType::Float { min: 0.0, max: 1.0, default: 1.0 }
        },
        ItemConfig {
            name: "c4_rate",
            title: locale!(zh_cn: "四命：月涣华效果应用比例", en: "C4: Moon Dispersion Rate"),
            config: ItemConfigType::Float { min: 0.0, max: 1.0, default: 1.0 }
        },
                ItemConfig {
            name: "c6_light_excess",
            title: locale!(zh_cn: "六命：额外消耗时隙浮光", en: "C6: Extra Stacks"),
            config: ItemConfigType::Float { min: 0.0, max: 30.0, default: 30.0 }
        },
    ]);

    #[cfg(not(target_family = "wasm"))]
    const CONFIG_SKILL: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "c1_rate",
            title: locale!(zh_cn: "一命：初次灵驹飞踏应用比例", en: "C1: First Kick Rate"),
            config: ItemConfigType::Float { min: 0.0, max: 1.0, default: 0.0 }
        },
    ]);

    fn damage_internal<D: DamageBuilder>(context: &DamageContext<'_, D::AttributeType>, s: usize, config: &CharacterSkillConfig, fumo: Option<Element>) -> D::Result {
        let s: ZibaiDamageEnum = num::FromPrimitive::from_usize(s).unwrap();
        let (s1, s2, s3) = context.character_common_data.get_3_skill();

        use ZibaiDamageEnum::*;
        let mut builder = D::new();
        
        // 从 attribute 中获取这些比例
        let attribute = &context.attribute;
        let kick2_rate = attribute.get_value(AttributeName::ZibaiLunarDescentRate);
        let c2_talent2_rate = attribute.get_value(AttributeName::ZibaiC2Talent2Rate);
        let c1_rate_skill = match *config {
            CharacterSkillConfig::Zibai { c1_rate } => Some(c1_rate),
            _ => None,
        };
        let c1_rate = match c1_rate_skill {
            Some(v) if v > 0.0 => v,
            _ => attribute.get_value(AttributeName::ZibaiC1Rate),
        };
        let c4_rate = attribute.get_value(AttributeName::ZibaiC4Rate);

        match s {
            Normal1 => builder.add_atk_ratio("一段伤害", ZIBAI_SKILL.normal_dmg1[s1]),
            Normal2 => builder.add_atk_ratio("二段伤害", ZIBAI_SKILL.normal_dmg2[s1]),
            Normal3 => builder.add_atk_ratio("三段伤害(1/2)", ZIBAI_SKILL.normal_dmg3[s1]),
            Normal4 => builder.add_atk_ratio("四段伤害", ZIBAI_SKILL.normal_dmg4[s1]),
            Charged => builder.add_atk_ratio("重击伤害(1/2)", ZIBAI_SKILL.charged_dmg[s1]),
            Plunging => builder.add_atk_ratio("下坠期间伤害", ZIBAI_SKILL.plunging_dmg[s1]),
            PlungingLow => builder.add_atk_ratio("低空坠地冲击伤害", ZIBAI_SKILL.plunging_low[s1]),
            PlungingHigh => builder.add_atk_ratio("高空坠地冲击伤害", ZIBAI_SKILL.plunging_high[s1]),
            
            IntervalNormal1 => builder.add_def_ratio("技能倍率", ZIBAI_SKILL.interval_normal1[s2]),
            IntervalNormal2 => builder.add_def_ratio("技能倍率", ZIBAI_SKILL.interval_normal2[s2]),
            IntervalNormal3 => builder.add_def_ratio("技能倍率(1/2)", ZIBAI_SKILL.interval_normal3[s2]),
            IntervalNormal4 => {
                let ratio = ZIBAI_SKILL.interval_normal4[s2];
                builder.add_def_ratio("技能倍率", ratio);
            },
            IntervalCharged => builder.add_def_ratio("技能倍率(1/2)", ZIBAI_SKILL.interval_charged[s2]),
            IntervalExtra => {
                let ratio = ZIBAI_SKILL.interval_extra[s2];
                let mut total_ratio = ratio;
                // 四命：月涣华，造成额外 150% 倍率的月结晶反应伤害 (合计为 2.5 * ratio)
                if c4_rate > 0.0 {
                    total_ratio += ratio * 1.5 * c4_rate;
                }
                // 必须在 add_def_ratio 中包含总倍率，以确保 SimpleDamageBuilder 获取正确的直伤月结晶基础属性
                builder.add_def_ratio("总倍率", total_ratio); 
                builder.add_direct_mooncrystallize_ratio("视为月结晶", total_ratio);
            },
            Kick1 => {
                let ratio = ZIBAI_SKILL.kick_dmg1[s2];
                builder.add_def_ratio("技能倍率", ratio);
            },
            Kick2 => {
                let ratio = ZIBAI_SKILL.kick_dmg2[s2];
                // 灵驹飞踏第二段只造成直伤月结晶伤害
                builder.add_def_ratio("技能倍率", ratio); 
                builder.add_direct_mooncrystallize_ratio("视为月结晶", ratio);
                
                // 太阴降：额外提升值相当于兹白防御力的60%
                if kick2_rate > 0.0 && context.character_common_data.has_talent2 {
                    // 属于图中定义的“额外提升”，不享受 1.6 系数及精通/反应增伤
                    builder.add_direct_mooncrystallize_extra_def_ratio("太阴降", 0.6 * kick2_rate);
                }
                
                // 二命：月下素娥降仙强化，额外550%防御力，同样作为额外提升处理
                if c2_talent2_rate > 0.0 && (context.character_common_data.constellation >= 2 || c2_talent2_rate > 0.0) && context.character_common_data.has_talent2 {
                    builder.add_direct_mooncrystallize_extra_def_ratio("月下素娥降仙强化", 5.5 * c2_talent2_rate);
                }
                
                // 一命：初次灵驹飞踏，月结晶反应伤害提升220%
                if c1_rate > 0.0 && context.character_common_data.constellation >= 1 {
                    // 属于直伤月结晶特有的专属增伤乘区
                    builder.add_extra_enhance_direct_mooncrystallize("一命：初次灵驹飞踏", 2.2 * c1_rate);
                }
            },
            QDmg1 => builder.add_def_ratio("技能倍率", ZIBAI_SKILL.q_dmg1[s3]),
            QDmg2 => {
                let ratio = ZIBAI_SKILL.q_dmg2[s3];
                // 技能第二段伤害同样只有直伤月结晶
                builder.add_def_ratio("技能倍率", ratio);
                builder.add_direct_mooncrystallize_ratio("视为月结晶", ratio);
            },
        }

        let skill_type = s.get_skill_type();
        let element = s.get_element();
        
        builder.damage(
            &context.attribute,
            &context.enemy,
            element,
            skill_type,
            context.character_common_data.level,
            fumo,
        )
    }

    fn new_effect<A: Attribute>(common_data: &CharacterCommonData, config: &CharacterConfig) -> Option<Box<dyn ChangeAttribute<A>>> {
        match *config {
            CharacterConfig::Zibai { 
                interval_mode, talent1_enabled, other_geo, hydro, c6_light_excess,
                kick2_rate, c2_talent2_rate, c1_rate, c4_rate 
            } => {
                Some(Box::new(ZibaiEffect {
                    interval_mode,
                    talent1_enabled,
                    other_geo,
                    hydro,
                    c6_light_excess,
                    kick2_rate,
                    c2_talent2_rate,
                    c1_rate,
                    c4_rate,
                    constellation: common_data.constellation,
                }))
            }
            _ => None
        }
    }

    fn get_target_function_by_role(role_index: usize, _team: &TeamQuantization, _c: &CharacterCommonData, _w: &WeaponCommonData) -> Box<dyn TargetFunction> {
        Box::new(crate::target_functions::target_functions::geo::zibai_default::ZibaiDefaultTargetFunction)
    }
}

pub struct ZibaiEffect {
    pub interval_mode: bool,
    pub talent1_enabled: bool,
    pub other_geo: usize,
    pub hydro: usize,
    pub c6_light_excess: f64,
    pub kick2_rate: f64,
    pub c2_talent2_rate: f64,
    pub c1_rate: f64,
    pub c4_rate: f64,
    pub constellation: i32,
}

impl<A: Attribute> ChangeAttribute<A> for ZibaiEffect {
    fn change_attribute(&self, attribute: &mut A) {
        // 将比例存储在属性中
        attribute.set_value_by(AttributeName::ZibaiLunarDescentRate, "兹白：太阴降应用比例", self.kick2_rate);
        if self.constellation >= 2 {
            attribute.set_value_by(AttributeName::ZibaiC2Talent2Rate, "兹白：二命强化应用比例", self.c2_talent2_rate);
        }
        if self.constellation >= 1 {
            attribute.set_value_by(AttributeName::ZibaiC1Rate, "兹白：一命应用比例", self.c1_rate);
        }
        if self.constellation >= 4 {
            attribute.set_value_by(AttributeName::ZibaiC4Rate, "兹白：四命应用比例", self.c4_rate);
        }

        // 二命：月转时隙下全队月结晶伤害+30%
        if self.interval_mode && self.constellation >= 2 {
            attribute.set_value_by(AttributeName::EnhanceMoonCrystallize, "兹白：二命增幅", 0.3);
        }

        // 叠嶂峦岫出云：每个岩角色+15%防御力
        if self.other_geo > 0 {
            attribute.add_def_percentage("兹白：叠嶂峦岫", self.other_geo as f64 * 0.15);
        }
        // 叠嶂峦岫出云：每个水角色+60元素精通
        if self.hydro > 0 {
            attribute.set_value_by(AttributeName::ElementalMastery, "兹白：叠嶂峦岫", self.hydro as f64 * 60.0);
        }

        // 月兆祝赐·浮明若流：每100防御力提升0.7%月结晶基础伤害，上限14%
        if self.talent1_enabled {
            let fwd = Box::new(move |def: f64, _| {
                (def / 100.0 * 0.007).min(0.14)
            });
            let bwd = Box::new(move |grad: f64, def: f64, _| {
                if def < 2000.0 {
                    (grad * 0.00007, 0.0)
                } else {
                    (0.0, 0.0)
                }
            });
            attribute.add_edge1(AttributeName::DEF, AttributeName::EnhanceMoonCrystallizeBase, fwd, bwd, "兹白：浮明若流");
        }

        // 六命：擢升效果
        if self.constellation >= 6 && self.c6_light_excess > 0.0 {
            attribute.set_value_by(AttributeName::ElevateMoonCrystallize, "兹白：六命", self.c6_light_excess * 0.016);
        }
    }
}
