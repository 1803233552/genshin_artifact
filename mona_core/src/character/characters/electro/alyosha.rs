use crate::attribute::{Attribute, AttributeCommon, AttributeName};
use crate::character::character_common_data::CharacterCommonData;
use crate::character::character_sub_stat::CharacterSubStatFamily;
use crate::character::macros::{damage_enum, damage_ratio, skill_map};
use crate::character::skill_config::CharacterSkillConfig;
use crate::character::traits::{CharacterSkillMap, CharacterSkillMapItem, CharacterTrait};
use crate::character::{CharacterConfig, CharacterName, CharacterStaticData};
use crate::common::i18n::{charged_dmg, hit_n_dmg, locale, plunging_dmg};
use crate::common::item_config_type::{ItemConfig, ItemConfigType};
use crate::common::{ChangeAttribute, Element, SkillType, WeaponType};
use crate::damage::damage_builder::DamageBuilder;
use crate::damage::DamageContext;
use crate::target_functions::TargetFunction;
use crate::team::TeamQuantization;
use crate::weapon::weapon_common_data::WeaponCommonData;

pub struct AlyoshaSkillType {
    pub normal_dmg1: [f64; 15],
    pub normal_dmg2: [f64; 15],
    pub normal_dmg31: [f64; 15],
    pub normal_dmg32: [f64; 15],
    pub normal_dmg4: [f64; 15],
    pub charged_dmg1: [f64; 15],
    pub plunging_dmg1: [f64; 15],
    pub plunging_dmg2: [f64; 15],
    pub plunging_dmg3: [f64; 15],
    pub e_press_dmg: [f64; 15],
    pub e_hold_dmg: [f64; 15],
    pub e_atk_bonus: [f64; 15],
    pub q_field_dmg: [f64; 15],
    pub q_tugarin_dmg: [f64; 15],
}

pub const ALYOSHA_SKILL: AlyoshaSkillType = AlyoshaSkillType {
    normal_dmg1: [0.4782, 0.5171, 0.556, 0.6116, 0.6505, 0.695, 0.7562, 0.8173, 0.8785, 0.9452, 1.0119, 1.0786, 1.1454, 1.2121, 1.2788],
    normal_dmg2: [0.4816, 0.5208, 0.56, 0.616, 0.6552, 0.7, 0.7616, 0.8232, 0.8848, 0.952, 1.0192, 1.0864, 1.1536, 1.2208, 1.288],
    normal_dmg31: [0.3423, 0.3701, 0.398, 0.4378, 0.4657, 0.4975, 0.5413, 0.5851, 0.6288, 0.6766, 0.7244, 0.7721, 0.8199, 0.8676, 0.9154],
    normal_dmg32: [0.3182, 0.3441, 0.37, 0.407, 0.4329, 0.4625, 0.5032, 0.5439, 0.5846, 0.629, 0.6734, 0.7178, 0.7622, 0.8066, 0.851],
    normal_dmg4: [0.7585, 0.8203, 0.882, 0.9702, 1.0319, 1.1025, 1.1995, 1.2965, 1.3936, 1.4994, 1.6052, 1.7111, 1.8169, 1.9228, 2.0286],
    charged_dmg1: [1.1103, 1.2006, 1.291, 1.4201, 1.5105, 1.6138, 1.7558, 1.8978, 2.0398, 2.1947, 2.3496, 2.5045, 2.6595, 2.8144, 2.9693],
    plunging_dmg1: [0.6393, 0.6914, 0.7434, 0.8177, 0.8698, 0.9293, 1.011, 1.0928, 1.1746, 1.2638, 1.353, 1.4422, 1.5314, 1.6206, 1.7098],
    plunging_dmg2: [1.2784, 1.3824, 1.4865, 1.6351, 1.7392, 1.8581, 2.0216, 2.1851, 2.3486, 2.527, 2.7054, 2.8838, 3.0622, 3.2405, 3.4189],
    plunging_dmg3: [1.5968, 1.7267, 1.8567, 2.0424, 2.1723, 2.3209, 2.5251, 2.7293, 2.9336, 3.1564, 3.3792, 3.602, 3.8248, 4.0476, 4.2704],
    e_press_dmg: [2.8672, 3.0822, 3.2973, 3.584, 3.799, 4.0141, 4.3008, 4.5875, 4.8742, 5.161, 5.4477, 5.7344, 6.0928, 6.4512, 6.8096],
    e_hold_dmg: [3.584, 3.8528, 4.1216, 4.48, 4.7488, 5.0176, 5.376, 5.7344, 6.0928, 6.4512, 6.8096, 7.168, 7.616, 8.064, 8.512],
    e_atk_bonus: [0.1166, 0.1272, 0.1378, 0.1484, 0.159, 0.1696, 0.1802, 0.1908, 0.2014, 0.212, 0.2247, 0.2374, 0.2502, 0.2629, 0.2756],
    q_field_dmg: [0.7496, 0.8058, 0.862, 0.937, 0.9932, 1.0494, 1.1244, 1.1994, 1.2743, 1.3493, 1.4242, 1.4992, 1.5929, 1.6866, 1.7803],
    q_tugarin_dmg: [0.5022, 0.5399, 0.5776, 0.6278, 0.6655, 0.7031, 0.7533, 0.8036, 0.8538, 0.904, 0.9542, 1.0045, 1.0672, 1.13, 1.1928],
};

damage_enum!(
    AlyoshaDamageEnum
    Normal1
    Normal2
    Normal31
    Normal32
    Normal4
    Charged1
    Plunging1
    Plunging2
    Plunging3
    EPress
    EHold
    QField
    QTugarin
    QTugarinHeal
    C4TugarinHeal
);

impl AlyoshaDamageEnum {
    pub fn get_skill_type(&self) -> SkillType {
        use AlyoshaDamageEnum::*;
        match *self {
            Normal1 | Normal2 | Normal31 | Normal32 | Normal4 => SkillType::NormalAttack,
            Charged1 => SkillType::ChargedAttack,
            Plunging1 => SkillType::PlungingAttackInAction,
            Plunging2 | Plunging3 => SkillType::PlungingAttackOnGround,
            EPress | EHold => SkillType::ElementalSkill,
            QField | QTugarin | QTugarinHeal | C4TugarinHeal => SkillType::ElementalBurst,
        }
    }

    pub fn get_element(&self) -> Element {
        use AlyoshaDamageEnum::*;
        match *self {
            Normal1 | Normal2 | Normal31 | Normal32 | Normal4 | Charged1 | Plunging1 | Plunging2 | Plunging3 => Element::Physical,
            EPress | EHold | QField | QTugarin | QTugarinHeal | C4TugarinHeal => Element::Electro,
        }
    }
}

pub struct AlyoshaEffect {
    has_talent2: bool,
    hunter_precision_stacks: usize,
    skill_level: usize,
    stellar_conduct_state: bool,
    constellation: i32,
}

impl<A: Attribute> ChangeAttribute<A> for AlyoshaEffect {
    fn change_attribute(&self, attribute: &mut A) {
        if self.has_talent2 {
            attribute.add_edge1(
                AttributeName::Recharge,
                AttributeName::BonusElementalSkill,
                Box::new(|recharge, _| (recharge * 0.35).min(0.7)),
                Box::new(|grad, recharge, _| if recharge < 2.0 { (grad * 0.35, 0.0) } else { (0.0, 0.0) }),
                "阿罗夏天赋：告别冬麦与残叶",
            );
            attribute.add_edge1(
                AttributeName::Recharge,
                AttributeName::BonusElementalBurst,
                Box::new(|recharge, _| (recharge * 0.35).min(0.7)),
                Box::new(|grad, recharge, _| if recharge < 2.0 { (grad * 0.35, 0.0) } else { (0.0, 0.0) }),
                "阿罗夏天赋：告别冬麦与残叶",
            );
        }

        let stacks = self.hunter_precision_stacks.clamp(0, if self.constellation >= 6 { 2 } else { 1 });
        if stacks > 0 {
            attribute.add_atk_percentage(
                "阿罗夏：猎者之准",
                ALYOSHA_SKILL.e_atk_bonus[self.skill_level] * stacks as f64,
            );
            if self.stellar_conduct_state {
                attribute.set_value_by(AttributeName::EnhanceStellarConduct, "阿罗夏天赋：星赴险域", 0.2);
            }
            if self.constellation >= 6 && stacks >= 2 {
                attribute.set_value_by(AttributeName::ElementalMastery, "阿罗夏六命：复夺旌幡", 100.0);
            }
        }
    }
}

pub struct Alyosha;

impl CharacterTrait for Alyosha {
    const STATIC_DATA: CharacterStaticData = CharacterStaticData {
        name: CharacterName::Alyosha,
        internal_name: "Alyosha",
        name_locale: locale!(zh_cn: "阿罗夏", en: "Alyosha"),
        element: Element::Electro,
        hp: [1003.0, 2577.0, 3326.0, 4982.0, 5514.0, 6343.0, 7052.0, 7881.0, 8413.0, 9241.0, 9773.0, 10602.0, 11134.0, 11962.0, 12790.0],
        atk: [22.26, 57.19, 73.82, 110.57, 122.38, 140.77, 156.52, 174.91, 186.73, 205.09, 216.91, 235.29, 247.11, 265.5, 333.23],
        def: [58.94, 151.42, 195.45, 292.77, 324.05, 372.74, 414.45, 463.14, 494.43, 543.05, 574.34, 623.03, 654.31, 703.0, 751.62],
        sub_stat: CharacterSubStatFamily::Recharge267,
        weapon_type: WeaponType::Polearm,
        star: 4,
        skill_name1: locale!(zh_cn: "普通攻击·角枪驰弋", en: "Normal Attack: Skirmishing Spear"),
        skill_name2: locale!(zh_cn: "伏袭霆击", en: "Thunderbolt Strike"),
        skill_name3: locale!(zh_cn: "守猎进踞", en: "Hunter's Advance"),
    };

    type SkillType = AlyoshaSkillType;
    const SKILL: Self::SkillType = ALYOSHA_SKILL;
    type DamageEnumType = AlyoshaDamageEnum;
    type RoleEnum = ();

    #[cfg(not(target_family = "wasm"))]
    const SKILL_MAP: CharacterSkillMap = CharacterSkillMap {
        skill1: skill_map!(
            AlyoshaDamageEnum
            Normal1 hit_n_dmg!(1)
            Normal2 hit_n_dmg!(2)
            Normal31 locale!(zh_cn: "三段伤害-1", en: "3-Hit DMG - 1")
            Normal32 locale!(zh_cn: "三段伤害-2", en: "3-Hit DMG - 2")
            Normal4 hit_n_dmg!(4)
            Charged1 charged_dmg!()
            Plunging1 plunging_dmg!(1)
            Plunging2 plunging_dmg!(2)
            Plunging3 plunging_dmg!(3)
        ),
        skill2: skill_map!(
            AlyoshaDamageEnum
            EPress locale!(zh_cn: "点按伤害", en: "Press DMG")
            EHold locale!(zh_cn: "长按伤害", en: "Hold DMG")
        ),
        skill3: skill_map!(
            AlyoshaDamageEnum
            QField locale!(zh_cn: "轰霆猎场伤害", en: "Fulgurite Hunting Field DMG")
            QTugarin locale!(zh_cn: "图加林伤害", en: "Tugarin DMG")
            QTugarinHeal locale!(zh_cn: "图加林治疗量", en: "Tugarin Healing")
            C4TugarinHeal locale!(zh_cn: "四命图加林额外治疗量", en: "C4 Tugarin Extra Healing")
        ),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG_DATA: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "hunter_precision_stacks",
            title: locale!(zh_cn: "猎者之准层数", en: "Hunter's Precision Stacks"),
            config: ItemConfigType::Int { min: 0, max: 2, default: 2 },
        },
        ItemConfig {
            name: "stellar_conduct_state",
            title: locale!(zh_cn: "辉映·星超导", en: "Radiance: Stellar-Conduct"),
            config: ItemConfigType::Bool { default: true },
        },
    ]);

    #[cfg(not(target_family = "wasm"))]
    const CONFIG_SKILL: Option<&'static [crate::common::item_config_type::ItemConfig]> = None;

    fn damage_internal<D: DamageBuilder>(
        context: &DamageContext<'_, D::AttributeType>,
        s: usize,
        _config: &CharacterSkillConfig,
        fumo: Option<Element>,
    ) -> D::Result {
        let s: AlyoshaDamageEnum = num::FromPrimitive::from_usize(s).unwrap();
        let (s1, s2, s3) = context.character_common_data.get_3_skill();
        use AlyoshaDamageEnum::*;

        let ratio = damage_ratio!(
            ALYOSHA_SKILL
            s
            Normal1 normal_dmg1 s1
            Normal2 normal_dmg2 s1
            Normal31 normal_dmg31 s1
            Normal32 normal_dmg32 s1
            Normal4 normal_dmg4 s1
            Charged1 charged_dmg1 s1
            Plunging1 plunging_dmg1 s1
            Plunging2 plunging_dmg2 s1
            Plunging3 plunging_dmg3 s1
            EPress e_press_dmg s2
            EHold e_hold_dmg s2
            QField q_field_dmg s3
            QTugarin q_tugarin_dmg s3
            QTugarinHeal q_tugarin_dmg s3
            C4TugarinHeal q_tugarin_dmg s3
        );

        let mut builder = D::new();
        if s == QTugarinHeal {
            builder.add_atk_ratio("天赋：惊醒沉睡的林线", 1.2);
            return builder.heal(&context.attribute);
        }
        if s == C4TugarinHeal {
            builder.add_atk_ratio("四命：衔取猎品", 0.6);
            return builder.heal(&context.attribute);
        }

        builder.add_atk_ratio("技能倍率", ratio);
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
        let (hunter_precision_stacks, stellar_conduct_state) = match *config {
            CharacterConfig::Alyosha { hunter_precision_stacks, stellar_conduct_state } => {
                (hunter_precision_stacks, stellar_conduct_state)
            }
            _ => (0, false),
        };
        let (_, skill_level, _) = common_data.get_3_skill();
        Some(Box::new(AlyoshaEffect {
            has_talent2: common_data.has_talent2,
            hunter_precision_stacks,
            skill_level,
            stellar_conduct_state: common_data.has_talent1 && stellar_conduct_state,
            constellation: common_data.constellation,
        }))
    }

    fn get_target_function_by_role(
        _role_index: usize,
        _team: &TeamQuantization,
        _c: &CharacterCommonData,
        _w: &WeaponCommonData,
    ) -> Box<dyn TargetFunction> {
        Box::new(crate::target_functions::target_functions::electro::alyosha_default::AlyoshaDefaultTargetFunction)
    }
}
