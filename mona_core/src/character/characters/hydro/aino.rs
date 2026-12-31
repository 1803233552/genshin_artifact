use crate::attribute::{Attribute, AttributeName, AttributeCommon};
use crate::character::{CharacterConfig, CharacterName, CharacterStaticData};
use crate::character::character_common_data::CharacterCommonData;
use crate::character::character_sub_stat::CharacterSubStatFamily;
use crate::character::macros::{damage_enum, damage_ratio, skill_map, skill_type};
use crate::character::skill_config::CharacterSkillConfig;
use crate::character::traits::{CharacterSkillMap, CharacterSkillMapItem, CharacterTrait};
use crate::common::{ChangeAttribute, Element, SkillType, StatName, WeaponType};
use crate::common::i18n::{locale, hit_n_dmg, plunging_dmg, charged_dmg};
use crate::common::item_config_type::{ItemConfig, ItemConfigType};
use crate::damage::damage_builder::DamageBuilder;
use crate::damage::DamageContext;
use crate::target_functions::TargetFunction;
use crate::team::TeamQuantization;
use crate::weapon::weapon_common_data::WeaponCommonData;

pub struct AinoSkillType {
    pub normal_dmg1: [f64; 15],
    pub normal_dmg2: [f64; 15],
    pub normal_dmg3: [f64; 15],
    pub charged_dmg1: [f64; 15],
    pub charged_dmg2: [f64; 15],
    pub plunging_dmg1: [f64; 15],
    pub plunging_dmg2: [f64; 15],
    pub plunging_dmg3: [f64; 15],

    pub e_dmg1: [f64; 15],
    pub e_dmg2: [f64; 15],

    pub q_dmg1: [f64; 15],
}

pub const AINO_SKILL: AinoSkillType = AinoSkillType {
    normal_dmg1: [0.665, 0.7191, 0.7732, 0.8506, 0.9047, 0.9666, 1.0516, 1.1367, 1.2217, 1.3145, 1.4073, 1.5001, 1.5929, 1.6857, 1.7785],
    normal_dmg2: [0.6619, 0.7158, 0.7697, 0.8466, 0.9005, 0.9621, 1.0468, 1.1314, 1.2161, 1.3084, 1.4008, 1.4932, 1.5855, 1.6779, 1.7703],
    normal_dmg3: [0.4922, 0.5322, 0.5723, 0.6295, 0.6696, 0.7154, 0.7783, 0.8413, 0.9042, 0.9729, 1.0416, 1.1102, 1.1789, 1.2476, 1.3163],
    charged_dmg1: [0.6252, 0.6761, 0.727, 0.7997, 0.8506, 0.9088, 0.9887, 1.0687, 1.1487, 1.2359, 1.3231, 1.4104, 1.4976, 1.5849, 1.6721],
    charged_dmg2: [1.1309, 1.223, 1.315, 1.4465, 1.5386, 1.6438, 1.7884, 1.9331, 2.0777, 2.2355, 2.3933, 2.5511, 2.7089, 2.8667, 3.0245],
    plunging_dmg1: [0.7459, 0.8066, 0.8673, 0.954, 1.0147, 1.0841, 1.1795, 1.2749, 1.3703, 1.4744, 1.5785, 1.6826, 1.7866, 1.8907, 1.9948],
    plunging_dmg2: [1.4914, 1.6128, 1.7342, 1.9077, 2.0291, 2.1678, 2.3586, 2.5493, 2.7401, 2.9482, 3.1563, 3.3644, 3.5725, 3.7806, 3.9887],
    plunging_dmg3: [1.8629, 2.0145, 2.1662, 2.3828, 2.5344, 2.7077, 2.946, 3.1842, 3.4225, 3.6824, 3.9423, 4.2023, 4.4622, 4.7222, 4.9821],

    e_dmg1: [0.656, 0.7052, 0.7544, 0.82, 0.8692, 0.9184, 0.984, 1.0496, 1.1152, 1.1808, 1.2464, 1.312, 1.394, 1.476, 1.558],
    e_dmg2: [1.888, 2.0296, 2.1712, 2.36, 2.5016, 2.6432, 2.832, 3.0208, 3.2096, 3.3984, 3.5872, 3.776, 4.012, 4.248, 4.484],

    q_dmg1: [0.2011, 0.2162, 0.2313, 0.2514, 0.2665, 0.2816, 0.3017, 0.3218, 0.3419, 0.362, 0.3821, 0.4022, 0.4274, 0.4525, 0.4777],
};

damage_enum!(
    AinoDamageEnum
    Normal1
    Normal2
    Normal3
    Charged1
    Charged2
    Plunging1
    Plunging2
    Plunging3
    E1
    E2
    Q1
);

impl AinoDamageEnum {
    pub fn get_skill_type(&self) -> SkillType {
        use AinoDamageEnum::*;
        match *self {
            Normal1 | Normal2 | Normal3 => SkillType::NormalAttack,
            Charged1 | Charged2 => SkillType::ChargedAttack,
            Plunging1 => SkillType::PlungingAttackInAction,
            Plunging2 | Plunging3 => SkillType::PlungingAttackOnGround,
            E1 | E2 => SkillType::ElementalSkill,
            Q1 => SkillType::ElementalBurst
        }
    }

    pub fn get_element(&self) -> Element {
        use AinoDamageEnum::*;
        match *self {
            E1 | E2 | Q1 => Element::Hydro,
            _ => Element::Physical
        }
    }
}

pub struct AinoEffect {
    pub has_talent2: bool,
    pub constellation: i32,
    pub c1_enable: bool,
    pub c6_enable: bool,
    pub full_moon: bool,
}

impl<A: Attribute> ChangeAttribute<A> for AinoEffect {
    fn change_attribute(&self, attribute: &mut A) {
        // C1：灰与力场的平衡理论（施放E或Q后自身元素精通+80）
        if self.constellation >= 1 && self.c1_enable {
            attribute.set_value_by(AttributeName::ElementalMastery, "C1「灰与力场的平衡理论」", 80.0);
        }

        // 天赋2：结构化功率提升
        // 爱诺元素爆发造成的伤害提升，提升值基于爱诺的元素精通的50%（基础伤害区 ExtraDmgElementalBurst）
        if self.has_talent2 {
            attribute.add_edge2(
                AttributeName::ElementalMastery,
                AttributeName::ElementalMasteryExtra,
                AttributeName::ExtraDmgElementalBurst,
                Box::new(|em, em_extra| (em + em_extra) * 0.5),
                Box::new(|grad, _, _| (grad * 0.5, grad * 0.5)),
                "结构化功率提升",
            );
        }

        // C6：天才之为构造之责任
        // 施放Q后15秒内，感电、绽放、月感电、月绽放、月结晶伤害+15%
        // 月兆·满辉：上述反应额外+20%（总计+35%）
        if self.constellation >= 6 && self.c6_enable {
            let bonus = if self.full_moon { 0.35 } else { 0.15 };
            attribute.set_value_by(AttributeName::EnhanceElectroCharged, "C6「天才之为构造之责任」", bonus);
            attribute.set_value_by(AttributeName::EnhanceBloom, "C6「天才之为构造之责任」", bonus);
            attribute.set_value_by(AttributeName::EnhanceMoonelectro, "C6「天才之为构造之责任」", bonus);
            attribute.set_value_by(AttributeName::EnhanceMoonbloom, "C6「天才之为构造之责任」", bonus);
            attribute.set_value_by(AttributeName::EnhanceMoonCrystallize, "C6「天才之为构造之责任」", bonus);
        }
    }
}

pub struct Aino;

impl CharacterTrait for Aino {
    const STATIC_DATA: CharacterStaticData = CharacterStaticData {
        name: CharacterName::Aino,
        internal_name: "Aino",
        name_locale: locale!(
            zh_cn: "爱诺",
            en: "Aino"
        ),
        element: Element::Hydro,
        hp: [939.0, 2413.0, 3114.0, 4665.0, 5163.0, 5939.0, 6604.0, 7379.0, 7878.0, 8653.0, 9151.0, 9927.0, 10425.0, 11201.0, 11976.0],
        atk: [20.0, 52.0, 67.0, 101.0, 112.0, 128.0, 143.0, 160.0, 170.0, 187.0, 198.0, 215.0, 225.0, 242.0, 304.0],
        def: [51.0, 131.0, 169.0, 253.0, 280.0, 322.0, 358.0, 400.0, 427.0, 469.0, 496.0, 538.0, 565.0, 607.0, 649.0],
        sub_stat: CharacterSubStatFamily::ElementalMastery96,
        weapon_type: WeaponType::Claymore,
        star: 4,
        skill_name1: locale!(
            zh_cn: "普通攻击·敲打修理法",
            en: "Normal Attack: Bish-Bash-Bosh Repair"
        ),
        skill_name2: locale!(
            zh_cn: "妙思捕手",
            en: "Musecatcher"
        ),
        skill_name3: locale!(
            zh_cn: "精密水冷仪",
            en: "Precision Hydronic Cooler"
        )
    };
    type SkillType = AinoSkillType;
    const SKILL: Self::SkillType = AINO_SKILL;
    type DamageEnumType = AinoDamageEnum;
    type RoleEnum = ();

    #[cfg(not(target_family = "wasm"))]
    const SKILL_MAP: CharacterSkillMap = CharacterSkillMap {
        skill1: skill_map!(
            AinoDamageEnum
            Normal1 hit_n_dmg!(1)
            Normal2 hit_n_dmg!(2)
            Normal3 locale!(zh_cn: "三段伤害·单次", en: "3-Hit DMG·Single")
            Charged1 locale!(zh_cn: "重击循环伤害", en: "Spinning DMG")
            Charged2 locale!(zh_cn: "重击终结伤害", en: "Final DMG")
            Plunging1 plunging_dmg!(1)
            Plunging2 plunging_dmg!(2)
            Plunging3 plunging_dmg!(3)
        ),
        skill2: skill_map!(
            AinoDamageEnum
            E1 locale!(zh_cn: "一段伤害", en: "Stage 1 DMG")
            E2 locale!(zh_cn: "二段伤害", en: "Stage 2 DMG")
        ),
        skill3: skill_map!(
            AinoDamageEnum
            Q1 locale!(zh_cn: "水弹伤害", en: "Water Ball DMG")
        )
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG_DATA: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "c1_enable",
            title: locale!(
                zh_cn: "C1「灰与力场的平衡理论」",
                en: "C1: The Theory of Ash-Field Equilibrium"
            ),
            config: ItemConfigType::Bool { default: false }
        },
        ItemConfig {
            name: "c6_enable",
            title: locale!(
                zh_cn: "C6「天才之为构造之责任」",
                en: "C6: The Genius's Constructive Duty"
            ),
            config: ItemConfigType::Bool { default: false }
        },
        ItemConfig {
            name: "full_moon",
            title: locale!(
                zh_cn: "月兆·满辉",
                en: "Moonsign: Full Radiance"
            ),
            config: ItemConfigType::Bool { default: false }
        }
    ]);

    fn damage_internal<D: DamageBuilder>(context: &DamageContext<'_, D::AttributeType>, s: usize, config: &CharacterSkillConfig, fumo: Option<Element>) -> D::Result {
        let s: AinoDamageEnum = num::FromPrimitive::from_usize(s).unwrap();
        let (s1, s2, s3) = context.character_common_data.get_3_skill();

        use AinoDamageEnum::*;
        let ratio = match s {
            Normal1 => AINO_SKILL.normal_dmg1[s1],
            Normal2 => AINO_SKILL.normal_dmg2[s1],
            Normal3 => AINO_SKILL.normal_dmg3[s1],  // 单次倍率（三段攻击为两段 49.22%×2）
            Charged1 => AINO_SKILL.charged_dmg1[s1],
            Charged2 => AINO_SKILL.charged_dmg2[s1],
            Plunging1 => AINO_SKILL.plunging_dmg1[s1],
            Plunging2 => AINO_SKILL.plunging_dmg2[s1],
            Plunging3 => AINO_SKILL.plunging_dmg3[s1],
            E1 => AINO_SKILL.e_dmg1[s2],
            E2 => AINO_SKILL.e_dmg2[s2],
            Q1 => AINO_SKILL.q_dmg1[s3],
        };

        let mut builder = D::new();
        builder.add_atk_ratio("技能倍率", ratio);

        builder.damage(
            &context.attribute,
            &context.enemy,
            s.get_element(),
            s.get_skill_type(),
            context.character_common_data.level,
            fumo
        )
    }

    fn new_effect<A: Attribute>(common_data: &CharacterCommonData, config: &CharacterConfig) -> Option<Box<dyn ChangeAttribute<A>>> {
        match *config {
            CharacterConfig::Aino { c1_enable, c6_enable, full_moon } => {
                Some(Box::new(AinoEffect {
                    has_talent2: common_data.has_talent2,
                    constellation: common_data.constellation,
                    c1_enable,
                    c6_enable,
                    full_moon,
                }))
            },
            _ => None
        }
    }

    fn get_target_function_by_role(role_index: usize, team: &TeamQuantization, c: &CharacterCommonData, w: &WeaponCommonData) -> Box<dyn TargetFunction> {
        let t = crate::target_functions::target_functions::hydro::AinoDefaultTargetFunction {
            recharge_demand: 2.0,
        };
        Box::new(t)
    }
}
