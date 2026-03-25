use crate::attribute::{Attribute, AttributeName, AttributeCommon};
use crate::character::character_common_data::CharacterCommonData;
use crate::character::{CharacterConfig, CharacterName, CharacterStaticData};
use crate::character::character_sub_stat::CharacterSubStatFamily;
use crate::character::skill_config::CharacterSkillConfig;
use crate::character::traits::{CharacterSkillMap, CharacterSkillMapItem, CharacterTrait};
use crate::character::macros::{damage_enum, skill_map};
use crate::common::{ChangeAttribute, Element, SkillType, StatName, WeaponType};
use crate::common::i18n::locale;
use crate::common::item_config_type::{ItemConfig, ItemConfigType};
use crate::damage::damage_builder::DamageBuilder;
use crate::damage::DamageContext;
use crate::target_functions::target_function::TargetFunctionMetaTrait;
use crate::target_functions::TargetFunction;
use crate::team::TeamQuantization;
use crate::weapon::weapon_common_data::WeaponCommonData;
use num;

pub struct NeferSkillType {
    pub normal_dmg1: [f64; 15],
    pub normal_dmg2: [f64; 15],
    pub normal_dmg3: [f64; 15],
    pub normal_dmg4: [f64; 15],
    pub charged_dmg: [f64; 15],
    pub plunging_dmg1: [f64; 15],
    pub plunging_dmg2: [f64; 15],
    pub plunging_dmg3: [f64; 15],
    
    // 元素战技：弈术·千夜一舞
    pub skill_dmg_atk: [f64; 15],       // 技能伤害（攻击力部分）
    pub skill_dmg_em: [f64; 15],        // 技能伤害（元素精通部分）
    
    // 幻戏 (特殊重击)
    pub illusion_self_dmg1_atk: [f64; 15],   // 幻戏自身一段伤害（攻击力部分）
    pub illusion_self_dmg1_em: [f64; 15],    // 幻戏自身一段伤害（元素精通部分）
    pub illusion_self_dmg2_atk: [f64; 15],   // 幻戏自身二段伤害（攻击力部分）
    pub illusion_self_dmg2_em: [f64; 15],    // 幻戏自身二段伤害（元素精通部分）
    pub illusion_shadow_dmg1_em: [f64; 15],  // 幻戏虚影一段（月绽放）
    pub illusion_shadow_dmg2_em: [f64; 15],  // 幻戏虚影二段（月绽放）
    pub illusion_shadow_dmg3_em: [f64; 15],  // 幻戏虚影三段（月绽放）
    
    // 元素爆发：圣约·真眸幻戏
    pub burst_dmg1_atk: [f64; 15],      // 一段伤害（攻击力部分）
    pub burst_dmg1_em: [f64; 15],       // 一段伤害（元素精通部分）
    pub burst_dmg2_atk: [f64; 15],      // 二段伤害（攻击力部分）
    pub burst_dmg2_em: [f64; 15],       // 二段伤害（元素精通部分）
    pub burst_dmg_bonus_per_stack: [f64; 15], // 每层伪秘之帷伤害提升（按技能等级）
}

pub const NEFER_SKILL: NeferSkillType = NeferSkillType {
    // 游虵吐信 - Normal Attack
    normal_dmg1: [0.3807, 0.4093, 0.4378, 0.4759, 0.5044, 0.5330, 0.5711, 0.6091, 0.6472, 0.6853, 0.7234, 0.7614, 0.8090, 0.8566, 0.9042],
    normal_dmg2: [0.3756, 0.4038, 0.4320, 0.4696, 0.4977, 0.5259, 0.5635, 0.6010, 0.6386, 0.6762, 0.7137, 0.7513, 0.7982, 0.8452, 0.8921],
    normal_dmg3: [0.2524, 0.2713, 0.2903, 0.3155, 0.3344, 0.3534, 0.3786, 0.4038, 0.4291, 0.4543, 0.4796, 0.5048, 0.5364, 0.5679, 0.5995], // 三段伤害每次
    normal_dmg4: [0.6099, 0.6557, 0.7014, 0.7624, 0.8082, 0.8539, 0.9149, 0.9759, 1.0369, 1.0979, 1.1589, 1.2199, 1.2961, 1.3724, 1.4486],
    charged_dmg: [1.3088, 1.4070, 1.5051, 1.6360, 1.7342, 1.8323, 1.9632, 2.0941, 2.2250, 2.3558, 2.4867, 2.6176, 2.7812, 2.9448, 3.1084],
    plunging_dmg1: [0.5683, 0.6145, 0.6608, 0.7269, 0.7731, 0.8260, 0.8987, 0.9714, 1.0441, 1.1234, 1.2027, 1.2820, 1.3612, 1.4405, 1.5198],
    plunging_dmg2: [1.1363, 1.2288, 1.3213, 1.4535, 1.5460, 1.6517, 1.7970, 1.9423, 2.0877, 2.2462, 2.4048, 2.5634, 2.7219, 2.8805, 3.0390],
    plunging_dmg3: [1.4193, 1.5349, 1.6504, 1.8154, 1.9310, 2.0630, 2.2445, 2.4261, 2.6076, 2.8057, 3.0037, 3.2018, 3.3998, 3.5979, 3.7959],
    
    // 弈术·千夜一舞 - Elemental Skill
    skill_dmg_atk: [0.7638, 0.8211, 0.8784, 0.9548, 1.0121, 1.0694, 1.1458, 1.2221, 1.2985, 1.3749, 1.4512, 1.5276, 1.6231, 1.7187, 1.8142],
    skill_dmg_em: [1.5277, 1.6423, 1.7568, 1.9096, 2.0242, 2.1388, 2.2915, 2.4443, 2.5971, 2.7498, 2.9026, 3.0554, 3.2463, 3.4373, 3.6282],
    
    // 幻戏 - Illusion Play (Special Charged Attack)
    // 幻戏自身伤害（正常计算：攻击力+元素精通）
    illusion_self_dmg1_atk: [0.2464, 0.2649, 0.2834, 0.3080, 0.3265, 0.3450, 0.3696, 0.3942, 0.4189, 0.4435, 0.4682, 0.4928, 0.5236, 0.5544, 0.5852],
    illusion_self_dmg1_em: [0.4928, 0.5298, 0.5667, 0.6160, 0.6530, 0.6899, 0.7392, 0.7885, 0.8378, 0.8870, 0.9363, 0.9856, 1.0472, 1.1088, 1.1704],
    illusion_self_dmg2_atk: [0.3203, 0.3443, 0.3684, 0.4004, 0.4244, 0.4484, 0.4805, 0.5125, 0.5445, 0.5766, 0.6086, 0.6406, 0.6807, 0.7207, 0.7608],
    illusion_self_dmg2_em: [0.6406, 0.6887, 0.7367, 0.8008, 0.8488, 0.8969, 0.9610, 1.0250, 1.0891, 1.1532, 1.2172, 1.2813, 1.3614, 1.4414, 1.5215],
    // 幻戏虚影伤害（月绽放计算：仅元素精通）
    illusion_shadow_dmg1_em: [0.96, 1.032, 1.104, 1.20, 1.272, 1.344, 1.44, 1.536, 1.632, 1.728, 1.824, 1.92, 2.04, 2.16, 2.28],
    illusion_shadow_dmg2_em: [0.96, 1.032, 1.104, 1.20, 1.272, 1.344, 1.44, 1.536, 1.632, 1.728, 1.824, 1.92, 2.04, 2.16, 2.28],
    illusion_shadow_dmg3_em: [1.28, 1.376, 1.472, 1.60, 1.696, 1.792, 1.92, 2.048, 2.176, 2.304, 2.432, 2.56, 2.72, 2.88, 3.04],
    
    // 圣约·真眸幻戏 - Elemental Burst
    burst_dmg1_atk: [2.2464, 2.4149, 2.5834, 2.8080, 2.9765, 3.1450, 3.3696, 3.5942, 3.8189, 4.0435, 4.2682, 4.4928, 4.7736, 5.0544, 5.3352],
    burst_dmg1_em: [4.4928, 4.8298, 5.1667, 5.6160, 5.9530, 6.2899, 6.7392, 7.1885, 7.6378, 8.0870, 8.5363, 8.9856, 9.5472, 10.1088, 10.6704],
    burst_dmg2_atk: [3.3696, 3.6223, 3.8750, 4.2120, 4.4647, 4.7174, 5.0544, 5.3914, 5.7283, 6.0653, 6.4022, 6.7392, 7.1604, 7.5816, 8.0028],
    burst_dmg2_em: [6.7392, 7.2446, 7.7501, 8.4240, 8.9294, 9.4349, 10.1088, 10.7827, 11.4566, 12.1306, 12.8045, 13.4784, 14.3208, 15.1632, 16.0056],
    burst_dmg_bonus_per_stack: [0.13, 0.16, 0.19, 0.22, 0.25, 0.28, 0.31, 0.34, 0.37, 0.40, 0.43, 0.46, 0.49, 0.52, 0.55],
};

pub const NEFER_STATIC_DATA: CharacterStaticData = CharacterStaticData {
    name: CharacterName::Nefer,
    internal_name: "Nefer",
    element: Element::Dendro,
    hp: [989.0, 2565.0, 3413.0, 5107.0, 5710.0, 6569.0, 7373.0, 8241.0, 8844.0, 9720.0, 10322.0, 11208.0, 11811.0, 12704.0, 13607.0],
    atk: [27.0, 70.0, 93.0, 138.0, 155.0, 178.0, 200.0, 224.0, 240.0, 264.0, 280.0, 304.0, 320.0, 344.0, 422.0],
    def: [62.0, 161.0, 215.0, 321.0, 359.0, 413.0, 464.0, 519.0, 556.0, 612.0, 649.0, 705.0, 743.0, 799.0, 856.0],
    sub_stat: CharacterSubStatFamily::CriticalDamage384,
    weapon_type: WeaponType::Catalyst,
    star: 5,
    skill_name1: locale!(zh_cn: "普通攻击·游虵吐信", en: "Normal Attack: Serpent's Whisper"),
    skill_name2: locale!(zh_cn: "弈术·千夜一舞", en: "Game Theory: Dance of a Thousand Nights"),
    skill_name3: locale!(zh_cn: "圣约·真眸幻戏", en: "Sacred Covenant: True Vision's Illusion"),
    name_locale: locale!(zh_cn: "奈芙尔", en: "Nefer")
};

pub struct NeferEffect {
    pub talent1_active: bool,      // 月兆祝赐·廊下暮影：基于元素精通提升月绽放基础伤害
    pub full_moon: bool,           // 月兆·满辉：生成诳言之核
    pub talent3_em_rate: f64,      // 尘沙的女儿：提供草露效果提升（基于精通）
    pub veil_stacks: f64,          // 伪秘之帷层数（0-3层，二命最多5层）
    pub constellation: i32,        // 命座等级
    pub c1_active: bool,           // 一命：谋篇乃成败之始（启用）
    pub c4_shadow_dance_active: bool, // 四命：影舞状态下草抗降低20%
    pub c6_moonbloom_bonus: f64,   // 六命满辉：月绽放伤害擢升
}

impl<A: Attribute> ChangeAttribute<A> for NeferEffect {
    fn change_attribute(&self, attribute: &mut A) {
        // 基础属性：奈芙尔固定拥有100点元素精通
        attribute.set_value_by(AttributeName::ElementalMastery, "奈芙尔基础属性", 100.0);
        
        // 天赋1：月兆祝赐·廊下暮影 - 基于元素精通提升月绽放基础伤害
        // 每点元素精通提升0.0175%，至多14%
        // 使用 add_edge1 创建动态依赖，确保使用最终EM（包括伪秘之帷的加成）
        if self.talent1_active {
            attribute.add_edge1(
                AttributeName::ElementalMastery,
                AttributeName::EnhanceMoonbloomBase,
                Box::new(|em, _| (em * 0.000175).min(0.14)), // 至多14%
                Box::new(|grad, em, _enhance| {
                    let bonus_per_em = 0.000175;
                    let max_bonus = 0.14;
                    let current_bonus = (em * bonus_per_em).min(max_bonus);
                    // 如果达到上限，梯度为0；否则正常计算
                    let em_grad = if current_bonus >= max_bonus { 0.0 } else { grad * bonus_per_em };
                    (em_grad, 0.0)
                }),
                "月兆祝赐·廊下暮影"
            );
        }
        
        // 伪秘之帷效果一：每层使幻戏虚影伤害提升8%（独立乘区）
        // 这是独立的伤害提升乘区，与基础伤害提升不同级别
        if self.veil_stacks > 0.0 {
            let max_veil_stacks = if self.constellation >= 2 { 5.0 } else { 3.0 };
            let valid_veil_stacks = self.veil_stacks.min(max_veil_stacks);
            let illusion_bonus = valid_veil_stacks * 0.08; // 每层8%
            attribute.set_value_by(AttributeName::EnhanceMoonbloomVeil, "伪秘之帷", illusion_bonus);
        }
        
        // 天赋2：月下的豪赌 - 伪秘之帷提升元素精通
        // 基础：3层时提升100 EM
        // 二命：5层时提升200 EM
        if self.veil_stacks >= 3.0 {
            let em_bonus = if self.constellation >= 2 && self.veil_stacks >= 5.0 {
                200.0 // 二命强化：5层提升200
            } else {
                100.0 // 基础：3层提升100
            };
            attribute.set_value_by(AttributeName::ElementalMastery, "伪秘之帷", em_bonus);
        }
        
        // 一命：谋篇乃成败之始 - 幻戏造成的月绽放基础伤害提升，相当于奈芙尔EM的60%
        // 固定额外伤害 = EM × 0.6
        // 使用 add_edge2 以包含 ElementalMasteryExtra (如纳西妲、圣显之钥提供的精通)
        if self.c1_active {
            attribute.add_edge2(
                AttributeName::ElementalMastery,
                AttributeName::ElementalMasteryExtra,
                AttributeName::MoonbloomExtraDmg,
                Box::new(|em, em_extra| (em + em_extra) * 0.6),
                Box::new(|grad, _em, _em_extra| {
                    let em_grad = grad * 0.6;
                    (em_grad, em_grad)
                }),
                "谋篇乃成败之始"
            );
        }
        
        // 天赋3：尘沙的女儿 - 影舞状态下，基于元素精通提升草露生成效果
        // 每100点超过500的精通提升10%，至多50%
        // 这个效果不直接影响属性面板，由战斗逻辑处理
        
        // 四命：眩惑入谜局之网 - 影舞状态下草抗降低20%
        if self.c4_shadow_dance_active {
            attribute.set_value_by(AttributeName::ResMinusDendro, "眩惑入谜局之网", 0.20);
        }
        
        // 六命满辉：月绽放伤害擢升15%
        if self.c6_moonbloom_bonus > 0.0 {
            attribute.set_value_by(AttributeName::ElevateMoonbloom, "决胜于逆转之时", self.c6_moonbloom_bonus);
        }
    }
}

damage_enum!(
    NeferDamageEnum
    Normal1
    Normal2
    Normal3
    Normal4
    Charged
    Plunging1
    Plunging2
    Plunging3
    Skill
    IllusionSelf1
    IllusionSelf2
    IllusionShadow1
    IllusionShadow2
    IllusionShadow3
    Burst1
    Burst2
    C6Illusion2
    C6IllusionEnd
);

impl NeferDamageEnum {
    pub fn get_element(&self) -> Element {
        use NeferDamageEnum::*;
        match *self {
            _ => Element::Dendro,
        }
    }

    pub fn get_skill_type(&self) -> SkillType {
        use NeferDamageEnum::*;
        match *self {
            Normal1 | Normal2 | Normal3 | Normal4 => SkillType::NormalAttack,
            Charged | IllusionSelf1 | IllusionSelf2 | IllusionShadow1 | IllusionShadow2 | IllusionShadow3 | C6Illusion2 | C6IllusionEnd => SkillType::ChargedAttack,
            Plunging1 => SkillType::PlungingAttackInAction,
            Plunging2 | Plunging3 => SkillType::PlungingAttackOnGround,
            Skill => SkillType::ElementalSkill,
            Burst1 | Burst2 => SkillType::ElementalBurst,
        }
    }
}

pub struct Nefer;

impl CharacterTrait for Nefer {
    const STATIC_DATA: CharacterStaticData = NEFER_STATIC_DATA;
    type SkillType = NeferSkillType;
    const SKILL: Self::SkillType = NEFER_SKILL;
    type DamageEnumType = NeferDamageEnum;
    type RoleEnum = ();

    #[cfg(not(target_family = "wasm"))]
    const SKILL_MAP: CharacterSkillMap = CharacterSkillMap {
        skill1: skill_map!(
            NeferDamageEnum
            Normal1 locale!(zh_cn: "一段伤害", en: "1-Hit DMG")
            Normal2 locale!(zh_cn: "二段伤害", en: "2-Hit DMG")
            Normal3 locale!(zh_cn: "三段伤害", en: "3-Hit DMG")
            Normal4 locale!(zh_cn: "四段伤害", en: "4-Hit DMG")
            Charged locale!(zh_cn: "蛇行伤害", en: "Serpent Stride DMG")
            Plunging1 locale!(zh_cn: "下坠期间伤害", en: "Plunging DMG")
            Plunging2 locale!(zh_cn: "低空坠地冲击伤害", en: "Low Plunging DMG")
            Plunging3 locale!(zh_cn: "高空坠地冲击伤害", en: "High Plunging DMG")
        ),
        skill2: skill_map!(
            NeferDamageEnum
            Skill locale!(zh_cn: "技能伤害", en: "Skill DMG")
            IllusionSelf1 locale!(zh_cn: "幻戏自身一段伤害", en: "Illusion Self 1st Hit DMG")
            IllusionSelf2 locale!(zh_cn: "幻戏自身二段伤害", en: "Illusion Self 2nd Hit DMG")
            IllusionShadow1 locale!(zh_cn: "幻戏虚影一段伤害", en: "Illusion Shadow 1st Hit DMG")
            IllusionShadow2 locale!(zh_cn: "幻戏虚影二段伤害", en: "Illusion Shadow 2nd Hit DMG")
            IllusionShadow3 locale!(zh_cn: "幻戏虚影三段伤害", en: "Illusion Shadow 3rd Hit DMG")
        ),
        skill3: skill_map!(
            NeferDamageEnum
            Burst1 locale!(zh_cn: "一段伤害", en: "1st Hit DMG")
            Burst2 locale!(zh_cn: "二段伤害", en: "2nd Hit DMG")
            C6Illusion2 locale!(zh_cn: "六命幻戏二段伤害", en: "C6 Illusion 2nd Hit DMG")
            C6IllusionEnd locale!(zh_cn: "六命幻戏结束伤害", en: "C6 Illusion End DMG")
        )
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG_DATA: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "talent1_active",
            title: locale!(
                zh_cn: "月兆祝赐·廊下暮影",
                en: "Moonsign Benediction: Twilight Corridor"
            ),
            config: ItemConfigType::Bool { default: true }
        },
        ItemConfig {
            name: "full_moon",
            title: locale!(
                zh_cn: "月兆·满辉",
                en: "Full Moon"
            ),
            config: ItemConfigType::Bool { default: true }
        },
        ItemConfig {
            name: "veil_stacks",
            title: locale!(
                zh_cn: "伪秘之帷层数",
                en: "Veil of False Secrets Stacks"
            ),
            config: ItemConfigType::Float { min: 0.0, max: 5.0, default: 3.0 }
        },
        ItemConfig {
            name: "c4_shadow_dance_active",
            title: locale!(
                zh_cn: "四命影舞状态",
                en: "C4 Shadow Dance Active"
            ),
            config: ItemConfigType::Bool { default: false }
        }
    ]);

    #[cfg(not(target_family = "wasm"))]
    const CONFIG_SKILL: Option<&'static [ItemConfig]> = None;

    fn damage_internal<D: DamageBuilder>(context: &DamageContext<'_, D::AttributeType>, s: usize, config: &CharacterSkillConfig, fumo: Option<Element>) -> D::Result {
        let s: NeferDamageEnum = num::FromPrimitive::from_usize(s).unwrap();
        let (s1, s2, s3) = context.character_common_data.get_3_skill();

        use NeferDamageEnum::*;
        let mut builder = D::new();

        match s {
            Normal1 => builder.add_atk_ratio("一段伤害", NEFER_SKILL.normal_dmg1[s1]),
            Normal2 => builder.add_atk_ratio("二段伤害", NEFER_SKILL.normal_dmg2[s1]),
            Normal3 => {
                // 三段伤害为两次攻击
                builder.add_atk_ratio("三段伤害", NEFER_SKILL.normal_dmg3[s1]);
                builder.add_atk_ratio("三段伤害·2", NEFER_SKILL.normal_dmg3[s1]);
            },
            Normal4 => builder.add_atk_ratio("四段伤害", NEFER_SKILL.normal_dmg4[s1]),
            Charged => builder.add_atk_ratio("蛇行伤害", NEFER_SKILL.charged_dmg[s1]),
            Plunging1 => builder.add_atk_ratio("下坠伤害", NEFER_SKILL.plunging_dmg1[s1]),
            Plunging2 => builder.add_atk_ratio("低空坠地伤害", NEFER_SKILL.plunging_dmg2[s1]),
            Plunging3 => builder.add_atk_ratio("高空坠地伤害", NEFER_SKILL.plunging_dmg3[s1]),
            Skill => {
                builder.add_atk_ratio("技能伤害·攻击力", NEFER_SKILL.skill_dmg_atk[s2]);
                builder.add_em_ratio("技能伤害·元素精通", NEFER_SKILL.skill_dmg_em[s2]);
            },
            IllusionSelf1 => {
                // 幻戏自身一段：使用 E 技能等级 (s2)
                builder.add_atk_ratio("幻戏自身一段·攻击力", NEFER_SKILL.illusion_self_dmg1_atk[s2]);
                builder.add_em_ratio("幻戏自身一段·元素精通", NEFER_SKILL.illusion_self_dmg1_em[s2]);
            },
            IllusionSelf2 => {
                // 幻戏自身二段：使用 E 技能等级 (s2)
                builder.add_atk_ratio("幻戏自身二段·攻击力", NEFER_SKILL.illusion_self_dmg2_atk[s2]);
                builder.add_em_ratio("幻戏自身二段·元素精通", NEFER_SKILL.illusion_self_dmg2_em[s2]);
            },
            IllusionShadow1 => {
                // 幻戏虚影一段：使用 E 技能等级 (s2)，使用月绽放伤害计算
                builder.add_direct_moonbloom_ratio("幻戏虚影一段", NEFER_SKILL.illusion_shadow_dmg1_em[s2]);
            },
            IllusionShadow2 => {
                // 幻戏虚影二段：使用 E 技能等级 (s2)，使用月绽放伤害计算
                builder.add_direct_moonbloom_ratio("幻戏虚影二段", NEFER_SKILL.illusion_shadow_dmg2_em[s2]);
            },
            IllusionShadow3 => {
                // 幻戏虚影三段：使用 E 技能等级 (s2)，使用月绽放伤害计算
                builder.add_direct_moonbloom_ratio("幻戏虚影三段", NEFER_SKILL.illusion_shadow_dmg3_em[s2]);
            },
            Burst1 => {
                // 获取配置中的伪秘之帷层数
                let veil_stacks = match config {
                    CharacterSkillConfig::NoConfig => 3.0,
                    _ => 3.0,
                };
                
                let atk_ratio = NEFER_SKILL.burst_dmg1_atk[s3];
                let em_ratio = NEFER_SKILL.burst_dmg1_em[s3];
                let bonus = 1.0 + veil_stacks * NEFER_SKILL.burst_dmg_bonus_per_stack[s3];
                
                builder.add_atk_ratio("一段伤害·攻击力", atk_ratio * bonus);
                builder.add_em_ratio("一段伤害·元素精通", em_ratio * bonus);
            },
            Burst2 => {
                // 获取配置中的伪秘之帷层数
                let veil_stacks = match config {
                    CharacterSkillConfig::NoConfig => 3.0,
                    _ => 3.0,
                };
                
                let atk_ratio = NEFER_SKILL.burst_dmg2_atk[s3];
                let em_ratio = NEFER_SKILL.burst_dmg2_em[s3];
                let bonus = 1.0 + veil_stacks * NEFER_SKILL.burst_dmg_bonus_per_stack[s3];
                
                builder.add_atk_ratio("二段伤害·攻击力", atk_ratio * bonus);
                builder.add_em_ratio("二段伤害·元素精通", em_ratio * bonus);
            },
            C6Illusion2 => {
                // 六命：幻戏二段伤害转为元素精通85%的月绽放伤害
                builder.add_direct_moonbloom_ratio("六命幻戏二段", 0.85);
            },
            C6IllusionEnd => {
                // 六命：幻戏结束时额外造成元素精通120%的月绽放伤害
                builder.add_direct_moonbloom_ratio("六命幻戏结束", 1.20);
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
        let (talent1_active, full_moon, veil_stacks, c4_shadow_dance_active) = match config {
            CharacterConfig::Nefer { talent1_active, full_moon, veil_stacks, c4_shadow_dance_active } => 
                (*talent1_active, *full_moon, *veil_stacks, *c4_shadow_dance_active),
            _ => (true, true, 3.0, false),
        };

        // 天赋3：尘沙的女儿 - 基于元素精通提升草露生成（战斗逻辑处理，不影响属性）
        // 每100点超过500的精通提升10%，至多50%
        let talent3_em_rate = 0.0; // 由战斗系统处理
        
        // 一命：谋篇乃成败之始 - 启用条件
        let c1_active = common_data.constellation >= 1;
        
        // 六命满辉：月绽放伤害擢升15%
        let c6_moonbloom_bonus = if common_data.constellation >= 6 && full_moon { 
            0.15 // 月兆·满辉：造成的月绽放反应伤害擢升15%
        } else { 
            0.0 
        };

        Some(Box::new(NeferEffect {
            talent1_active,
            full_moon,
            talent3_em_rate,
            veil_stacks,
            constellation: common_data.constellation,
            c1_active,
            c4_shadow_dance_active,
            c6_moonbloom_bonus,
        }))
    }

    fn get_target_function_by_role(role_index: usize, _team: &TeamQuantization, _c: &CharacterCommonData, _w: &WeaponCommonData) -> Box<dyn TargetFunction> {
        Box::new(crate::target_functions::target_functions::dendro::NeferDefaultTargetFunction {
            full_moon: true
        })
    }
}
