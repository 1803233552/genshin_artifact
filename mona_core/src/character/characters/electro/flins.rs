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

pub struct FlinsSkillType {
    pub normal_dmg1: [f64; 15],
    pub normal_dmg2: [f64; 15],
    pub normal_dmg3: [f64; 15],
    pub normal_dmg4: [f64; 15],
    pub normal_dmg5: [f64; 15],
    pub charged_dmg: [f64; 15],
    pub plunging_dmg1: [f64; 15],
    pub plunging_dmg2: [f64; 15],
    pub plunging_dmg3: [f64; 15],
    
    // 幽焰显迹模式攻击倍率
    pub flame_normal_dmg1: [f64; 15],
    pub flame_normal_dmg2: [f64; 15],
    pub flame_normal_dmg3: [f64; 15],
    pub flame_normal_dmg4: [f64; 15],
    pub flame_normal_dmg5: [f64; 15],
    pub flame_charged_dmg: [f64; 15],
    
    // 元素战技：北国枪阵
    pub northland_spearstorm_dmg: [f64; 15],
    
    // 元素爆发：旧仪·夜客致访
    pub burst_initial_dmg: [f64; 15],
    pub burst_middle_moonelectro_dmg: [f64; 15],
    pub burst_final_moonelectro_dmg: [f64; 15],
    
    // 特殊元素爆发：雷霆交响
    pub symphony_moonelectro_dmg: [f64; 15],
    pub symphony_extra_moonelectro_dmg: [f64; 15],  // 雷霆交响额外伤害（满辉时）
}

pub const FLINS_SKILL: FlinsSkillType = FlinsSkillType {
    // Pocztowy Demonspear - Normal Attack
    normal_dmg1: [0.4473, 0.4837, 0.5201, 0.5721, 0.6085, 0.6501, 0.7073, 0.7645, 0.8217, 0.8841, 0.9465, 1.0089, 1.0713, 1.1338, 1.1962],
    normal_dmg2: [0.4515, 0.4882, 0.5250, 0.5775, 0.6142, 0.6562, 0.7140, 0.7717, 0.8295, 0.8925, 0.9555, 1.0185, 1.0815, 1.1445, 1.2075],
    normal_dmg3: [0.5592, 0.6047, 0.6502, 0.7153, 0.7608, 0.8128, 0.8843, 0.9558, 1.0274, 1.1054, 1.1834, 1.2614, 1.3395, 1.4175, 1.4955],
    normal_dmg4: [0.3204, 0.3465, 0.3725, 0.4098, 0.4359, 0.4657, 0.5067, 0.5476, 0.5886, 0.6333, 0.6780, 0.7227, 0.7674, 0.8121, 0.8569],
    normal_dmg5: [0.7679, 0.8305, 0.8930, 0.9823, 1.0448, 1.1162, 1.2144, 1.3127, 1.4109, 1.5180, 1.6252, 1.7323, 1.8395, 1.9467, 2.0538],
    charged_dmg: [1.0303, 1.1141, 1.1980, 1.3178, 1.4017, 1.4975, 1.6293, 1.7611, 1.8928, 2.0366, 2.1804, 2.3241, 2.4679, 2.6116, 2.7554],
    plunging_dmg1: [0.6393, 0.6914, 0.7434, 0.8177, 0.8698, 0.9293, 1.0112, 1.0931, 1.1750, 1.2638, 1.3526, 1.4414, 1.5302, 1.6190, 1.7098],
    plunging_dmg2: [1.2784, 1.3824, 1.4865, 1.6351, 1.7392, 1.8581, 2.0216, 2.1851, 2.3486, 2.5270, 2.7054, 2.8838, 3.0622, 3.2405, 3.4189],
    plunging_dmg3: [1.5968, 1.7267, 1.8567, 2.0424, 2.1723, 2.3209, 2.5251, 2.7293, 2.9336, 3.1564, 3.3792, 3.6020, 3.8248, 4.0476, 4.2704],
    
    // Manifest Flame Form - Enhanced Normal Attacks
    flame_normal_dmg1: [0.5825, 0.6262, 0.6699, 0.7281, 0.7718, 0.8155, 0.8737, 0.9320, 0.9902, 1.0485, 1.1067, 1.1650, 1.2378, 1.3106, 1.3834],
    flame_normal_dmg2: [0.5880, 0.6321, 0.6762, 0.7350, 0.7791, 0.8232, 0.8820, 0.9408, 0.9996, 1.0584, 1.1172, 1.1760, 1.2494, 1.3229, 1.3964],
    flame_normal_dmg3: [0.7283, 0.7829, 0.8375, 0.9103, 0.9649, 1.0196, 1.0924, 1.1652, 1.2380, 1.3109, 1.3837, 1.4565, 1.5475, 1.6386, 1.7296],
    flame_normal_dmg4: [0.4173, 0.4485, 0.4798, 0.5216, 0.5529, 0.5842, 0.6259, 0.6676, 0.7093, 0.7511, 0.7928, 0.8345, 0.8867, 0.9388, 0.9910],
    flame_normal_dmg5: [1.0001, 1.0751, 1.1501, 1.2501, 1.3251, 1.4002, 1.5002, 1.6002, 1.7002, 1.8002, 1.9002, 2.0002, 2.1252, 2.2503, 2.3753],
    flame_charged_dmg: [1.1496, 1.2358, 1.3220, 1.4370, 1.5232, 1.6094, 1.7244, 1.8394, 1.9543, 2.0693, 2.1842, 2.2992, 2.4429, 2.5866, 2.7303],
    
    // Elemental Skill: Northland Spearstorm
    northland_spearstorm_dmg: [1.7840, 1.9178, 2.0516, 2.2300, 2.3638, 2.4976, 2.6760, 2.8544, 3.0328, 3.2112, 3.3896, 3.5680, 3.7910, 4.0140, 4.2370],
    
    // Elemental Burst: Ancient Ritual: Cometh the Night
    burst_initial_dmg: [2.5984, 2.7933, 2.9882, 3.2480, 3.4429, 3.6378, 3.8976, 4.1574, 4.4173, 4.6771, 4.9370, 5.1968, 5.5216, 5.8464, 6.1712],
    burst_middle_moonelectro_dmg: [0.1624, 0.1746, 0.1868, 0.2030, 0.2152, 0.2274, 0.2436, 0.2598, 0.2761, 0.2923, 0.3086, 0.3248, 0.3451, 0.3654, 0.3857],
    burst_final_moonelectro_dmg: [1.1693, 1.2570, 1.3447, 1.4616, 1.5493, 1.6370, 1.7539, 1.8708, 1.9878, 2.1047, 2.2216, 2.3386, 2.4847, 2.6309, 2.7770],
    
    // Elemental Burst: Thunderous Symphony (Special)
    symphony_moonelectro_dmg: [0.7146, 0.7682, 0.8217, 0.8932, 0.9468, 1.0004, 1.0718, 1.1433, 1.2148, 1.2862, 1.3577, 1.4291, 1.5184, 1.6078, 1.6971],
    symphony_extra_moonelectro_dmg: [1.0394, 1.1173, 1.1953, 1.2992, 1.3772, 1.4551, 1.5590, 1.6630, 1.7669, 1.8708, 1.9748, 2.0787, 2.2086, 2.3386, 2.4685],
};

pub const FLINS_STATIC_DATA: CharacterStaticData = CharacterStaticData {
    name: CharacterName::Flins,
    internal_name: "Flins",
    element: Element::Electro,
    hp: [972.0, 2522.0, 3356.0, 5022.0, 5614.0, 6459.0, 7249.0, 8103.0, 8695.0, 9557.0, 10149.0, 11020.0, 11613.0, 12491.0, 13379.0],
    atk: [27.0, 71.0, 94.0, 141.0, 158.0, 182.0, 204.0, 228.0, 245.0, 269.0, 286.0, 310.0, 327.0, 352.0, 431.0],
    def: [63.0, 163.0, 217.0, 325.0, 363.0, 418.0, 469.0, 524.0, 563.0, 619.0, 657.0, 713.0, 752.0, 809.0, 866.0],
    sub_stat: CharacterSubStatFamily::CriticalDamage384,
    weapon_type: WeaponType::Polearm,
    star: 5,
    skill_name1: locale!(zh_cn: "普通攻击·扈圣魔枪", en: "Normal Attack: Pocztowy Demonspear"),
    skill_name2: locale!(zh_cn: "古律·孤灯遗秘", en: "Ancient Rite: Arcane Light"),
    skill_name3: locale!(zh_cn: "旧仪·夜客致访", en: "Ancient Ritual: Cometh the Night"),
    name_locale: locale!(zh_cn: "菲林斯", en: "Flins")
};

pub struct FlinsEffect {
    pub talent1_active: bool,  // 月兆祝赐·旧世潜藏：月感电基础伤害提升
    pub full_moon: bool,       // 月兆·满辉：天赋2、二命、六命的前置条件
    pub talent3_em_rate: f64,  // 幽焰的呢喃：基于攻击力的8%提升元素精通
    pub talent3_em_cap: f64,   // 幽焰的呢喃：元素精通上限（基础160，四命220）
    pub c2_res_down: f64,      // 二命：满辉状态雷抗降低25%
    pub c4_atk_bonus: f64,     // 四命：攻击力提升20%
    pub c6_moonelectro_bonus: f64, // 六命：月感电伤害擢升35%(菲林斯自己)
    pub c6_team_moonelectro_bonus: f64, // 六命满辉：队伍月感电伤害擢升10%
}

impl<A: Attribute> ChangeAttribute<A> for FlinsEffect {
    fn change_attribute(&self, attribute: &mut A) {
        // 天赋1：月兆祝赐·旧世潜藏 - 基于攻击力提升月感电基础伤害
        // 每100点攻击力提升0.7%，至多14%
        if self.talent1_active {
            attribute.add_edge1(
                AttributeName::ATK,
                AttributeName::EnhanceMoonelectroBase,
                Box::new(move |atk, _| {
                    let bonus_per_100_atk = 0.007;
                    let max_bonus = 0.14;
                    (atk / 100.0 * bonus_per_100_atk).min(max_bonus)
                }),
                Box::new(move |grad, atk, _enhance| {
                    let bonus_per_100_atk = 0.007;
                    let max_bonus = 0.14;
                    let current_bonus = (atk / 100.0 * bonus_per_100_atk).min(max_bonus);
                    let atk_grad = if current_bonus >= max_bonus { 0.0 } else { grad * bonus_per_100_atk / 100.0 };
                    (atk_grad, 0.0)
                }),
                "月兆祝赐·旧世潜藏"
            );
        }
        
        // 天赋2：寒冬的交响 - 满辉状态月感电伤害提升20%
        if self.full_moon {
            attribute.set_value_by(AttributeName::EnhanceMoonelectro, "寒冬的交响", 0.20);
        }
        
        // 天赋3：幽焰的呢喃 - 基于攻击力的8%提升元素精通，上限160
        // 使用隔离属性避免与赤沙之杖等武器的循环依赖
        if self.talent3_em_rate > 0.0 {
            let em_rate = self.talent3_em_rate;
            let em_cap = self.talent3_em_cap;
            attribute.add_edge1(
                AttributeName::ATKExcludingSecondaryConversion,
                AttributeName::ElementalMasteryExtra,
                Box::new(move |atk, _| {
                    let em_bonus = atk * em_rate;
                    em_bonus.min(em_cap)
                }),
                Box::new(move |grad, atk, _em| {
                    let em_bonus = atk * em_rate;
                    let atk_grad = if em_bonus >= em_cap { 0.0 } else { grad * em_rate };
                    (atk_grad, 0.0)
                }),
                "幽焰的呢喃"
            );
        }
        
        // 二命：渡越魍魉之墙 - 满辉状态雷抗降低25%
        if self.c2_res_down > 0.0 {
            attribute.set_value_by(AttributeName::ResMinusElectro, "渡越魍魉之墙", self.c2_res_down);
        }
        
        // 四命：荒山嘶啭之夜 - 攻击力提升20%
        if self.c4_atk_bonus > 0.0 {
            attribute.set_value_by(AttributeName::ATKPercentage, "荒山嘶啭之夜", self.c4_atk_bonus);
        }
        
        // 六命：歌与亡者之舞 - 月感电伤害擢升35%
        if self.c6_moonelectro_bonus > 0.0 {
            attribute.set_value_by(AttributeName::ElevateMoonelectro, "歌与亡者之舞", self.c6_moonelectro_bonus);
        }
        
        // 六命满辉：队伍中附近的所有角色造成的月感电反应伤害擢升10%
        if self.c6_team_moonelectro_bonus > 0.0 {
            attribute.set_value_by(AttributeName::ElevateMoonelectro, "歌与亡者之舞·满辉", self.c6_team_moonelectro_bonus);
        }
    }
}

damage_enum!(
    FlinsDamageEnum
    Normal1
    Normal2
    Normal3
    Normal4
    Normal5
    Charged
    Plunging1
    Plunging2
    Plunging3
    FlameNormal1
    FlameNormal2
    FlameNormal3
    FlameNormal4
    FlameNormal5
    FlameCharged
    NorthlandSpearstorm
    BurstInitial
    BurstMiddleMoonelectro
    BurstFinalMoonelectro
    SymphonyMoonelectro
    SymphonyExtraMoonelectro
    C2Moonelectro
);

impl FlinsDamageEnum {
    pub fn get_element(&self) -> Element {
        use FlinsDamageEnum::*;
        match *self {
            Normal1 | Normal2 | Normal3 | Normal4 | Normal5 | Charged | Plunging1 | Plunging2 | Plunging3 => Element::Physical,
            _ => Element::Electro,
        }
    }

    pub fn get_skill_type(&self) -> SkillType {
        use FlinsDamageEnum::*;
        match *self {
            Normal1 | Normal2 | Normal3 | Normal4 | Normal5 | FlameNormal1 | FlameNormal2 | FlameNormal3 | FlameNormal4 | FlameNormal5 => SkillType::NormalAttack,
            Charged | FlameCharged => SkillType::ChargedAttack,
            Plunging1 => SkillType::PlungingAttackInAction,
            Plunging2 | Plunging3 => SkillType::PlungingAttackOnGround,
            NorthlandSpearstorm => SkillType::ElementalSkill,
            BurstInitial | BurstMiddleMoonelectro | BurstFinalMoonelectro | SymphonyMoonelectro | SymphonyExtraMoonelectro | C2Moonelectro => SkillType::ElementalBurst,
        }
    }
}

pub struct Flins;

impl CharacterTrait for Flins {
    const STATIC_DATA: CharacterStaticData = FLINS_STATIC_DATA;
    type SkillType = FlinsSkillType;
    const SKILL: Self::SkillType = FLINS_SKILL;
    type DamageEnumType = FlinsDamageEnum;
    type RoleEnum = ();

    #[cfg(not(target_family = "wasm"))]
    const SKILL_MAP: CharacterSkillMap = CharacterSkillMap {
        skill1: skill_map!(
            FlinsDamageEnum
            Normal1 locale!(zh_cn: "一段伤害", en: "1-Hit DMG")
            Normal2 locale!(zh_cn: "二段伤害", en: "2-Hit DMG")
            Normal3 locale!(zh_cn: "三段伤害", en: "3-Hit DMG")
            Normal4 locale!(zh_cn: "四段伤害·单次", en: "4-Hit DMG (Single)")
            Normal5 locale!(zh_cn: "五段伤害", en: "5-Hit DMG")
            Charged locale!(zh_cn: "重击伤害", en: "Charged Attack DMG")
            Plunging1 locale!(zh_cn: "下坠期间伤害", en: "Plunging DMG")
            Plunging2 locale!(zh_cn: "低空坠地冲击伤害", en: "Low Plunging DMG")
            Plunging3 locale!(zh_cn: "高空坠地冲击伤害", en: "High Plunging DMG")
        ),
        skill2: skill_map!(
            FlinsDamageEnum
            FlameNormal1 locale!(zh_cn: "幽焰·一段伤害", en: "Flame 1-Hit DMG")
            FlameNormal2 locale!(zh_cn: "幽焰·二段伤害", en: "Flame 2-Hit DMG")
            FlameNormal3 locale!(zh_cn: "幽焰·三段伤害", en: "Flame 3-Hit DMG")
            FlameNormal4 locale!(zh_cn: "幽焰·四段伤害·单次", en: "Flame 4-Hit DMG (Single)")
            FlameNormal5 locale!(zh_cn: "幽焰·五段伤害", en: "Flame 5-Hit DMG")
            FlameCharged locale!(zh_cn: "幽焰·重击伤害", en: "Flame Charged Attack DMG")
            NorthlandSpearstorm locale!(zh_cn: "北国枪阵伤害", en: "Northland Spearstorm DMG")
            C2Moonelectro locale!(zh_cn: "二命月感电伤害", en: "C2 Lunar-Charged DMG")
        ),
        skill3: skill_map!(
            FlinsDamageEnum
            BurstInitial locale!(zh_cn: "技能初始伤害", en: "Initial Skill DMG")
            BurstMiddleMoonelectro locale!(zh_cn: "中间段月感电伤害", en: "Middle Phase Lunar-Charged DMG")
            BurstFinalMoonelectro locale!(zh_cn: "最终段月感电伤害", en: "Final Phase Lunar-Charged DMG")
            SymphonyMoonelectro locale!(zh_cn: "雷霆交响月感电伤害", en: "Symphony Lunar-Charged DMG")
            SymphonyExtraMoonelectro locale!(zh_cn: "雷霆交响额外伤害", en: "Symphony Extra DMG")
        )
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG_DATA: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "talent1_active",
            title: locale!(
                zh_cn: "月兆祝赐·旧世潜藏",
                en: "Moonsign Benediction Active"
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
        }
    ]);

    #[cfg(not(target_family = "wasm"))]
    const CONFIG_SKILL: Option<&'static [ItemConfig]> = None;

    fn damage_internal<D: DamageBuilder>(context: &DamageContext<'_, D::AttributeType>, s: usize, config: &CharacterSkillConfig, fumo: Option<Element>) -> D::Result {
        let s: FlinsDamageEnum = num::FromPrimitive::from_usize(s).unwrap();
        let (s1, s2, s3) = context.character_common_data.get_3_skill();

        use FlinsDamageEnum::*;
        let ratio = match s {
            Normal1 => FLINS_SKILL.normal_dmg1[s1],
            Normal2 => FLINS_SKILL.normal_dmg2[s1],
            Normal3 => FLINS_SKILL.normal_dmg3[s1],
            Normal4 => FLINS_SKILL.normal_dmg4[s1],
            Normal5 => FLINS_SKILL.normal_dmg5[s1],
            Charged => FLINS_SKILL.charged_dmg[s1],
            Plunging1 => FLINS_SKILL.plunging_dmg1[s1],
            Plunging2 => FLINS_SKILL.plunging_dmg2[s1],
            Plunging3 => FLINS_SKILL.plunging_dmg3[s1],
            FlameNormal1 => FLINS_SKILL.flame_normal_dmg1[s1],
            FlameNormal2 => FLINS_SKILL.flame_normal_dmg2[s1],
            FlameNormal3 => FLINS_SKILL.flame_normal_dmg3[s1],
            FlameNormal4 => FLINS_SKILL.flame_normal_dmg4[s1],
            FlameNormal5 => FLINS_SKILL.flame_normal_dmg5[s1],
            FlameCharged => FLINS_SKILL.flame_charged_dmg[s1],
            NorthlandSpearstorm => FLINS_SKILL.northland_spearstorm_dmg[s2],
            BurstInitial => FLINS_SKILL.burst_initial_dmg[s3],
            BurstMiddleMoonelectro => FLINS_SKILL.burst_middle_moonelectro_dmg[s3],
            BurstFinalMoonelectro => FLINS_SKILL.burst_final_moonelectro_dmg[s3],
            SymphonyMoonelectro => FLINS_SKILL.symphony_moonelectro_dmg[s3],
            SymphonyExtraMoonelectro => FLINS_SKILL.symphony_extra_moonelectro_dmg[s3],
            C2Moonelectro => 0.50, // 二命：50%攻击力月感电伤害
        };

        let mut builder = D::new();
        
        // 对于月感电技能，使用直伤月感电计算
        match s {
            BurstMiddleMoonelectro | BurstFinalMoonelectro | SymphonyMoonelectro | SymphonyExtraMoonelectro | C2Moonelectro => {
                builder.add_direct_moonelectro_ratio("月感电伤害", ratio);
            },
            _ => {
                builder.add_atk_ratio("技能倍率", ratio);
            }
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
        let (talent1_active, full_moon) = match config {
            CharacterConfig::Flins { talent1_active, full_moon } => (*talent1_active, *full_moon),
            _ => (true, true),
        };

        // 天赋3：幽焰的呢喃 - 基于攻击力的8%提升元素精通，上限160
        // 四命强化为10%，上限220
        let (talent3_em_rate, talent3_em_cap) = if common_data.constellation >= 4 {
            (0.10, 220.0)
        } else {
            (0.08, 160.0)
        };
        
        // 二命：渡越魍魉之墙 - 满辉状态雷抗降低25%（自动在满辉+二命时触发）
        let c2_res_down = if common_data.constellation >= 2 && full_moon { 0.25 } else { 0.0 };
        
        // 四命：荒山嘶啭之夜 - 攻击力提升20%
        let c4_atk_bonus = if common_data.constellation >= 4 { 0.20 } else { 0.0 };
        
        // 六命：歌与亡者之舞 - 月感电伤害擢升35%
        let c6_moonelectro_bonus = if common_data.constellation >= 6 { 0.35 } else { 0.0 };
        
        // 六命满辉：队伍中附近的所有角色造成的月感电反应伤害擢升10%
        let c6_team_moonelectro_bonus = if common_data.constellation >= 6 && full_moon { 0.10 } else { 0.0 };

        Some(Box::new(FlinsEffect {
            talent1_active,
            full_moon,
            talent3_em_rate,
            talent3_em_cap,
            c2_res_down,
            c4_atk_bonus,
            c6_moonelectro_bonus,
            c6_team_moonelectro_bonus,
        }))
    }

    fn get_target_function_by_role(role_index: usize, _team: &TeamQuantization, _c: &CharacterCommonData, _w: &WeaponCommonData) -> Box<dyn TargetFunction> {
        Box::new(crate::target_functions::target_functions::electro::flins_default::FlinsDefaultTargetFunction {
            full_moon: true
        })
    }
}