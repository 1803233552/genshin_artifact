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

pub struct LaumaSkillType {
    pub normal_dmg1: [f64; 15],
    pub normal_dmg2: [f64; 15],
    pub normal_dmg3: [f64; 15],
    pub charged_dmg: [f64; 15],
    pub plunging_dmg1: [f64; 15],
    pub plunging_dmg2: [f64; 15],
    pub plunging_dmg3: [f64; 15],
    
    // 元素战技：圣言述咏·终宵永眠
    pub skill_press_dmg: [f64; 15],         // 点按伤害
    pub skill_hold_dmg1: [f64; 15],         // 长按一段伤害
    pub skill_hold_dmg2: [f64; 15],         // 长按二段伤害（月绽放）
    pub skill_res_minus: [f64; 15],         // 草水抗性降低
    pub skill_res_minus_duration: f64,      // 抗性降低持续时间
    
    // 元素爆发：圣言述咏·众心为月
    pub burst_pale_hymn_base: f64,          // 施放元素爆发获得苍色祷歌层数
    pub burst_moon_song_convert: f64,       // 月咏转化为苍色祷歌比例
    pub burst_bloom_dmg_bonus: [f64; 15],   // 绽放/超绽放/烈绽放伤害提升
    pub burst_moonbloom_dmg_bonus: [f64; 15], // 月绽放伤害提升
    pub burst_pale_hymn_duration: f64,      // 苍色祷歌持续时间
}

pub const LAUMA_SKILL: LaumaSkillType = LaumaSkillType {
    // 林麓旅踏 - Normal Attack
    normal_dmg1: [0.337, 0.3623, 0.3876, 0.4213, 0.4466, 0.4718, 0.5055, 0.5392, 0.5729, 0.6066, 0.6403, 0.6740, 0.7162, 0.7583, 0.8004],
    normal_dmg2: [0.318, 0.3419, 0.3658, 0.3976, 0.4214, 0.4453, 0.4771, 0.5089, 0.5407, 0.5725, 0.6043, 0.6361, 0.6759, 0.7156, 0.7554],
    normal_dmg3: [0.445, 0.4783, 0.5117, 0.5562, 0.5896, 0.623, 0.6675, 0.7119, 0.7564, 0.8009, 0.8454, 0.8899, 0.9456, 1.0012, 1.0568],
    charged_dmg: [1.2904, 1.3872, 1.484, 1.613, 1.7098, 1.8066, 1.9356, 2.0646, 2.1937, 2.3227, 2.4518, 2.5808, 2.7421, 2.9034, 3.0647],
    plunging_dmg1: [0.5683, 0.6145, 0.6608, 0.7269, 0.7731, 0.826, 0.8987, 0.9714, 1.0441, 1.1234, 1.2027, 1.282, 1.3612, 1.4405, 1.5198],
    plunging_dmg2: [1.1363, 1.2288, 1.3213, 1.4535, 1.546, 1.6517, 1.797, 1.9423, 2.0877, 2.2462, 2.4048, 2.5634, 2.7219, 2.8805, 3.039],
    plunging_dmg3: [1.4193, 1.5349, 1.6504, 1.8154, 1.931, 2.063, 2.2445, 2.4261, 2.6076, 2.8057, 3.0037, 3.2018, 3.3998, 3.5979, 3.7959],
    
    // 圣言述咏·终宵永眠 - Elemental Skill
    skill_press_dmg: [1.216, 1.3072, 1.3984, 1.52, 1.6112, 1.7024, 1.824, 1.9456, 2.0672, 2.1888, 2.3104, 2.432, 2.584, 2.736, 2.888],
    skill_hold_dmg1: [1.5808, 1.6994, 1.8179, 1.976, 2.0946, 2.2131, 2.3712, 2.5293, 2.6874, 2.8454, 3.0035, 3.1616, 3.3592, 3.5568, 3.7544],
    skill_hold_dmg2: [1.52, 1.634, 1.748, 1.90, 2.014, 2.128, 2.28, 2.432, 2.584, 2.736, 2.888, 3.04, 3.23, 3.42, 3.61], // 月绽放倍率（每枚草露）
    skill_res_minus: [0.025, 0.05, 0.075, 0.10, 0.125, 0.15, 0.175, 0.20, 0.225, 0.25, 0.28, 0.31, 0.34, 0.37, 0.40],
    skill_res_minus_duration: 10.0,
    
    // 圣言述咏·众心为月 - Elemental Burst
    burst_pale_hymn_base: 18.0,             // 施放Q获得18层苍色祷歌
    burst_moon_song_convert: 6.0,           // 每层月咏转化为6层苍色祷歌
    burst_bloom_dmg_bonus: [2.7776, 2.9859, 3.1942, 3.472, 3.6803, 3.8886, 4.1664, 4.4442, 4.7219, 4.9997, 5.2774, 5.5552, 5.9024, 6.2496, 6.5968], // 绽放、超绽放、烈绽放反应伤害提升（基于EM）
    burst_moonbloom_dmg_bonus: [2.2224, 2.3891, 2.5558, 2.778, 2.9447, 3.1114, 3.3336, 3.5558, 3.7781, 4.0003, 4.2226, 4.4448, 4.7226, 5.0004, 5.2782], // 月绽放反应伤害提升（基于EM）
    burst_pale_hymn_duration: 15.0,         // 苍色祷歌持续时间15秒
};

pub const LAUMA_STATIC_DATA: CharacterStaticData = CharacterStaticData {
    name: CharacterName::Lauma,
    internal_name: "Lauma",
    element: Element::Dendro,
    hp: [829.0, 2151.0, 2863.0, 4283.0, 4789.0, 5509.0, 6183.0, 6911.0, 7416.0, 8151.0, 8657.0, 9400.0, 9905.0, 10654.0, 11411.0],
    atk: [20.0, 51.0, 68.0, 103.0, 115.0, 132.0, 148.0, 165.0, 177.0, 195.0, 207.0, 225.0, 237.0, 255.0, 312.0],
    def: [52.0, 135.0, 180.0, 269.0, 301.0, 346.0, 388.0, 434.0, 465.0, 512.0, 543.0, 590.0, 622.0, 669.0, 716.0],
    sub_stat: CharacterSubStatFamily::ElementalMastery115,
    weapon_type: WeaponType::Catalyst,
    star: 5,
    skill_name1: locale!(zh_cn: "普通攻击·林麓旅踏", en: "Normal Attack: Peregrination of Linnunrata"),
    skill_name2: locale!(zh_cn: "圣言述咏·终宵永眠", en: "Runo: Dawnless Rest of Karsikko"),
    skill_name3: locale!(zh_cn: "圣言述咏·众心为月", en: "Runo: All Hearts Become the Beating Moon"),
    name_locale: locale!(zh_cn: "菈乌玛", en: "Lauma")
};

pub struct LaumaEffect {
    pub talent1_active: bool,           // 月兆祝赐·千籁恩宠：提升月绽放基础傷害
    pub talent2_mode: usize,            // 奉向霜夜的明光：0=关闭,1=初辉,2=满辉
    pub skill_res_minus_active: bool,   // 霜林圣域抗性降低开关
    pub skill_res_minus_value: f64,     // 霜林圣域抗性降低数值（根据技能等级）
    pub pale_hymn_active: bool,         // 苍色祷歌开关（大招buff）
    pub pale_hymn_bloom_ratio: f64,     // 苍色祷歌：绽放伤害提升比例（基于EM）
    pub pale_hymn_moonbloom_ratio: f64, // 苍色祷歌：月绽放伤害提升比例（基于EM）
    pub grass_count: f64,               // 草露数量（1-3），用于月绽放伤害计算
    pub c2_bloom_extra_ratio: f64,      // 二命：绽放伤害额外提升比例（500% EM）
    pub c2_moonbloom_extra_ratio: f64,  // 二命：月绽放伤害额外提升比例（400% EM）
    pub c2_moonbloom_dmg_bonus: f64,    // 二命：满辉月绽放伤害提升40%
    pub c6_moonbloom_elevate: f64,      // 六命：满辉月绽放伤害擢升25%
}

impl<A: Attribute> ChangeAttribute<A> for LaumaEffect {
    fn change_attribute(&self, attribute: &mut A) {
        // 基础属性：菈乌玛固定拥有200点元素精通
        attribute.set_value_by(AttributeName::ElementalMastery, "菈乌玛基础属性", 200.0);
        
        // 天赋1：月兆祝赐·千籁恩宠
        // 每点元素精通提升0.0175%月绽放基础伤害，至多14%
        if self.talent1_active {
            attribute.add_edge1(
                AttributeName::ElementalMastery,
                AttributeName::EnhanceMoonbloomBase,
                Box::new(|em, _| (em * 0.000175).min(0.14)),
                Box::new(|grad, em, _enhance| {
                    let bonus_per_em = 0.000175;
                    let max_bonus = 0.14;
                    let current_bonus = (em * bonus_per_em).min(max_bonus);
                    let em_grad = if current_bonus >= max_bonus { 0.0 } else { grad * bonus_per_em };
                    (em_grad, 0.0)
                }),
                "月兆祝赐·千籁恩宠"
            );
        }
        
        // 天赋2：奉向霜夜的明光（mode）
        // mode == 1 (初辉)：绽放/超绽放/烈绽放可暴击，固定CRIT Rate 15%，CRIT DMG 100%
        // mode == 2 (满辉)：月绽放 CRIT Rate +10%，CRIT DMG +20%
        match self.talent2_mode {
            1 => {
                attribute.set_value_by(AttributeName::CriticalBloom, "奉向霜夜的明光·初辉", 0.15);
                attribute.set_value_by(AttributeName::CriticalDamageBloom, "奉向霜夜的明光·初辉", 1.00);
            }
            2 => {
                attribute.set_value_by(AttributeName::CriticalMoonbloom, "奉向霜夜的明光·满辉", 0.10);
                attribute.set_value_by(AttributeName::CriticalDamageMoonbloom, "奉向霜夜的明光·满辉", 0.20);
            }
            _ => {}
        }
        
        // 天赋3：奉向甘泉的沐濯
        // 每点元素精通使E技能伤害提升0.04%（至多32%）
        attribute.add_edge1(
            AttributeName::ElementalMastery,
            AttributeName::BonusElementalSkill,
            Box::new(|em, _| (em * 0.0004).min(0.32)),
            Box::new(|grad, em, _bonus| {
                let bonus_per_em = 0.0004;
                let max_bonus = 0.32;
                let current_bonus = (em * bonus_per_em).min(max_bonus);
                let em_grad = if current_bonus >= max_bonus { 0.0 } else { grad * bonus_per_em };
                (em_grad, 0.0)
            }),
            "奉向甘泉的沐濯"
        );
        
        // E技能：草水抗性降低
        if self.skill_res_minus_active && self.skill_res_minus_value > 0.0 {
            attribute.set_value_by(AttributeName::ResMinusDendro, "霜林圣域", self.skill_res_minus_value);
            attribute.set_value_by(AttributeName::ResMinusHydro, "霜林圣域", self.skill_res_minus_value);
        }
        
        // 大招：苍色祷歌 - 绽放/超绽放/烈绽放额外提升（基于EM）
        // 注意：这是"额外提升"，不是反应增伤！
        // 公式：剧变伤害 = (基础 + EM×百分比) × 抗性 × (1 + EM加成 + 暴击)
        if self.pale_hymn_active && (self.pale_hymn_bloom_ratio > 0.0 || self.c2_bloom_extra_ratio > 0.0) {
            // 总比例 = 基础比例 + 二命额外比例
            let total_bloom_ratio = self.pale_hymn_bloom_ratio + self.c2_bloom_extra_ratio;
            
            attribute.set_value_by(
                AttributeName::ExtraDmgBloomRatioEM,
                "苍色祷歌·绽放",
                total_bloom_ratio
            );
            attribute.set_value_by(
                AttributeName::ExtraDmgHyperbloomRatioEM,
                "苍色祷歌·超绽放",
                total_bloom_ratio
            );
            attribute.set_value_by(
                AttributeName::ExtraDmgBurgeonRatioEM,
                "苍色祷歌·烈绽放",
                total_bloom_ratio
            );
        }
        
        // 大招：苍色祷歌 - 月绽放额外提升（基于EM）
        // 注意：这是"额外提升"，不是反应增伤！
        // 公式：最终伤害 = [基础伤害 + EM×百分比] × 抗性 × 暴击
        if self.pale_hymn_active && (self.pale_hymn_moonbloom_ratio > 0.0 || self.c2_moonbloom_extra_ratio > 0.0) {
            // 总比例 = 基础比例 + 二命额外比例
            let total_moonbloom_ratio = self.pale_hymn_moonbloom_ratio + self.c2_moonbloom_extra_ratio;
            
            attribute.set_value_by(
                AttributeName::ExtraDmgMoonbloomRatioEM,
                "苍色祷歌·月绽放",
                total_moonbloom_ratio
            );
        }
        
        // 二命满辉：月绽放反应伤害提升40%；六命满辉：月绽放反应伤害擢升25%（独立擢升乘区）
        if self.talent2_mode == 2 {
            if self.c2_moonbloom_dmg_bonus > 0.0 {
                attribute.set_value_by(AttributeName::EnhanceMoonbloom, "苍色祷歌·满辉", self.c2_moonbloom_dmg_bonus);
            }
            if self.c6_moonbloom_elevate > 0.0 {
                attribute.set_value_by(AttributeName::ElevateMoonbloom, "菈乌玛六命·满辉擢升", self.c6_moonbloom_elevate);
            }
        }
    }
}

damage_enum!(
    LaumaDamageEnum
    Normal1
    Normal2
    Normal3
    Charged
    Plunging1
    Plunging2
    Plunging3
    SkillPress
    SkillHold1
    SkillHold2
    C6Sanctuary
);

impl LaumaDamageEnum {
    pub fn get_element(&self) -> Element {
        Element::Dendro
    }

    pub fn get_skill_type(&self) -> SkillType {
        use LaumaDamageEnum::*;
        match *self {
            Normal1 | Normal2 | Normal3 => SkillType::NormalAttack,
            Charged => SkillType::ChargedAttack,
            Plunging1 => SkillType::PlungingAttackInAction,
            Plunging2 | Plunging3 => SkillType::PlungingAttackOnGround,
            SkillPress | SkillHold1 | SkillHold2 | C6Sanctuary => SkillType::ElementalSkill,
        }
    }
}

pub struct Lauma;

impl CharacterTrait for Lauma {
    const STATIC_DATA: CharacterStaticData = LAUMA_STATIC_DATA;
    type SkillType = LaumaSkillType;
    const SKILL: Self::SkillType = LAUMA_SKILL;
    type DamageEnumType = LaumaDamageEnum;
    type RoleEnum = ();

    #[cfg(not(target_family = "wasm"))]
    const SKILL_MAP: CharacterSkillMap = CharacterSkillMap {
        skill1: skill_map!(
            LaumaDamageEnum
            Normal1 locale!(zh_cn: "一段伤害", en: "1-Hit DMG")
            Normal2 locale!(zh_cn: "二段伤害", en: "2-Hit DMG")
            Normal3 locale!(zh_cn: "三段伤害", en: "3-Hit DMG")
            Charged locale!(zh_cn: "唤灵之祷伤害", en: "Spiritcall Prayer DMG")
            Plunging1 locale!(zh_cn: "下坠期间伤害", en: "Plunging DMG")
            Plunging2 locale!(zh_cn: "低空坠地冲击伤害", en: "Low Plunging DMG")
            Plunging3 locale!(zh_cn: "高空坠地冲击伤害", en: "High Plunging DMG")
        ),
        skill2: skill_map!(
            LaumaDamageEnum
            SkillPress locale!(zh_cn: "点按伤害", en: "Press DMG")
            SkillHold1 locale!(zh_cn: "长按一段伤害", en: "1-Hit Hold DMG")
            SkillHold2 locale!(zh_cn: "长按二段伤害·月绽放", en: "2-Hit Hold DMG (Lunar-Bloom)")
            C6Sanctuary locale!(zh_cn: "六命霜林圣域月绽放", en: "C6 Frostgrove Sanctuary Lunar-Bloom")
        ),
        skill3: skill_map!(
            LaumaDamageEnum
        )
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG_DATA: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "talent1_active",
            title: locale!(
                zh_cn: "月兆祝赐·千籁恩宠",
                en: "Moonsign Benediction: Nature's Chorus"
            ),
            config: ItemConfigType::Bool { default: true }
        },
        ItemConfig {
            name: "talent2_mode",
            title: locale!(
                zh_cn: "奉向霜夜的明光",
                en: "Light for the Frosty Night"
            ),
            // 0 = 关闭, 1 = 初辉, 2 = 满辉 (默认 2 保持向后兼容)
            config: ItemConfigType::Option { options: "关闭,初辉,满辉", default: 2 }
        },
        ItemConfig {
            name: "skill_res_minus_active",
            title: locale!(
                zh_cn: "霜林圣域抗性降低",
                en: "Skill Dendro/Hydro RES Decrease"
            ),
            config: ItemConfigType::Bool { default: true }
        },
        ItemConfig {
            name: "pale_hymn_active",
            title: locale!(
                zh_cn: "苍色祷歌",
                en: "Pale Hymn"
            ),
            config: ItemConfigType::Bool { default: true }
        },
        ItemConfig {
            name: "grass_count",
            title: locale!(
                zh_cn: "草露数量",
                en: "Grass Dew Count"
            ),
            config: ItemConfigType::Float { min: 1.0, max: 3.0, default: 1.0 }
        }
    ]);

    #[cfg(not(target_family = "wasm"))]
    const CONFIG_SKILL: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "grass_count",
            title: locale!(
                zh_cn: "草露数量",
                en: "Grass Dew Count"
            ),
            config: ItemConfigType::Float { min: 1.0, max: 3.0, default: 1.0 }
        }
    ]);

    fn damage_internal<D: DamageBuilder>(context: &DamageContext<'_, D::AttributeType>, s: usize, config: &CharacterSkillConfig, fumo: Option<Element>) -> D::Result {
        let s: LaumaDamageEnum = num::FromPrimitive::from_usize(s).unwrap();
        let (s1, s2, s3) = context.character_common_data.get_3_skill();

        // 获取草露数量配置
        let grass_count = match *config {
            CharacterSkillConfig::Lauma { grass_count } => grass_count,
            CharacterSkillConfig::NoConfig => 1.0,
            _ => 1.0,
        };

        use LaumaDamageEnum::*;
        let mut builder = D::new();
        
        // 为月绽放伤害设置草露数量（1-3）
        builder.set_grass_count(grass_count);

        match s {
            Normal1 => builder.add_atk_ratio("一段伤害", LAUMA_SKILL.normal_dmg1[s1]),
            Normal2 => builder.add_atk_ratio("二段伤害", LAUMA_SKILL.normal_dmg2[s1]),
            Normal3 => builder.add_atk_ratio("三段伤害", LAUMA_SKILL.normal_dmg3[s1]),
            Charged => builder.add_atk_ratio("唤灵之祷", LAUMA_SKILL.charged_dmg[s1]),
            Plunging1 => builder.add_atk_ratio("下坠伤害", LAUMA_SKILL.plunging_dmg1[s1]),
            Plunging2 => builder.add_atk_ratio("低空坠地伤害", LAUMA_SKILL.plunging_dmg2[s1]),
            Plunging3 => builder.add_atk_ratio("高空坠地伤害", LAUMA_SKILL.plunging_dmg3[s1]),
            SkillPress => builder.add_atk_ratio("点按伤害", LAUMA_SKILL.skill_press_dmg[s2]),
            SkillHold1 => builder.add_atk_ratio("长按一段伤害", LAUMA_SKILL.skill_hold_dmg1[s2]),
            SkillHold2 => {
                // 长按二段：月绽放伤害（基于元素精通）
                // 草露数通过后端逻辑处理，默认为1.0
                // 额外提升由 ExtraDmgMoonbloomRatioEM 属性控制（苍色祷歌 + 二命）
                builder.add_direct_moonbloom_ratio("长按二段·月绽放", LAUMA_SKILL.skill_hold_dmg2[s2]);
            },
            C6Sanctuary => {
                // 六命：霜林圣域额外造成元素精通185%的月绽放伤害
                // 额外提升由 ExtraDmgMoonbloomRatioEM 属性控制（苍色祷歌 + 二命）
                builder.add_direct_moonbloom_ratio("六命霜林圣域", 1.85);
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
        let (talent1_active, talent2_mode, skill_res_minus_active, pale_hymn_active, grass_count) = match config {
            CharacterConfig::Lauma { talent1_active, talent2_mode, skill_res_minus_active, pale_hymn_active, grass_count } =>
                (*talent1_active, *talent2_mode, *skill_res_minus_active, *pale_hymn_active, *grass_count),
            _ => (true, 2_usize, true, true, 1.0),
        };

        let (s1, s2, s3) = common_data.get_3_skill();
        
        // E技能：根据技能等级自动计算草水抗性降低（2.5%~40%）
        let skill_res_minus_value = LAUMA_SKILL.skill_res_minus[s2];
        
        // 大招：苍色祷歌伤害提升比例
        let pale_hymn_bloom_ratio = LAUMA_SKILL.burst_bloom_dmg_bonus[s3];
        let pale_hymn_moonbloom_ratio = LAUMA_SKILL.burst_moonbloom_dmg_bonus[s3];

        // 二命 & 六命：苍色祷歌额外提升
        let (c2_bloom_extra_ratio, c2_moonbloom_extra_ratio, c2_moonbloom_dmg_bonus, c6_moonbloom_elevate) = if common_data.constellation >= 6 {
            // C6: C2的绽放500% EM / 月绽放400% EM / 满辉月绽放增伤40% + C6满辉月绽放擢升25%
            (5.0, 4.0, 0.40, 0.25)
        } else if common_data.constellation >= 2 {
            // C2: 绽放500% EM, 月绽放400% EM, 满辉月绽放增伤40%
            (5.0, 4.0, 0.40, 0.0)
        } else {
            (0.0, 0.0, 0.0, 0.0)
        };

        Some(Box::new(LaumaEffect {
            talent1_active,
            talent2_mode,
            skill_res_minus_active,
            skill_res_minus_value,
            pale_hymn_active,
            pale_hymn_bloom_ratio,
            pale_hymn_moonbloom_ratio,
            grass_count,
            c2_bloom_extra_ratio,
            c2_moonbloom_extra_ratio,
            c2_moonbloom_dmg_bonus,
            c6_moonbloom_elevate,
        }))
    }

    fn get_target_function_by_role(role_index: usize, _team: &TeamQuantization, _c: &CharacterCommonData, _w: &WeaponCommonData) -> Box<dyn TargetFunction> {
        Box::new(crate::target_functions::target_functions::dendro::LaumaDefaultTargetFunction)
    }
}
