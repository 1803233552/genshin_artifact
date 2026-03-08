use crate::attribute::{Attribute, AttributeName, AttributeCommon};
use crate::character::{CharacterConfig, CharacterName, CharacterStaticData, character};
use crate::character::character_common_data::CharacterCommonData;
use crate::character::character_sub_stat::CharacterSubStatFamily;
use crate::character::macros::{damage_enum, skill_map};
use crate::character::skill_config::CharacterSkillConfig;
use crate::character::traits::{CharacterSkillMap, CharacterSkillMapItem, CharacterTrait};
use crate::common::{ChangeAttribute, Element, SkillType, StatName, WeaponType};
use crate::common::i18n::{locale, I18nLocale};
use crate::common::item_config_type::{ItemConfig, ItemConfigType};
use crate::damage::damage_builder::DamageBuilder;
use crate::damage::DamageContext;
use crate::target_functions::TargetFunction;
use crate::team::TeamQuantization;
use crate::weapon::weapon_common_data::WeaponCommonData;


pub struct JahodaSkillType {
    pub normal_dmg1: [f64; 15],
    pub normal_dmg2: [f64; 15],
    pub normal_dmg3: [f64; 15],
    pub aimed_shot: [f64; 15],
    pub fully_aimed_shot: [f64; 15],
    pub plunging_dmg: [f64; 15],
    pub plunging_low: [f64; 15],
    pub plunging_high: [f64; 15],
    pub e_smoke: [f64; 15],
    pub e_not_full: [f64; 15],
    pub e_full: [f64; 15],
    pub e_cat_ball: [f64; 15],
    pub q_dmg: [f64; 15],
    pub q_helper_dmg: [f64; 15],
    pub q_helper_heal: [f64; 15],
    pub q_helper_heal_fixed: [f64; 15],
    pub q_extra_heal: [f64; 15],
    pub q_extra_heal_fixed: [f64; 15],
}

pub const JAHODA_SKILL: JahodaSkillType = JahodaSkillType {
    normal_dmg1: [0.4167, 0.4507, 0.4846, 0.533, 0.567, 0.6057, 0.659, 0.7123, 0.7656, 0.8238, 0.8819, 0.9401, 0.9982, 1.0564, 1.1145],
    normal_dmg2: [0.1923, 0.208, 0.2236, 0.246, 0.2616, 0.2795, 0.3041, 0.3287, 0.3533, 0.3802, 0.407, 0.4338, 0.4607, 0.4875, 0.5143],
    normal_dmg3: [0.512, 0.5536, 0.5953, 0.6549, 0.6965, 0.7442, 0.8096, 0.8751, 0.9406, 1.012, 1.0835, 1.1549, 1.2264, 1.2978, 1.3692],
    aimed_shot: [0.4386, 0.4743, 0.51, 0.561, 0.5967, 0.6375, 0.6936, 0.7497, 0.8058, 0.867, 0.9282, 0.9894, 1.0506, 1.1118, 1.173],
    fully_aimed_shot: [1.24, 1.333, 1.426, 1.55, 1.643, 1.736, 1.86, 1.984, 2.108, 2.232, 2.356, 2.48, 2.635, 2.79, 2.945],
    plunging_dmg: [0.5683, 0.6145, 0.6608, 0.7269, 0.7731, 0.826, 0.8987, 0.9714, 1.0441, 1.1234, 1.2027, 1.282, 1.3612, 1.4405, 1.5198],
    plunging_low: [1.1363, 1.2288, 1.3213, 1.4535, 1.5459, 1.6517, 1.797, 1.9423, 2.0877, 2.2462, 2.4048, 2.5634, 2.7219, 2.8805, 3.039],
    plunging_high: [1.4193, 1.5349, 1.6504, 1.8154, 1.931, 2.063, 2.2445, 2.4261, 2.6076, 2.8057, 3.0037, 3.2018, 3.3998, 3.5979, 3.7959],
    e_smoke: [1.59, 1.7093, 1.8285, 1.9875, 2.1068, 2.226, 2.385, 2.544, 2.703, 2.862, 3.021, 3.18, 3.3788, 3.5775, 3.7763],
    e_not_full: [1.908, 2.0511, 2.1942, 2.385, 2.5281, 2.6712, 2.862, 3.0528, 3.2436, 3.4344, 3.6252, 3.816, 4.0545, 4.293, 4.5315],
    e_full: [2.12, 2.279, 2.438, 2.65, 2.809, 2.968, 3.18, 3.392, 3.604, 3.816, 4.028, 4.24, 4.505, 4.77, 5.035],
    e_cat_ball: [1.28, 1.376, 1.472, 1.6, 1.696, 1.792, 1.92, 2.048, 2.176, 2.304, 2.432, 2.56, 2.72, 2.88, 3.04],
    q_dmg: [2.072, 2.2274, 2.3828, 2.59, 2.7454, 2.9008, 3.108, 3.3152, 3.5224, 3.7296, 3.9368, 4.144, 4.403, 4.662, 4.921],
    q_helper_dmg: [0.1727, 0.1856, 0.1986, 0.2158, 0.2288, 0.2417, 0.259, 0.2763, 0.2935, 0.3108, 0.3281, 0.3453, 0.3669, 0.3885, 0.4101],
    q_helper_heal: [0.7987, 0.8586, 0.9185, 0.9984, 1.0583, 1.1182, 1.1981, 1.278, 1.3578, 1.4377, 1.5176, 1.5974, 1.6973, 1.7971, 1.897],
    q_helper_heal_fixed: [500.74, 550.82, 605.07, 663.5, 726.1, 792.88, 863.82, 938.94, 1018.24, 1101.71, 1189.35, 1281.16, 1377.15, 1477.31, 1581.65],
    q_extra_heal: [0.3072, 0.3302, 0.3533, 0.384, 0.407, 0.4301, 0.4608, 0.4915, 0.5222, 0.553, 0.5837, 0.6144, 0.6528, 0.6912, 0.7296],
    q_extra_heal_fixed: [192.6, 211.86, 232.73, 255.2, 279.28, 304.96, 332.25, 361.14, 391.64, 423.75, 457.46, 492.77, 529.69, 568.21, 608.34],
};

damage_enum!(JahodaDamageEnum
    Normal1
    Normal2
    Normal3
    AimedShot
    FullyAimedShot
    Plunging
    PlungingLow
    PlungingHigh
    ESmoke
    ENotFull
    EFull
    ECatBall
    QDmg
    QHelperDmg
    QHelperHeal
    QExtraHeal
);

impl JahodaDamageEnum {
    pub fn get_skill_type(&self) -> SkillType {
        match self {
            JahodaDamageEnum::Normal1 | JahodaDamageEnum::Normal2 | JahodaDamageEnum::Normal3 => SkillType::NormalAttack,
            JahodaDamageEnum::AimedShot | JahodaDamageEnum::FullyAimedShot => SkillType::ChargedAttack,
            JahodaDamageEnum::Plunging | JahodaDamageEnum::PlungingLow | JahodaDamageEnum::PlungingHigh => SkillType::PlungingAttackInAction,
            JahodaDamageEnum::ESmoke | JahodaDamageEnum::ENotFull | JahodaDamageEnum::EFull | JahodaDamageEnum::ECatBall => SkillType::ElementalSkill,
            JahodaDamageEnum::QDmg | JahodaDamageEnum::QHelperDmg | JahodaDamageEnum::QHelperHeal | JahodaDamageEnum::QExtraHeal => SkillType::ElementalBurst,
        }
    }

    pub fn get_element(&self, fumo: Option<Element>, default: Element) -> Element {
        match self {
            JahodaDamageEnum::Normal1 | JahodaDamageEnum::Normal2 | JahodaDamageEnum::Normal3 | JahodaDamageEnum::AimedShot | JahodaDamageEnum::Plunging | JahodaDamageEnum::PlungingLow | JahodaDamageEnum::PlungingHigh => fumo.unwrap_or(default),
            JahodaDamageEnum::FullyAimedShot => Element::Anemo,
            _ => Element::Anemo
        }
    }
}

pub struct Jahoda;

impl CharacterTrait for Jahoda {
    const STATIC_DATA: CharacterStaticData = CharacterStaticData {
        name: CharacterName::Jahoda,
        internal_name: "Jahoda",
        name_locale: locale!(zh_cn: "雅珂达", en: "Jahoda"),
        element: Element::Anemo,
        hp: [809.0, 2078.0, 2682.0, 4017.0, 4446.0, 5114.0, 5687.0, 6355.0, 6784.0, 7451.0, 7881.0, 8549.0, 8978.0, 9646.0, 10313.0],
        atk: [19.0, 48.0, 62.0, 93.0, 103.0, 118.0, 131.0, 147.0, 157.0, 172.0, 182.0, 198.0, 208.0, 223.0, 280.0],
        def: [49.0, 125.0, 161.0, 242.0, 267.0, 308.0, 342.0, 382.0, 408.0, 448.0, 474.0, 514.0, 540.0, 580.0, 620.0],
        sub_stat: CharacterSubStatFamily::HealingBonus185,
        weapon_type: WeaponType::Bow,
        star: 4,
        skill_name1: locale!(zh_cn: "见机行矢", en: "Opportunistic Archery"),
        skill_name2: locale!(zh_cn: "奇策·财富分配方案", en: "Stratagem: Wealth Distribution Plan"),
        skill_name3: locale!(zh_cn: "秘器·猎人的七道具", en: "Secret Gadget: Hunter's Seven Tools"),
    };

    type SkillType = JahodaSkillType;
    const SKILL: Self::SkillType = JAHODA_SKILL;
    type DamageEnumType = JahodaDamageEnum;
    type RoleEnum = ();

    #[cfg(not(target_family = "wasm"))]
    const SKILL_MAP: CharacterSkillMap = CharacterSkillMap {
        skill1: skill_map!(JahodaDamageEnum
            Normal1 locale!(zh_cn: "一段伤害", en: "1st Hit DMG")
            Normal2 locale!(zh_cn: "二段伤害", en: "2nd Hit DMG")
            Normal3 locale!(zh_cn: "三段伤害", en: "3rd Hit DMG")
            AimedShot locale!(zh_cn: "瞄准射击", en: "Aimed Shot")
            FullyAimedShot locale!(zh_cn: "满蓄力瞄准射击", en: "Fully Aimed Shot")
        ),
        skill2: skill_map!(JahodaDamageEnum
            ESmoke locale!(zh_cn: "烟雾弹伤害", en: "Smoke Bomb DMG")
            ENotFull locale!(zh_cn: "秘藏瓶未装满伤害", en: "Not Full Bottle DMG")
            EFull locale!(zh_cn: "秘藏瓶装满伤害", en: "Full Bottle DMG")
            ECatBall locale!(zh_cn: "猫猫球伤害", en: "Cat Ball DMG")
        ),
        skill3: skill_map!(JahodaDamageEnum
            QDmg locale!(zh_cn: "技能伤害", en: "Skill DMG")
            QHelperDmg locale!(zh_cn: "猫型家用互助协调器伤害", en: "Helper DMG")
            QHelperHeal locale!(zh_cn: "猫型家用互助协调器治疗", en: "Helper Healing")
            QExtraHeal locale!(zh_cn: "额外治疗量", en: "Extra Healing")
        ),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG_DATA: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "p2_pyro",
            title: locale!(zh_cn: "索酬的巧计：火元素", en: "Compensated Tact: Pyro"),
            config: ItemConfigType::Bool { default: false }
        },
        ItemConfig {
            name: "p2_hydro",
            title: locale!(zh_cn: "索酬的巧计：水元素", en: "Compensated Tact: Hydro"),
            config: ItemConfigType::Bool { default: false }
        },
        ItemConfig {
            name: "p3_active",
            title: locale!(zh_cn: "天赋：蜜莓的嘉赏", en: "Berry's Reward"),
            config: ItemConfigType::Bool { default: false }
        },
        ItemConfig {
            name: "c6_active",
            title: locale!(zh_cn: "六命：最渺小的幸运", en: "Smallest Luck"),
            config: ItemConfigType::Bool { default: false }
        }
    ]);

    #[cfg(not(target_family = "wasm"))]
    const CONFIG_SKILL: Option<&'static [ItemConfig]> = None;

    fn damage_internal<D: DamageBuilder>(context: &DamageContext<'_, D::AttributeType>, s: usize, config: &CharacterSkillConfig, fumo: Option<Element>) -> D::Result {
        let s: JahodaDamageEnum = num::FromPrimitive::from_usize(s).unwrap();
        let s1 = context.character_common_data.skill1 - 1;
        let s2 = context.character_common_data.skill2 - 1;
        let s3 = context.character_common_data.skill3 - 1;

        let p2_pyro = context.attribute.get_value(AttributeName::USER1) > 0.5;
        let p2_hydro = context.attribute.get_value(AttributeName::USER2) > 0.5;

        let mut builder = D::new();

        if s == JahodaDamageEnum::QHelperHeal || s == JahodaDamageEnum::QExtraHeal {
            let (ratio, fixed) = if s == JahodaDamageEnum::QHelperHeal {
                (JAHODA_SKILL.q_helper_heal[s3], JAHODA_SKILL.q_helper_heal_fixed[s3])
            } else {
                (JAHODA_SKILL.q_extra_heal[s3], JAHODA_SKILL.q_extra_heal_fixed[s3])
            };
            let mut heal = ratio * context.attribute.get_value(AttributeName::ATK) + fixed;
            if p2_hydro {
                heal *= 1.2;
            }
            builder.add_extra_damage("技能倍率", heal);
            builder.heal(&context.attribute)
        } else {
            let ratio = match s {
                JahodaDamageEnum::Normal1 => JAHODA_SKILL.normal_dmg1[s1],
                JahodaDamageEnum::Normal2 => JAHODA_SKILL.normal_dmg2[s1] * 2.0,
                JahodaDamageEnum::Normal3 => JAHODA_SKILL.normal_dmg3[s1],
                JahodaDamageEnum::AimedShot => JAHODA_SKILL.aimed_shot[s1],
                JahodaDamageEnum::FullyAimedShot => JAHODA_SKILL.fully_aimed_shot[s1],
                JahodaDamageEnum::Plunging => JAHODA_SKILL.plunging_dmg[s1],
                JahodaDamageEnum::PlungingLow => JAHODA_SKILL.plunging_low[s1],
                JahodaDamageEnum::PlungingHigh => JAHODA_SKILL.plunging_high[s1],
                JahodaDamageEnum::ESmoke => JAHODA_SKILL.e_smoke[s2],
                JahodaDamageEnum::ENotFull => JAHODA_SKILL.e_not_full[s2],
                JahodaDamageEnum::EFull => JAHODA_SKILL.e_full[s2],
                JahodaDamageEnum::ECatBall => JAHODA_SKILL.e_cat_ball[s2],
                JahodaDamageEnum::QDmg => JAHODA_SKILL.q_dmg[s3],
                JahodaDamageEnum::QHelperDmg => {
                    let mut r = JAHODA_SKILL.q_helper_dmg[s3];
                    if p2_pyro {
                        r *= 1.3;
                    }
                    r
                },
                _ => 0.0,
            };

            builder.add_atk_ratio("技能倍率", ratio);

            let element = if s == JahodaDamageEnum::ECatBall || s == JahodaDamageEnum::QHelperDmg {
                if p2_pyro { Element::Pyro }
                else if p2_hydro { Element::Hydro }
                else { Element::Anemo }
            } else {
                s.get_element(fumo, Element::Physical)
            };

            builder.damage(
                &context.attribute,
                &context.enemy,
                element,
                s.get_skill_type(),
                context.character_common_data.level,
                fumo
            )
        }
    }

    fn new_effect<A: Attribute>(common_data: &CharacterCommonData, config: &CharacterConfig) -> Option<Box<dyn ChangeAttribute<A>>> {
        match config {
            CharacterConfig::Jahoda { p2_pyro, p2_hydro, p3_active, c6_active } => {
                Some(Box::new(JahodaEffect {
                    p2_pyro: *p2_pyro,
                    p2_hydro: *p2_hydro,
                    p3_active: *p3_active,
                    c6_active: *c6_active,
                    constellation: common_data.constellation as usize,
                }))
            }
            _ => None
        }
    }

    fn get_target_function_by_role(role_index: usize, team: &TeamQuantization, c: &CharacterCommonData, w: &WeaponCommonData) -> Box<dyn TargetFunction> {
        unimplemented!()
    }
}

pub struct JahodaEffect {
    pub p2_pyro: bool,
    pub p2_hydro: bool,
    pub p3_active: bool,
    pub c6_active: bool,
    pub constellation: usize,
}

impl<A: Attribute> ChangeAttribute<A> for JahodaEffect {
    fn change_attribute(&self, attribute: &mut A) {
        if self.p2_pyro {
            attribute.set_value_by(AttributeName::USER1, "雅珂达：火元素记录标记", 1.0);
        }
        if self.p2_hydro {
            attribute.set_value_by(AttributeName::USER2, "雅珂达：水元素记录标记", 1.0);
        }
        if self.p3_active {
            attribute.set_value_by(AttributeName::ElementalMastery, "雅珂达天赋：蜜莓的嘉赏", 100.0);
        }
        if self.c6_active {
            attribute.set_value_by(AttributeName::CriticalBase, "雅珂达六命：最渺小的幸运", 0.05);
            attribute.set_value_by(AttributeName::CriticalDamageBase, "雅珂达六命：最渺小的幸运", 0.4);
        }
    }
}



