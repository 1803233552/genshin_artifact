use crate::attribute::{Attribute, AttributeName, AttributeCommon};
use crate::character::character_common_data::CharacterCommonData;
use crate::character::character_sub_stat::CharacterSubStatFamily;
use crate::character::macros::{damage_enum, skill_map};
use crate::character::skill_config::CharacterSkillConfig;
use crate::character::traits::{CharacterSkillMap, CharacterSkillMapItem, CharacterTrait};
use crate::character::{CharacterConfig, CharacterName, CharacterStaticData};
use crate::common::i18n::locale;
use crate::common::item_config_type::{ItemConfig, ItemConfigType};
use crate::common::{ChangeAttribute, Element, SkillType, WeaponType};
use crate::damage::damage_builder::DamageBuilder;
use crate::damage::DamageContext;
use crate::target_functions::target_function::TargetFunctionMetaTrait;
use crate::target_functions::TargetFunction;
use crate::team::TeamQuantization;
use crate::weapon::weapon_common_data::WeaponCommonData;

pub struct OdetteSkillType {
    pub normal_dmg1: [f64; 15],
    pub normal_dmg2: [f64; 15],
    pub normal_dmg3_1: [f64; 15],
    pub normal_dmg3_2: [f64; 15],
    pub normal_dmg4: [f64; 15],
    pub normal_dmg5: [f64; 15],
    pub charged_dmg: [f64; 15],
    pub plunging_dmg: [f64; 15],
    pub plunging_dmg_low: [f64; 15],
    pub plunging_dmg_high: [f64; 15],
    pub skill_dmg: [f64; 15],
    pub coda_continuous_dmg: [f64; 15],
    pub coda_stellarconduct_dmg: [f64; 15],
    pub coda_stellarswirl_dmg: [f64; 15],
    pub plume_dmg: [f64; 15],
    pub plume_stellarconduct_dmg: [f64; 15],
    pub plume_stellarswirl_dmg: [f64; 15],
    pub wing_dmg: [f64; 15],
    pub wing_stellarconduct_dmg: [f64; 15],
    pub wing_stellarswirl_dmg: [f64; 15],
    pub burst_slash_dmg: [f64; 15],
    pub burst_final_dmg: [f64; 15],
    pub snow_swan_dream_bonus: [f64; 15],
}

pub const ODETTE_SKILL: OdetteSkillType = OdetteSkillType {
    normal_dmg1: [0.5186, 0.5608, 0.6030, 0.6633, 0.7055, 0.7537, 0.8201, 0.8864, 0.9527, 1.0251, 1.0974, 1.1698, 1.2422, 1.3145, 1.3869],
    normal_dmg2: [0.5151, 0.5570, 0.5990, 0.6589, 0.7008, 0.7487, 0.8146, 0.8805, 0.9464, 1.0182, 1.0901, 1.1620, 1.2339, 1.3057, 1.3776],
    normal_dmg3_1: [0.3261, 0.3527, 0.3792, 0.4171, 0.4437, 0.4740, 0.5157, 0.5574, 0.5991, 0.6446, 0.6901, 0.7356, 0.7812, 0.8267, 0.8722],
    normal_dmg3_2: [0.3828, 0.4139, 0.4451, 0.4896, 0.5208, 0.5564, 0.6053, 0.6543, 0.7033, 0.7567, 0.8101, 0.8635, 0.9169, 0.9703, 1.0237],
    normal_dmg4: [0.7457, 0.8064, 0.8671, 0.9538, 1.0145, 1.0839, 1.1793, 1.2747, 1.3701, 1.4741, 1.5782, 1.6822, 1.7863, 1.8903, 1.9944],
    normal_dmg5: [0.9021, 0.9756, 1.0490, 1.1539, 1.2273, 1.3112, 1.4266, 1.5420, 1.6574, 1.7833, 1.9091, 2.0350, 2.1609, 2.2868, 2.4127],
    charged_dmg: [1.0741, 1.1616, 1.2490, 1.3739, 1.4613, 1.5613, 1.6986, 1.8360, 1.9734, 2.1233, 2.2732, 2.4231, 2.5729, 2.7228, 2.8727],
    plunging_dmg: [0.6393, 0.6914, 0.7434, 0.8177, 0.8698, 0.9293, 1.0110, 1.0928, 1.1746, 1.2638, 1.3530, 1.4422, 1.5314, 1.6206, 1.7098],
    plunging_dmg_low: [1.2784, 1.3824, 1.4865, 1.6351, 1.7392, 1.8581, 2.0216, 2.1851, 2.3486, 2.5270, 2.7054, 2.8838, 3.0622, 3.2405, 3.4189],
    plunging_dmg_high: [1.5968, 1.7267, 1.8567, 2.0424, 2.1723, 2.3209, 2.5251, 2.7293, 2.9336, 3.1564, 3.3792, 3.6020, 3.8248, 4.0476, 4.2704],
    skill_dmg: [1.0808, 1.1619, 1.2429, 1.3510, 1.4321, 1.5131, 1.6212, 1.7293, 1.8374, 1.9454, 2.0535, 2.1616, 2.2967, 2.4318, 2.5669],
    coda_continuous_dmg: [0.9584, 1.0303, 1.1022, 1.1980, 1.2699, 1.3418, 1.4376, 1.5334, 1.6293, 1.7251, 1.8210, 1.9168, 2.0366, 2.1564, 2.2762],
    coda_stellarconduct_dmg: [3.0576, 3.2869, 3.5162, 3.8220, 4.0513, 4.2806, 4.5864, 4.8922, 5.1979, 5.5037, 5.8094, 6.1152, 6.4974, 6.8796, 7.2618],
    coda_stellarswirl_dmg: [4.5864, 4.9304, 5.2744, 5.7330, 6.0770, 6.4210, 6.8796, 7.3382, 7.7969, 8.2555, 8.7142, 9.1728, 9.7461, 10.3194, 10.8927],
    plume_dmg: [0.4304, 0.4627, 0.4950, 0.5380, 0.5703, 0.6026, 0.6456, 0.6886, 0.7317, 0.7747, 0.8178, 0.8608, 0.9146, 0.9684, 1.0222],
    plume_stellarconduct_dmg: [0.2702, 0.2905, 0.3108, 0.3378, 0.3581, 0.3783, 0.4054, 0.4324, 0.4594, 0.4864, 0.5135, 0.5405, 0.5743, 0.6080, 0.6418],
    plume_stellarswirl_dmg: [0.4053, 0.4357, 0.4661, 0.5066, 0.5370, 0.5674, 0.6079, 0.6484, 0.6890, 0.7295, 0.7700, 0.8106, 0.8612, 0.9119, 0.9625],
    wing_dmg: [0.5146, 0.5532, 0.5918, 0.6433, 0.6819, 0.7205, 0.7720, 0.8234, 0.8749, 0.9264, 0.9778, 1.0293, 1.0936, 1.1579, 1.2223],
    wing_stellarconduct_dmg: [0.3231, 0.3474, 0.3716, 0.4039, 0.4281, 0.4524, 0.4847, 0.5170, 0.5493, 0.5816, 0.6139, 0.6462, 0.6866, 0.7270, 0.7674],
    wing_stellarswirl_dmg: [0.4846, 0.5210, 0.5573, 0.6058, 0.6421, 0.6785, 0.7270, 0.7754, 0.8239, 0.8724, 0.9208, 0.9693, 1.0299, 1.0904, 1.1510],
    burst_slash_dmg: [1.1018, 1.1844, 1.2670, 1.3772, 1.4598, 1.5425, 1.6526, 1.7628, 1.8730, 1.9832, 2.0933, 2.2035, 2.3412, 2.4790, 2.6167],
    burst_final_dmg: [1.7027, 1.8304, 1.9581, 2.1284, 2.2561, 2.3838, 2.5541, 2.7244, 2.8946, 3.0649, 3.2352, 3.4054, 3.6183, 3.8311, 4.0440],
    snow_swan_dream_bonus: [0.14, 0.18, 0.22, 0.26, 0.30, 0.34, 0.38, 0.42, 0.46, 0.50, 0.54, 0.58, 0.62, 0.66, 0.70],
};

pub const ODETTE_STATIC_DATA: CharacterStaticData = CharacterStaticData {
    name: CharacterName::Odette,
    internal_name: "Odette",
    element: Element::Cryo,
    hp: [1011.0, 2621.0, 3488.0, 5219.0, 5834.0, 6713.0, 7533.0, 8421.0, 9036.0, 9932.0, 10547.0, 11453.0, 12068.0, 12981.0, 13903.0],
    atk: [26.07, 67.62, 89.97, 134.62, 150.50, 173.16, 194.33, 217.22, 233.10, 256.19, 272.07, 295.43, 311.31, 334.85, 410.19],
    def: [61.27, 158.92, 211.45, 316.40, 353.73, 406.97, 456.73, 510.53, 547.85, 602.13, 639.46, 694.35, 731.68, 787.0, 842.94],
    sub_stat: CharacterSubStatFamily::CriticalDamage384,
    weapon_type: WeaponType::Sword,
    star: 5,
    skill_name1: locale!(zh_cn: "雪鹄变奏", en: "Snow Swan Variation"),
    skill_name2: locale!(zh_cn: "柔板·幻灵夜舞", en: "Adagio: Phantom Night Dancers"),
    skill_name3: locale!(zh_cn: "疾板·苍羽一梦", en: "Presto: Bluebird Finale"),
    name_locale: locale!(zh_cn: "奥黛塔", en: "Odette"),
};

pub struct OdetteEffect {
    pub radiance_mode: usize,
    pub marvelous_splendor_stacks: usize,
    pub snow_swan_dream: bool,
    pub solo_dance_double: bool,
    pub burst_level: usize,
    pub constellation: usize,
}

impl<A: Attribute> ChangeAttribute<A> for OdetteEffect {
    fn change_attribute(&self, attribute: &mut A) {
        // 星耀祝礼·银晓之舞：每100点攻击力提升0.7%对应星烁反应基础伤害，至多14%。
        let radiance_mode = self.radiance_mode;
        if radiance_mode == 1 || radiance_mode == 2 {
            let target = if radiance_mode == 1 {
                AttributeName::EnhanceStellarConductBase
            } else {
                AttributeName::EnhanceStellarSwirlBase
            };
            attribute.add_edge1(
                AttributeName::ATK,
                target,
                Box::new(|atk, _| (atk / 100.0 * 0.007).min(0.14)),
                Box::new(|grad, atk, _| {
                    let atk_grad = if atk / 100.0 * 0.007 >= 0.14 { 0.0 } else { grad * 0.007 / 100.0 };
                    (atk_grad, 0.0)
                }),
                "奥黛塔天赋：星耀祝礼·银晓之舞",
            );
        }

        // 赤忱者的悲歌：超过1000点的攻击力每100点使星烁反应额外造成原本1.5%的伤害，至多30%。
        attribute.add_edge1(
            AttributeName::ATK,
            AttributeName::StellarGlimmerReactionDamageMultiplier,
            Box::new(|atk, _| (((atk - 1000.0).max(0.0) / 100.0) * 0.015).min(0.30)),
            Box::new(|grad, atk, _| {
                let value = (((atk - 1000.0).max(0.0) / 100.0) * 0.015).min(0.30);
                let atk_grad = if value <= 0.0 || value >= 0.30 { 0.0 } else { grad * 0.015 / 100.0 };
                (atk_grad, 0.0)
            }),
            "奥黛塔天赋：赤忱者的悲歌",
        );

        let max_stacks = if self.constellation >= 1 { 6 } else { 4 };
        let stacks = self.marvelous_splendor_stacks.min(max_stacks);
        if stacks > 0 {
            attribute.set_value_by(
                AttributeName::EnhanceStellarGlimmerReaction,
                "奥黛塔天赋：华彩",
                0.15 * stacks as f64,
            );
            if self.constellation >= 2 {
                attribute.add_atk_percentage("奥黛塔二命：华彩", 0.07 * stacks as f64);
            }
            if self.constellation >= 6 {
                // 华彩影响下擢升25%，奥黛塔自身额外擢升20%。
                attribute.set_value_by(
                    AttributeName::ElevateStellarGlimmerReaction,
                    "奥黛塔六命：华彩",
                    0.45,
                );
            }
        }

        if self.snow_swan_dream {
            attribute.set_value_by(
                AttributeName::EnhanceStellarGlimmerReaction,
                "奥黛塔爆发：雪鹄之梦",
                ODETTE_SKILL.snow_swan_dream_bonus[self.burst_level],
            );
        }

        if self.constellation >= 2 && self.solo_dance_double {
            match self.radiance_mode {
                1 => {
                    attribute.set_value_by(AttributeName::ResMinusCryo, "奥黛塔二命：独舞倒影", 0.20);
                    attribute.set_value_by(AttributeName::ResMinusElectro, "奥黛塔二命：独舞倒影", 0.20);
                }
                2 => {
                    attribute.set_value_by(AttributeName::ResMinusCryo, "奥黛塔二命：独舞倒影", 0.20);
                    attribute.set_value_by(AttributeName::ResMinusAnemo, "奥黛塔二命：独舞倒影", 0.20);
                }
                _ => {}
            }
        }
    }
}

damage_enum!(
    OdetteDamageEnum
    Normal1
    Normal2
    Normal3_1
    Normal3_2
    Normal4
    Normal5
    Charged
    Plunging
    PlungingLow
    PlungingHigh
    Skill
    CodaContinuous
    CodaStellarConduct
    CodaStellarSwirl
    Plume
    PlumeStellarConduct
    PlumeStellarSwirl
    Wing
    WingStellarConduct
    WingStellarSwirl
    BurstSlash
    BurstFinal
    C1StellarConduct
    C1StellarSwirl
    C4StellarConduct
    C4StellarSwirl
);

impl OdetteDamageEnum {
    fn get_element(&self) -> Element {
        use OdetteDamageEnum::*;
        match self {
            Normal1 | Normal2 | Normal3_1 | Normal3_2 | Normal4 | Normal5 | Charged | Plunging | PlungingLow | PlungingHigh => Element::Physical,
            _ => Element::Cryo,
        }
    }

    fn get_skill_type(&self) -> SkillType {
        use OdetteDamageEnum::*;
        match self {
            Normal1 | Normal2 | Normal3_1 | Normal3_2 | Normal4 | Normal5 => SkillType::NormalAttack,
            Charged => SkillType::ChargedAttack,
            Plunging => SkillType::PlungingAttackInAction,
            PlungingLow | PlungingHigh => SkillType::PlungingAttackOnGround,
            BurstSlash | BurstFinal => SkillType::ElementalBurst,
            C4StellarConduct | C4StellarSwirl => SkillType::NoneType,
            _ => SkillType::ElementalSkill,
        }
    }
}

pub struct Odette;

impl CharacterTrait for Odette {
    const STATIC_DATA: CharacterStaticData = ODETTE_STATIC_DATA;
    type SkillType = OdetteSkillType;
    const SKILL: Self::SkillType = ODETTE_SKILL;
    type DamageEnumType = OdetteDamageEnum;
    type RoleEnum = ();

    #[cfg(not(target_family = "wasm"))]
    const SKILL_MAP: CharacterSkillMap = CharacterSkillMap {
        skill1: skill_map!(
            OdetteDamageEnum
            Normal1 locale!(zh_cn: "一段伤害", en: "1-Hit DMG")
            Normal2 locale!(zh_cn: "二段伤害", en: "2-Hit DMG")
            Normal3_1 locale!(zh_cn: "三段伤害-1", en: "3-Hit DMG-1")
            Normal3_2 locale!(zh_cn: "三段伤害-2", en: "3-Hit DMG-2")
            Normal4 locale!(zh_cn: "四段伤害", en: "4-Hit DMG")
            Normal5 locale!(zh_cn: "五段伤害", en: "5-Hit DMG")
            Charged locale!(zh_cn: "重击伤害", en: "Charged Attack DMG")
            Plunging locale!(zh_cn: "下坠期间伤害", en: "Plunging DMG")
            PlungingLow locale!(zh_cn: "低空坠地冲击伤害", en: "Low Plunging DMG")
            PlungingHigh locale!(zh_cn: "高空坠地冲击伤害", en: "High Plunging DMG")
        ),
        skill2: skill_map!(
            OdetteDamageEnum
            Skill locale!(zh_cn: "技能伤害", en: "Skill DMG")
            CodaContinuous locale!(zh_cn: "破晓终奏持续伤害", en: "Coda at Dawn's Tolling Continuous DMG")
            CodaStellarConduct locale!(zh_cn: "破晓终奏·星超导伤害", en: "Coda at Dawn's Tolling Stellar-Conduct DMG")
            CodaStellarSwirl locale!(zh_cn: "破晓终奏·星扩散伤害", en: "Coda at Dawn's Tolling Stellar Swirl DMG")
            Plume locale!(zh_cn: "拂羽舞步伤害", en: "Plume Dance Move DMG")
            PlumeStellarConduct locale!(zh_cn: "拂羽舞步·星超导伤害", en: "Plume Dance Move Stellar-Conduct DMG")
            PlumeStellarSwirl locale!(zh_cn: "拂羽舞步·星扩散伤害", en: "Plume Dance Move Stellar Swirl DMG")
            Wing locale!(zh_cn: "旋翼舞步伤害", en: "Wing Dance Move DMG")
            WingStellarConduct locale!(zh_cn: "旋翼舞步·星超导伤害", en: "Wing Dance Move Stellar-Conduct DMG")
            WingStellarSwirl locale!(zh_cn: "旋翼舞步·星扩散伤害", en: "Wing Dance Move Stellar Swirl DMG")
            C1StellarConduct locale!(zh_cn: "一命额外星超导伤害", en: "C1 Additional Stellar-Conduct DMG")
            C1StellarSwirl locale!(zh_cn: "一命额外星扩散伤害", en: "C1 Additional Stellar Swirl DMG")
        ),
        skill3: skill_map!(
            OdetteDamageEnum
            BurstSlash locale!(zh_cn: "斩击伤害（3段）", en: "Slash DMG (3 Hits)")
            BurstFinal locale!(zh_cn: "斩击最终段伤害", en: "Final Slash DMG")
            C4StellarConduct locale!(zh_cn: "四命协同·星超导伤害", en: "C4 Coordinated Stellar-Conduct DMG")
            C4StellarSwirl locale!(zh_cn: "四命协同·星扩散伤害", en: "C4 Coordinated Stellar Swirl DMG")
        ),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG_DATA: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "radiance_mode",
            title: locale!(zh_cn: "辉映状态", en: "Radiance State"),
            config: ItemConfigType::Option { options: "无,星超导,星扩散", default: 1 },
        },
        ItemConfig {
            name: "marvelous_splendor_stacks",
            title: locale!(zh_cn: "华彩层数", en: "Marvelous Splendor Stacks"),
            config: ItemConfigType::Int { min: 0, max: 6, default: 6 },
        },
        ItemConfig {
            name: "snow_swan_dream",
            title: locale!(zh_cn: "雪鹄之梦生效", en: "Snow Swan's Dream Active"),
            config: ItemConfigType::Bool { default: true },
        },
        ItemConfig {
            name: "solo_dance_double",
            title: locale!(zh_cn: "独舞倒影在场", en: "Solo Dance Double on Field"),
            config: ItemConfigType::Bool { default: true },
        },
    ]);

    #[cfg(not(target_family = "wasm"))]
    const CONFIG_SKILL: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "polestar_field_stacks",
            title: locale!(
                zh_cn: "极星辉域层数",
                en: "Polestar Field Stacks"
            ),
            config: ItemConfigType::Float { min: 0.0, max: 12.0, default: 0.0 },
        },
    ]);

    fn damage_internal<D: DamageBuilder>(context: &DamageContext<'_, D::AttributeType>, s: usize, config: &CharacterSkillConfig, fumo: Option<Element>) -> D::Result {
        let s: OdetteDamageEnum = num::FromPrimitive::from_usize(s).unwrap();
        let (s1, s2, s3) = context.character_common_data.get_3_skill();
        let polestar_field_stacks = match *config {
            CharacterSkillConfig::Odette { polestar_field_stacks } => polestar_field_stacks,
            _ => 0.0,
        };
        // 星超导基础倍率随极星辉域层数提升。
        let stellarconduct_base = match polestar_field_stacks.round().clamp(0.0, 12.0) as usize {
            0 => 1.00,
            1 => 1.45,
            2 => 1.50,
            3 => 1.54,
            4 => 1.60,
            5 => 1.64,
            6 => 1.70,
            7 => 1.75,
            8 => 1.79,
            9 => 1.85,
            10 => 1.89,
            11 => 1.95,
            _ => 2.00,
        };
        use OdetteDamageEnum::*;

        let mut builder = D::new();
        match s {
            Normal1 => builder.add_atk_ratio("一段伤害", ODETTE_SKILL.normal_dmg1[s1]),
            Normal2 => builder.add_atk_ratio("二段伤害", ODETTE_SKILL.normal_dmg2[s1]),
            Normal3_1 => builder.add_atk_ratio("三段伤害-1", ODETTE_SKILL.normal_dmg3_1[s1]),
            Normal3_2 => builder.add_atk_ratio("三段伤害-2", ODETTE_SKILL.normal_dmg3_2[s1]),
            Normal4 => builder.add_atk_ratio("四段伤害", ODETTE_SKILL.normal_dmg4[s1]),
            Normal5 => builder.add_atk_ratio("五段伤害", ODETTE_SKILL.normal_dmg5[s1]),
            Charged => builder.add_atk_ratio("重击伤害", ODETTE_SKILL.charged_dmg[s1]),
            Plunging => builder.add_atk_ratio("下坠期间伤害", ODETTE_SKILL.plunging_dmg[s1]),
            PlungingLow => builder.add_atk_ratio("低空坠地冲击伤害", ODETTE_SKILL.plunging_dmg_low[s1]),
            PlungingHigh => builder.add_atk_ratio("高空坠地冲击伤害", ODETTE_SKILL.plunging_dmg_high[s1]),
            Skill => builder.add_atk_ratio("柔板·幻灵夜舞", ODETTE_SKILL.skill_dmg[s2]),
            CodaContinuous => builder.add_atk_ratio("破晓终奏持续伤害", ODETTE_SKILL.coda_continuous_dmg[s2]),
            CodaStellarConduct => {
                builder.add_direct_stellarconduct_base_bonus("极星辉域层数", stellarconduct_base - 1.0);
                builder.add_direct_stellarconduct_ratio("破晓终奏·星超导", ODETTE_SKILL.coda_stellarconduct_dmg[s2]);
            }
            CodaStellarSwirl => builder.add_direct_stellarswirl_ratio("破晓终奏·星扩散", ODETTE_SKILL.coda_stellarswirl_dmg[s2]),
            Plume => builder.add_atk_ratio("拂羽舞步", ODETTE_SKILL.plume_dmg[s2]),
            PlumeStellarConduct => {
                builder.add_direct_stellarconduct_base_bonus("极星辉域层数", stellarconduct_base - 1.0);
                builder.add_direct_stellarconduct_ratio("拂羽舞步·星超导", ODETTE_SKILL.plume_stellarconduct_dmg[s2]);
            }
            PlumeStellarSwirl => builder.add_direct_stellarswirl_ratio("拂羽舞步·星扩散", ODETTE_SKILL.plume_stellarswirl_dmg[s2]),
            Wing => builder.add_atk_ratio("旋翼舞步", ODETTE_SKILL.wing_dmg[s2]),
            WingStellarConduct => {
                builder.add_direct_stellarconduct_base_bonus("极星辉域层数", stellarconduct_base - 1.0);
                builder.add_direct_stellarconduct_ratio("旋翼舞步·星超导", ODETTE_SKILL.wing_stellarconduct_dmg[s2]);
            }
            WingStellarSwirl => builder.add_direct_stellarswirl_ratio("旋翼舞步·星扩散", ODETTE_SKILL.wing_stellarswirl_dmg[s2]),
            BurstSlash => builder.add_atk_ratio("爆发斩击（3段）", ODETTE_SKILL.burst_slash_dmg[s3] * 3.0),
            BurstFinal => builder.add_atk_ratio("爆发最终斩击", ODETTE_SKILL.burst_final_dmg[s3]),
            C1StellarConduct => {
                builder.add_direct_stellarconduct_base_bonus("极星辉域层数", stellarconduct_base - 1.0);
                builder.add_direct_stellarconduct_ratio("一命额外星超导", 3.0);
            }
            C1StellarSwirl => builder.add_direct_stellarswirl_ratio("一命额外星扩散", 4.5),
            C4StellarConduct => {
                builder.add_direct_stellarconduct_base_bonus("极星辉域层数", stellarconduct_base - 1.0);
                builder.add_direct_stellarconduct_ratio("四命协同星超导", 0.66);
            }
            C4StellarSwirl => builder.add_direct_stellarswirl_ratio("四命协同星扩散", 0.99),
        }

        builder.damage(
            context.attribute,
            context.enemy,
            s.get_element(),
            s.get_skill_type(),
            context.character_common_data.level,
            fumo,
        )
    }

    fn new_effect<A: Attribute>(common_data: &CharacterCommonData, config: &CharacterConfig) -> Option<Box<dyn ChangeAttribute<A>>> {
        let (radiance_mode, marvelous_splendor_stacks, snow_swan_dream, solo_dance_double) = match config {
            CharacterConfig::Odette { radiance_mode, marvelous_splendor_stacks, snow_swan_dream, solo_dance_double } => {
                (*radiance_mode, *marvelous_splendor_stacks, *snow_swan_dream, *solo_dance_double)
            }
            _ => (1, 4, true, true),
        };
        let (_, _, burst_level) = common_data.get_3_skill();
        Some(Box::new(OdetteEffect {
            radiance_mode: radiance_mode.min(2),
            marvelous_splendor_stacks,
            snow_swan_dream,
            solo_dance_double,
            burst_level,
            constellation: common_data.constellation.max(0) as usize,
        }))
    }

    fn get_target_function_by_role(_role_index: usize, _team: &TeamQuantization, _c: &CharacterCommonData, _w: &WeaponCommonData) -> Box<dyn TargetFunction> {
        Box::new(crate::target_functions::target_functions::cryo::odette_default::OdetteDefaultTargetFunction)
    }
}
