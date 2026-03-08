use crate::attribute::{Attribute, AttributeName, AttributeCommon};
use crate::character::{CharacterConfig, CharacterName, CharacterStaticData};
use crate::character::character_common_data::CharacterCommonData;
use crate::character::character_sub_stat::CharacterSubStatFamily;
use crate::character::macros::{damage_enum, skill_map};
use crate::character::skill_config::CharacterSkillConfig;
use crate::character::traits::{CharacterSkillMap, CharacterSkillMapItem, CharacterTrait};
use crate::common::{ChangeAttribute, Element, SkillType, WeaponType};
use crate::common::i18n::locale;
use crate::common::item_config_type::{ItemConfig, ItemConfigType};
use crate::damage::damage_builder::DamageBuilder;
use crate::damage::DamageContext;
use crate::target_functions::TargetFunction;
use crate::team::TeamQuantization;
use crate::weapon::weapon_common_data::WeaponCommonData;

pub struct VarkaSkillType {
    pub normal_dmg1: [f64; 15],
    pub normal_dmg2_1: [f64; 15],
    pub normal_dmg2_2: [f64; 15],
    pub normal_dmg3_1: [f64; 15],
    pub normal_dmg3_2: [f64; 15],
    pub normal_dmg4_1: [f64; 15],
    pub normal_dmg4_2: [f64; 15],
    pub normal_dmg5_1: [f64; 15],
    pub normal_dmg5_2: [f64; 15],
    pub charged_dmg1: [f64; 15],
    pub charged_dmg2: [f64; 15],
    pub plunging_dmg: [f64; 15],
    pub plunging_dmg_low: [f64; 15],
    pub plunging_dmg_high: [f64; 15],

    pub e_dmg: [f64; 15],
    pub mode_normal_dmg1: [f64; 15],
    pub mode_normal_dmg2_1: [f64; 15],
    pub mode_normal_dmg2_2: [f64; 15],
    pub mode_normal_dmg3_1: [f64; 15],
    pub mode_normal_dmg3_2: [f64; 15],
    pub mode_normal_dmg4_1: [f64; 15],
    pub mode_normal_dmg4_2: [f64; 15],
    pub mode_normal_dmg5_1: [f64; 15],
    pub mode_normal_dmg5_2: [f64; 15],
    pub mode_charged_dmg1: [f64; 15],
    pub mode_charged_dmg2: [f64; 15],
    pub special_e_dmg1: [f64; 15],
    pub special_e_dmg2: [f64; 15],
    pub azure_bite_dmg1: [f64; 15],
    pub azure_bite_dmg2: [f64; 15],

    pub q_dmg1: [f64; 15],
    pub q_dmg2: [f64; 15],
}

pub const VARKA_SKILL: VarkaSkillType = VarkaSkillType {
    normal_dmg1: [0.6546, 0.7079, 0.7612, 0.8373, 0.8906, 0.9515, 1.0352, 1.1189, 1.2026, 1.294, 1.3853, 1.4767, 1.568, 1.6593, 1.7507],
    normal_dmg2_1: [0.2399, 0.2594, 0.2789, 0.3068, 0.3264, 0.3487, 0.3794, 0.410, 0.4407, 0.4742, 0.5077, 0.5411, 0.5746, 0.6081, 0.6416],
    normal_dmg2_2: [0.4455, 0.4818, 0.5180, 0.5698, 0.6061, 0.6475, 0.7045, 0.7615, 0.8185, 0.8806, 0.9428, 1.0050, 1.0671, 1.1293, 1.1915],
    normal_dmg3_1: [0.3244, 0.3508, 0.3772, 0.4149, 0.4413, 0.4715, 0.5129, 0.5544, 0.5959, 0.6412, 0.6864, 0.7317, 0.7770, 0.8222, 0.8675],
    normal_dmg3_2: [0.6024, 0.6514, 0.7005, 0.7705, 0.8195, 0.8756, 0.9526, 1.0297, 1.1067, 1.1908, 1.2748, 1.3589, 1.4429, 1.5270, 1.6110],
    normal_dmg4_1: [0.5543, 0.5994, 0.6446, 0.7090, 0.7541, 0.8057, 0.8766, 0.9475, 1.0184, 1.0957, 1.1731, 1.2504, 1.3278, 1.4051, 1.4825],
    normal_dmg4_2: [0.2985, 0.3228, 0.3471, 0.3818, 0.4061, 0.4338, 0.4720, 0.5102, 0.5484, 0.5900, 0.6317, 0.6733, 0.7150, 0.7566, 0.7983],
    normal_dmg5_1: [0.6975, 0.7543, 0.8110, 0.8921, 0.9489, 1.0138, 1.1030, 1.1922, 1.2815, 1.3788, 1.4761, 1.5734, 1.6708, 1.7681, 1.8654],
    normal_dmg5_2: [0.3756, 0.4061, 0.4367, 0.4804, 0.5110, 0.5459, 0.5939, 0.6420, 0.6900, 0.7424, 0.7948, 0.8472, 0.8996, 0.9520, 1.0044],
    charged_dmg1: [0.8564, 0.9261, 0.9958, 1.0954, 1.1651, 1.2448, 1.3543, 1.4638, 1.5734, 1.6929, 1.8124, 1.9319, 2.0513, 2.1708, 2.2903],
    charged_dmg2: [0.4611, 0.4987, 0.5362, 0.5898, 0.6274, 0.6703, 0.7292, 0.7882, 0.8472, 0.9115, 0.9759, 1.0402, 1.1046, 1.1689, 1.2333],
    plunging_dmg: [0.7459, 0.8066, 0.8673, 0.9540, 1.0147, 1.0841, 1.1795, 1.2749, 1.3703, 1.4744, 1.5785, 1.6826, 1.7866, 1.8907, 1.9948],
    plunging_dmg_low: [1.4914, 1.6128, 1.7342, 1.9077, 2.0291, 2.1678, 2.3586, 2.5493, 2.7401, 2.9482, 3.1563, 3.3644, 3.5725, 3.7806, 3.9887],
    plunging_dmg_high: [1.8629, 2.0145, 2.1662, 2.3828, 2.5344, 2.7077, 2.9460, 3.1842, 3.4225, 3.6825, 3.9424, 4.2023, 4.4623, 4.7222, 4.9821],

    e_dmg: [2.784, 2.9928, 3.2016, 3.48, 3.6888, 3.8976, 4.176, 4.4544, 4.7328, 5.0112, 5.2896, 5.568, 5.916, 6.264, 6.612],
    mode_normal_dmg1: [0.8182, 0.8848, 0.9515, 1.0466, 1.1132, 1.1893, 1.294, 1.3986, 1.5033, 1.6175, 1.7316, 1.8458, 1.96, 2.0742, 2.1883],
    mode_normal_dmg2_1: [0.2999, 0.3243, 0.3487, 0.3835, 0.4079, 0.4358, 0.4742, 0.5125, 0.5509, 0.5927, 0.6346, 0.6764, 0.7183, 0.7601, 0.8019],
    mode_normal_dmg2_2: [0.5569, 0.6022, 0.6475, 0.7123, 0.7576, 0.8094, 0.8806, 0.9519, 1.0231, 1.1008, 1.1785, 1.2562, 1.3339, 1.4116, 1.4893],
    mode_normal_dmg3_1: [0.4055, 0.4385, 0.4715, 0.5186, 0.5516, 0.5893, 0.6412, 0.693, 0.7449, 0.8015, 0.8581, 0.9146, 0.9712, 1.0278, 1.0844],
    mode_normal_dmg3_2: [0.753, 0.8143, 0.8756, 0.9631, 1.0244, 1.0945, 1.1908, 1.2871, 1.3834, 1.4885, 1.5935, 1.6986, 1.8037, 1.9087, 2.0138],
    mode_normal_dmg4_1: [0.6929, 0.7493, 0.8057, 0.8863, 0.9427, 1.0071, 1.0957, 1.1844, 1.273, 1.3697, 1.4664, 1.563, 1.6597, 1.7564, 1.8531],
    mode_normal_dmg4_2: [0.3731, 0.4035, 0.4338, 0.4772, 0.5076, 0.5423, 0.590, 0.6377, 0.6855, 0.7375, 0.7896, 0.8416, 0.8937, 0.9458, 0.9978],
    mode_normal_dmg5_1: [0.8719, 0.9428, 1.0138, 1.1152, 1.1862, 1.2673, 1.3788, 1.4903, 1.6018, 1.7235, 1.8451, 1.9668, 2.0884, 2.2101, 2.3318],
    mode_normal_dmg5_2: [0.4695, 0.5077, 0.5459, 0.6005, 0.6387, 0.6824, 0.7424, 0.8025, 0.8625, 0.928, 0.9935, 1.059, 1.1245, 1.1901, 1.2556],
    mode_charged_dmg1: [1.0705, 1.1576, 1.2448, 1.3692, 1.4564, 1.5559, 1.6929, 1.8298, 1.9667, 2.1161, 2.2654, 2.4148, 2.5642, 2.7136, 2.8629],
    mode_charged_dmg2: [0.5764, 0.6233, 0.6703, 0.7373, 0.7842, 0.8378, 0.9115, 0.9853, 1.059, 1.1394, 1.2199, 1.3003, 1.3807, 1.4611, 1.5416],
    special_e_dmg1: [1.7576, 1.8894, 2.0212, 2.1970, 2.3288, 2.4606, 2.6364, 2.8122, 2.9879, 3.1637, 3.3394, 3.5152, 3.7349, 3.9546, 4.1743],
    special_e_dmg2: [0.9464, 1.0174, 1.0884, 1.1830, 1.2540, 1.3250, 1.4196, 1.5142, 1.6089, 1.7035, 1.7982, 1.8928, 2.0111, 2.1294, 2.2477],
    azure_bite_dmg1: [0.936, 1.0062, 1.0764, 1.17, 1.2402, 1.3104, 1.404, 1.4976, 1.5912, 1.6848, 1.7784, 1.872, 1.989, 2.106, 2.223],
    azure_bite_dmg2: [0.504, 0.5418, 0.5796, 0.63, 0.6678, 0.7056, 0.756, 0.8064, 0.8568, 0.9072, 0.9576, 1.008, 1.071, 1.134, 1.197],


    q_dmg1: [3.3696, 3.6223, 3.875, 4.212, 4.4647, 4.7174, 5.0544, 5.3914, 5.7283, 6.0653, 6.4022, 6.7392, 7.1604, 7.5816, 8.0028],
    q_dmg2: [1.8144, 1.9505, 2.0866, 2.268, 2.4041, 2.5402, 2.7216, 2.903, 3.0845, 3.2659, 3.4474, 3.6288, 3.8556, 4.0824, 4.3092],
};

damage_enum!(
    VarkaDamageEnum
    Normal1
    Normal2_1
    Normal2_2
    Normal3_1
    Normal3_2
    Normal4_1
    Normal4_2
    Normal5_1
    Normal5_2
    Charged1
    Charged2
    Plunging1
    Plunging2
    Plunging3
    E
    ModeNormal1
    ModeNormal2_1
    ModeNormal2_2
    ModeNormal3_1
    ModeNormal3_2
    ModeNormal4_1
    ModeNormal4_2
    ModeNormal5_1
    ModeNormal5_2
    ModeCharged1
    ModeCharged2
    SpecialE1
    SpecialE2
    AzureBite1
    AzureBite2
    Q1
    Q2
    C2
);

pub struct VarkaEffect {
    pub swirl_stacks: f64,
    pub p2_config: usize,
    pub p2_rate: f64,
    pub c1_rate: f64,
    pub infused_element: usize,
    pub c4_bonus: bool,
}

fn get_varka_element(index: usize) -> Element {
    match index {
        1 => Element::Pyro,
        2 => Element::Hydro,
        3 => Element::Electro,
        4 => Element::Cryo,
        _ => Element::Anemo,
    }
}

impl<A: Attribute> ChangeAttribute<A> for VarkaEffect {
    fn change_attribute(&self, attribute: &mut A) {
        // 传递内部状态：仅当 damage_internal 需要根据技能类型进行精细过滤时使用
        attribute.set_value_by(AttributeName::VarkaSwirlStacks, "VarkaStacks", self.swirl_stacks);
        let p2_extra = (if self.p2_config == 2 { 1.2 } else if self.p2_config == 1 { 0.4 } else { 0.0 }) * self.p2_rate;
        attribute.set_value_by(AttributeName::VarkaP2Rate, "VarkaP2Multiplier", p2_extra);
        attribute.set_value_by(AttributeName::VarkaC1Rate, "VarkaC1Multiplier", self.c1_rate);
        attribute.set_value_by(AttributeName::VarkaInfusedElement, "VarkaInfusedElement", self.infused_element as f64);

        // 1. 被动 2：基于攻击力的元素加成 (通用属性，支持多人计算)
        if self.infused_element > 0 {
            let infused_element = get_varka_element(self.infused_element);
            let bonus_name = AttributeName::bonus_name_by_element(infused_element);

            let fwd = Box::new(move |atk: f64, _| (atk * 0.0001).min(0.25));
            let bwd = Box::new(move |grad: f64, atk: f64, _| if atk < 2500.0 { (grad * 0.0001, 0.0) } else { (0.0, 0.0) });

            attribute.add_edge1(AttributeName::ATK, AttributeName::BonusAnemo, fwd.clone(), bwd.clone(), "晓风的行军：风元素加成");
            if bonus_name != AttributeName::BonusAnemo {
                attribute.add_edge1(AttributeName::ATK, bonus_name, fwd, bwd, "晓风的行军：染色元素加成");
            }
        }

        // 2. 四命：全队加成 (极其重要：直接作用于通用属性名)
        if self.c4_bonus {
            attribute.set_value_by(AttributeName::BonusAnemo, "因为无人能夺去我们歌唱的自由", 0.2);
            if self.infused_element > 0 {
                let bonus_name = AttributeName::bonus_name_by_element(get_varka_element(self.infused_element));
                if bonus_name != AttributeName::BonusAnemo {
                    attribute.set_value_by(bonus_name, "因为无人能夺去我们歌唱的自由", 0.2);
                }
            }
        }
    }
}

pub struct Varka;

impl CharacterTrait for Varka {
    const STATIC_DATA: CharacterStaticData = CharacterStaticData {
        name: CharacterName::Varka,
        internal_name: "Varka",
        element: Element::Anemo,
        hp: [982.0, 2547.0, 3389.0, 5071.0, 5669.0, 6523.0, 7320.0, 8182.0, 8780.0, 9650.0, 10249.0, 11128.0, 11727.0, 12613.0, 13510.0],
        atk: [27.0, 71.0, 95.0, 142.0, 159.0, 182.0, 205.0, 229.0, 246.0, 270.0, 287.0, 311.0, 328.0, 353.0, 432.0],
        def: [62.0, 161.0, 214.0, 320.0, 358.0, 411.0, 462.0, 516.0, 554.0, 609.0, 646.0, 702.0, 740.0, 795.0, 852.0],
        sub_stat: CharacterSubStatFamily::CriticalDamage384,
        weapon_type: WeaponType::Claymore,
        star: 5,
        skill_name1: locale!(zh_cn: "西风剑术·流光之舞", en: "Favonius Bladework: Flowing Dance"),
        skill_name2: locale!(zh_cn: "烈风终坠", en: "Storm's End"),
        skill_name3: locale!(zh_cn: "我即朔风", en: "I am the North Wind"),
        name_locale: locale!(zh_cn: "法尔伽", en: "Varka")
    };

    type SkillType = VarkaSkillType;
    const SKILL: Self::SkillType = VARKA_SKILL;
    type DamageEnumType = VarkaDamageEnum;
    type RoleEnum = ();

    #[cfg(not(target_family = "wasm"))]
    const SKILL_MAP: CharacterSkillMap = CharacterSkillMap {
        skill1: skill_map!(
            VarkaDamageEnum
            Normal1 locale!(zh_cn: "一段伤害", en: "1-Hit DMG")
            Normal2_1 locale!(zh_cn: "二段伤害-1", en: "2-Hit DMG-1")
            Normal2_2 locale!(zh_cn: "二段伤害-2", en: "2-Hit DMG-2")
            Normal3_1 locale!(zh_cn: "三段伤害-1", en: "3-Hit DMG-1")
            Normal3_2 locale!(zh_cn: "三段伤害-2", en: "3-Hit DMG-2")
            Normal4_1 locale!(zh_cn: "四段伤害-1", en: "4-Hit DMG-1")
            Normal4_2 locale!(zh_cn: "四段伤害-2", en: "4-Hit DMG-2")
            Normal5_1 locale!(zh_cn: "五段伤害-1", en: "5-Hit DMG-1")
            Normal5_2 locale!(zh_cn: "五段伤害-2", en: "5-Hit DMG-2")
            Charged1 locale!(zh_cn: "重击伤害-1", en: "Charged DMG-1")
            Charged2 locale!(zh_cn: "重击伤害-2", en: "Charged DMG-2")
            Plunging1 locale!(zh_cn: "下坠期间伤害", en: "Plunging DMG")
            Plunging2 locale!(zh_cn: "低空坠地冲击伤害", en: "Low Plunge DMG")
            Plunging3 locale!(zh_cn: "高空坠地冲击伤害", en: "High Plunge DMG")
        ),
        skill2: skill_map!(
            VarkaDamageEnum
            E locale!(zh_cn: "技能伤害", en: "Skill DMG")
            ModeNormal1 locale!(zh_cn: "狂飙突进·一段伤害", en: "HC Mode: 1-Hit DMG")
            ModeNormal2_1 locale!(zh_cn: "狂飙突进·二段伤害-1", en: "HC Mode: 2-Hit DMG-1")
            ModeNormal2_2 locale!(zh_cn: "狂飙突进·二段伤害-2", en: "HC Mode: 2-Hit DMG-2")
            ModeNormal3_1 locale!(zh_cn: "狂飙突进·三段伤害-1", en: "HC Mode: 3-Hit DMG-1")
            ModeNormal3_2 locale!(zh_cn: "狂飙突进·三段伤害-2", en: "HC Mode: 3-Hit DMG-2")
            ModeNormal4_1 locale!(zh_cn: "狂飙突进·四段伤害-1", en: "HC Mode: 4-Hit DMG-1")
            ModeNormal4_2 locale!(zh_cn: "狂飙突进·四段伤害-2", en: "HC Mode: 4-Hit DMG-2")
            ModeNormal5_1 locale!(zh_cn: "狂飙突进·五段伤害-1", en: "HC Mode: 5-Hit DMG-1")
            ModeNormal5_2 locale!(zh_cn: "狂飙突进·五段伤害-2", en: "HC Mode: 5-Hit DMG-2")
            ModeCharged1 locale!(zh_cn: "狂飙突进·重击伤害-1", en: "HC Mode: Charged DMG-1")
            ModeCharged2 locale!(zh_cn: "狂飙突进·重击伤害-2", en: "HC Mode: Charged DMG-2")
            SpecialE1 locale!(zh_cn: "四风将起伤害-1", en: "Four Winds Arise-1")
            SpecialE2 locale!(zh_cn: "四风将起伤害-2", en: "Four Winds Arise-2")
            AzureBite1 locale!(zh_cn: "苍噬伤害-1", en: "Azure Bite-1")
            AzureBite2 locale!(zh_cn: "苍噬伤害-2", en: "Azure Bite-2")
        ),
        skill3: skill_map!(
            VarkaDamageEnum
            Q1 locale!(zh_cn: "技能第一段伤害", en: "Burst 1-Hit DMG")
            Q2 locale!(zh_cn: "技能第二段伤害", en: "Burst 2-Hit DMG")
            C2 locale!(zh_cn: "二命独立伤害", en: "C2 Independent DMG")
        ),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG_DATA: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "swirl_stacks",
            title: locale!(zh_cn: "「苍牙之誓」层数", en: "Vow of Azure Fang Stacks"),
            config: ItemConfigType::Float { min: 0.0, max: 4.0, default: 4.0 }
        },
        ItemConfig {
            name: "p2_config",
            title: locale!(zh_cn: "晓风的行军：效果", en: "P2: Effect Level"),
            config: ItemConfigType::Option { options: "无,140%伤害,220%伤害", default: 1 }
        },
        ItemConfig {
            name: "p2_rate",
            title: locale!(zh_cn: "晓风的行军效果应用比例", en: "P2: Ratio/Weight"),
            config: ItemConfigType::Float { min: 0.0, max: 1.0, default: 1.0 }
        },
        ItemConfig {
            name: "infused_element",
            title: locale!(zh_cn: "对应元素", en: "Infused Element"),
            config: ItemConfigType::Option { options: "风,火,水,雷,冰", default: 0 }
        },
        ItemConfig {
            name: "c1_rate",
            title: locale!(zh_cn: "一命：「歌中的佳酿」应用比例", en: "C1: Song of Brew Ratio"),
            config: ItemConfigType::Float { min: 0.0, max: 1.0, default: 0.0 }
        },
        ItemConfig {
            name: "c4_bonus",
            title: locale!(zh_cn: "四命：触发全队元素加成", en: "C4: Team Elemental Bonus"),
            config: ItemConfigType::Bool { default: false }
        }
    ]);

    #[cfg(not(target_family = "wasm"))]
    const CONFIG_SKILL: Option<&'static [ItemConfig]> = None;

    fn damage_internal<D: DamageBuilder>(context: &DamageContext<'_, D::AttributeType>, s: usize, config: &CharacterSkillConfig, fumo: Option<Element>) -> D::Result {
        let s: VarkaDamageEnum = num::FromPrimitive::from_usize(s).unwrap();
        let (s1, s2, s3) = context.character_common_data.get_3_skill();

        use VarkaDamageEnum::*;

        let mut builder = D::new();

        let swirl_stacks = context.attribute.get_value(AttributeName::VarkaSwirlStacks);
        let p2_extra = context.attribute.get_value(AttributeName::VarkaP2Rate);
        let c1_extra = context.attribute.get_value(AttributeName::VarkaC1Rate);
        let infused_element = get_varka_element(context.attribute.get_value(AttributeName::VarkaInfusedElement) as usize);

        // Calculate Multiplier (Independent Multiplier as a ratio addition)
        let mut varka_multiplier = 1.0;
        match s {
            ModeNormal1 | ModeNormal2_1 | ModeNormal2_2 | ModeNormal3_1 | ModeNormal3_2 | ModeNormal4_1 | ModeNormal4_2 |
            ModeNormal5_1 | ModeNormal5_2 | ModeCharged1 | ModeCharged2 | AzureBite1 | AzureBite2 | SpecialE1 | SpecialE2 => {
                varka_multiplier += p2_extra;
            },
            _ => {}
        }

        if context.character_common_data.constellation >= 1 {
            match s {
                SpecialE1 | SpecialE2 | AzureBite1 | AzureBite2 => {
                    varka_multiplier += c1_extra;
                },
                _ => {}
            }
        }

        let ratio = match s {
            Normal1 => VARKA_SKILL.normal_dmg1[s1],
            Normal2_1 => VARKA_SKILL.normal_dmg2_1[s1],
            Normal2_2 => VARKA_SKILL.normal_dmg2_2[s1],
            Normal3_1 => VARKA_SKILL.normal_dmg3_1[s1],
            Normal3_2 => VARKA_SKILL.normal_dmg3_2[s1],
            Normal4_1 => VARKA_SKILL.normal_dmg4_1[s1],
            Normal4_2 => VARKA_SKILL.normal_dmg4_2[s1],
            Normal5_1 => VARKA_SKILL.normal_dmg5_1[s1],
            Normal5_2 => VARKA_SKILL.normal_dmg5_2[s1],
            Charged1 => VARKA_SKILL.charged_dmg1[s1],
            Charged2 => VARKA_SKILL.charged_dmg2[s1],
            Plunging1 => VARKA_SKILL.plunging_dmg[s1],
            Plunging2 => VARKA_SKILL.plunging_dmg_low[s1],
            Plunging3 => VARKA_SKILL.plunging_dmg_high[s1],
            E => VARKA_SKILL.e_dmg[s2],
            ModeNormal1 => VARKA_SKILL.mode_normal_dmg1[s2],
            ModeNormal2_1 => VARKA_SKILL.mode_normal_dmg2_1[s2],
            ModeNormal2_2 => VARKA_SKILL.mode_normal_dmg2_2[s2],
            ModeNormal3_1 => VARKA_SKILL.mode_normal_dmg3_1[s2],
            ModeNormal3_2 => VARKA_SKILL.mode_normal_dmg3_2[s2],
            ModeNormal4_1 => VARKA_SKILL.mode_normal_dmg4_1[s2],
            ModeNormal4_2 => VARKA_SKILL.mode_normal_dmg4_2[s2],
            ModeNormal5_1 => VARKA_SKILL.mode_normal_dmg5_1[s2],
            ModeNormal5_2 => VARKA_SKILL.mode_normal_dmg5_2[s2],
            ModeCharged1 => VARKA_SKILL.mode_charged_dmg1[s2],
            ModeCharged2 => VARKA_SKILL.mode_charged_dmg2[s2],
            SpecialE1 => VARKA_SKILL.special_e_dmg1[s2],
            SpecialE2 => VARKA_SKILL.special_e_dmg2[s2],
            AzureBite1 => VARKA_SKILL.azure_bite_dmg1[s2] * 2.0,
            AzureBite2 => VARKA_SKILL.azure_bite_dmg2[s2] * 2.0,
            Q1 => VARKA_SKILL.q_dmg1[s3],
            Q2 => VARKA_SKILL.q_dmg2[s3],
            C2 => 8.0,
        };

        builder.add_atk_ratio("技能倍率", ratio * varka_multiplier);

        // P1 & C6 effect
        match s {
            Normal1 | Normal2_1 | Normal2_2 | Normal3_1 | Normal3_2 | Normal4_1 | Normal4_2 | Normal5_1 | Normal5_2 |
            Charged1 | Charged2 | ModeNormal1 | ModeNormal2_1 | ModeNormal2_2 | ModeNormal3_1 | ModeNormal3_2 |
            ModeNormal4_1 | ModeNormal4_2 | ModeNormal5_1 | ModeNormal5_2 | ModeCharged1 | ModeCharged2 |
            SpecialE1 | SpecialE2 | AzureBite1 | AzureBite2 => {
                builder.add_extra_bonus("风帜的先引：苍牙之誓增伤", 0.075 * swirl_stacks);
                if context.character_common_data.constellation >= 6 {
                    builder.add_extra_critical_damage("法尔伽6命：暴击伤害", 0.2 * swirl_stacks);
                }
            },
            _ => {}
        }

        let element = match s {
            Normal1 | Normal2_1 | Normal2_2 | Normal3_1 | Normal3_2 | Normal4_1 | Normal4_2 | Normal5_1 | Normal5_2 |
            Charged1 | Charged2 | Plunging1 | Plunging2 | Plunging3 => fumo.unwrap_or(Element::Physical),
            ModeNormal1 | ModeNormal2_2 | ModeNormal3_2 | ModeNormal4_1 | ModeNormal5_1 | ModeCharged1 | SpecialE1 | AzureBite1 | Q1 => infused_element,
            _ => Element::Anemo
        };

        let skill_type = match s {
            Normal1 | Normal2_1 | Normal2_2 | Normal3_1 | Normal3_2 | Normal4_1 | Normal4_2 | Normal5_1 | Normal5_2 |
            ModeNormal1 | ModeNormal2_1 | ModeNormal2_2 | ModeNormal3_1 | ModeNormal3_2 | ModeNormal4_1 | ModeNormal4_2 | ModeNormal5_1 | ModeNormal5_2 => SkillType::NormalAttack,
            Charged1 | Charged2 | ModeCharged1 | ModeCharged2 | AzureBite1 | AzureBite2 => SkillType::ChargedAttack,
            Plunging1 => SkillType::PlungingAttackInAction,
            Plunging2 | Plunging3 => SkillType::PlungingAttackOnGround,
            E | SpecialE1 | SpecialE2 | C2 => SkillType::ElementalSkill,
            Q1 | Q2 => SkillType::ElementalBurst,
            _ => SkillType::NormalAttack
        };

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
        match config {
            CharacterConfig::Varka { swirl_stacks, p2_config, p2_rate, c1_rate, infused_element, c4_bonus } => {
                Some(Box::new(VarkaEffect {
                    swirl_stacks: *swirl_stacks,
                    p2_config: *p2_config,
                    p2_rate: *p2_rate,
                    c1_rate: *c1_rate,
                    infused_element: *infused_element,
                    c4_bonus: *c4_bonus,
                }))
            }
            _ => None
        }
    }

    fn get_target_function_by_role(role_index: usize, _team: &TeamQuantization, _c: &CharacterCommonData, _w: &WeaponCommonData) -> Box<dyn TargetFunction> {
        Box::new(crate::target_functions::target_functions::anemo::varka_default::VarkaDefaultTargetFunction {
            recharge_demand: 1.0,
        })
    }
}
