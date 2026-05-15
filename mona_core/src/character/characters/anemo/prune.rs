use crate::attribute::{Attribute, AttributeName, AttributeCommon};
use crate::character::{CharacterConfig, CharacterName, CharacterStaticData};
use crate::character::character_common_data::CharacterCommonData;
use crate::character::character_sub_stat::CharacterSubStatFamily;
use crate::character::macros::{damage_enum, skill_map};
use crate::character::skill_config::CharacterSkillConfig;
use crate::character::traits::{CharacterSkillMap, CharacterSkillMapItem, CharacterTrait};
use crate::common::{ChangeAttribute, Element, SkillType, WeaponType};
use crate::common::i18n::{locale, hit_n_dmg, plunging_dmg, charged_dmg};
use crate::common::item_config_type::{ItemConfig, ItemConfigType};
use crate::damage::damage_builder::DamageBuilder;
use crate::damage::DamageContext;
use crate::target_functions::TargetFunction;
use crate::team::TeamQuantization;
use crate::weapon::weapon_common_data::WeaponCommonData;

pub struct PruneSkillType {
    pub normal_dmg1: [f64; 15],
    pub normal_dmg2: [f64; 15],
    pub normal_dmg3: [f64; 15],
    pub charged_dmg: [f64; 15],
    pub plunging_dmg1: [f64; 15],
    pub plunging_dmg2: [f64; 15],
    pub plunging_dmg3: [f64; 15],

    pub e_dmg1: [f64; 15],          // 叮铃铃·猎魔之音 风元素
    pub e_dmg2: [f64; 15],          // 咚锵锵·裁魔之惩 元素转化

    pub q_dmg1: [f64; 15],          // 铃鸣·狩魔之刻 释放伤害
    pub q_dmg2: [f64; 15],          // 诱巫饵铃 寻猎攻击
}

pub const PRUNE_SKILL: PruneSkillType = PruneSkillType {
    normal_dmg1: [0.4862, 0.5227, 0.5591, 0.6078, 0.6442, 0.6807, 0.7293, 0.7779, 0.8266, 0.8752, 0.9238, 0.9724, 1.0332, 1.094, 1.1547],
    normal_dmg2: [0.4828, 0.519, 0.5552, 0.6035, 0.6397, 0.6759, 0.7242, 0.7725, 0.8208, 0.8691, 0.9173, 0.9656, 1.026, 1.0863, 1.1467],
    normal_dmg3: [0.6798, 0.7308, 0.7817, 0.8497, 0.9007, 0.9517, 1.0197, 1.0876, 1.1556, 1.2236, 1.2916, 1.3595, 1.4445, 1.5295, 1.6144],
    charged_dmg: [1.3352, 1.4353, 1.5355, 1.669, 1.7691, 1.8693, 2.0028, 2.1363, 2.2698, 2.4034, 2.5369, 2.6704, 2.8373, 3.0042, 3.1711],
    plunging_dmg1: [0.5683, 0.6145, 0.6608, 0.7269, 0.7731, 0.826, 0.8987, 0.9714, 1.0441, 1.1234, 1.2027, 1.282, 1.3612, 1.4405, 1.5198],
    plunging_dmg2: [1.1363, 1.2288, 1.3213, 1.4535, 1.5459, 1.6517, 1.797, 1.9423, 2.0877, 2.2462, 2.4048, 2.5634, 2.7219, 2.8805, 3.039],
    plunging_dmg3: [1.4193, 1.5349, 1.6504, 1.8154, 1.931, 2.063, 2.2445, 2.4261, 2.6076, 2.8057, 3.0037, 3.2018, 3.3998, 3.5979, 3.7959],

    e_dmg1: [1.6744, 1.8, 1.9256, 2.093, 2.2186, 2.3442, 2.5116, 2.679, 2.8465, 3.0139, 3.1814, 3.3488, 3.5581, 3.7674, 3.9767],
    e_dmg2: [2.0456, 2.199, 2.3524, 2.557, 2.7104, 2.8638, 3.0684, 3.273, 3.4775, 3.6821, 3.8866, 4.0912, 4.3469, 4.6026, 4.8583],

    q_dmg1: [0.9696, 1.0423, 1.115, 1.212, 1.2847, 1.3574, 1.4544, 1.5514, 1.6483, 1.7453, 1.8422, 1.9392, 2.0604, 2.1816, 2.3028],
    q_dmg2: [0.7044, 0.7572, 0.8101, 0.8805, 0.9333, 0.9862, 1.0566, 1.127, 1.1975, 1.2679, 1.3384, 1.4088, 1.4969, 1.5849, 1.673],
};

damage_enum!(
    PruneDamageEnum
    Normal1
    Normal2
    Normal3
    Charged
    Plunging1
    Plunging2
    Plunging3
    E1
    E2Pyro
    E2Hydro
    E2Cryo
    E2Electro
    Q1
    Q2
    A1HammerPyro
    A1HammerHydro
    A1HammerCryo
    A1HammerElectro
    C4BouncePyro
    C4BounceHydro
    C4BounceCryo
    C4BounceElectro
);

impl PruneDamageEnum {
    pub fn get_skill_type(&self) -> SkillType {
        use PruneDamageEnum::*;
        match *self {
            Normal1 | Normal2 | Normal3 => SkillType::NormalAttack,
            Charged => SkillType::ChargedAttack,
            Plunging1 => SkillType::PlungingAttackInAction,
            Plunging2 | Plunging3 => SkillType::PlungingAttackOnGround,
            E1 | E2Pyro | E2Hydro | E2Cryo | E2Electro => SkillType::ElementalSkill,
            _ => SkillType::ElementalBurst,
        }
    }

    pub fn get_element(&self) -> Element {
        use PruneDamageEnum::*;
        match *self {
            E2Pyro | A1HammerPyro | C4BouncePyro => Element::Pyro,
            E2Hydro | A1HammerHydro | C4BounceHydro => Element::Hydro,
            E2Cryo | A1HammerCryo | C4BounceCryo => Element::Cryo,
            E2Electro | A1HammerElectro | C4BounceElectro => Element::Electro,
            _ => Element::Anemo,
        }
    }
}

pub struct PruneEffect {
    pub constellation: usize,
    pub has_talent2: bool,
    // 隐藏天赋「魔女的前夜礼」: 队伍≥2魔导角色 触发反应 → +60% ATK，扩散额外 +30% ATK
    pub arcane_atk_active: bool,
    pub arcane_swirl_atk_active: bool,
    // A4 振铃同心 自身伤害加成：基于布伦妮超过2000的ATK，每点 +0.025% 伤害，上限 +50%
    pub a4_active: bool,
    // C2 寻猎魔女: 「诱巫饱铃」「寻猎」模式 → +10% ATK
    pub c2_hunt_active: bool,
    // C2 寻猎魔女: 另外每次命中上一层 → +5% ATK，上限6层(+30%)
    pub c2_hit_stack: usize,
    // C6 全队反应触发后, 振铃同心角色 +350 攻击力 (Prune 自身也包括)
    pub c6_buff_active: bool,
}

impl<A: Attribute> ChangeAttribute<A> for PruneEffect {
    fn change_attribute(&self, attribute: &mut A) {
        // 隐藏天赋「魔女的前夜礼·寻魔之誓」: 魔导·秘仪
        if self.arcane_atk_active {
            attribute.add_atk_percentage("魔导·秘仪", 0.60);
            if self.arcane_swirl_atk_active {
                attribute.add_atk_percentage("魔导·秘仪·扩散", 0.30);
            }
        }

        // A4 振铃同心：自身也获得「振铃鼓舞」伤害加成。
        // 使用 add_edge1 读取最终 ATK，避免手动输入。
        if self.has_talent2 && self.a4_active {
            attribute.add_edge1(
                AttributeName::ATK,
                AttributeName::BonusBase,
                Box::new(|atk, _| ((atk - 2000.0).max(0.0) * 0.00025).min(0.50)),
                Box::new(|_x, _y, _z| (0.0, 0.0)),
                "天赋「振铃同心」"
            );
        }

        // C2 寻猎魔女 基础 +10%
        if self.constellation >= 2 && self.c2_hunt_active {
            attribute.add_atk_percentage("C2「寻猎魔女」", 0.10);
        }
        // C2 寻猎魔女 命中层数 (最多 6 层 × 5% = +30%)
        if self.constellation >= 2 {
            let stacks = self.c2_hit_stack.min(6);
            if stacks > 0 {
                attribute.add_atk_percentage("C2「寻猎魔女」命中层数", 0.05 * stacks as f64);
            }
        }

        // C6 振铃同心 +350 攻击力
        if self.constellation >= 6 && self.c6_buff_active {
            attribute.set_value_by(AttributeName::ATKFixed, "C6「故事结尾在这儿」", 350.0);
        }
    }
}

pub struct Prune;

impl CharacterTrait for Prune {
    const STATIC_DATA: CharacterStaticData = CharacterStaticData {
        name: CharacterName::Prune,
        internal_name: "Prune",
        name_locale: locale!(
            zh_cn: "布伦妮",
            en: "Prune"
        ),
        element: Element::Anemo,
        hp: [811.0, 2085.0, 2691.0, 4031.0, 4461.0, 5132.0, 5706.0, 6376.0, 6807.0, 7477.0, 7907.0, 8578.0, 9008.0, 9679.0, 10348.0],
        atk: [18.52, 47.58, 61.41, 91.99, 101.82, 117.12, 130.23, 145.53, 155.36, 170.64, 180.47, 195.76, 205.6, 220.89, 277.25],
        def: [48.64, 124.96, 161.3, 241.6, 267.42, 307.6, 342.02, 382.2, 408.02, 448.15, 473.97, 514.15, 539.97, 580.14, 620.27],
        sub_stat: CharacterSubStatFamily::ATK240,
        weapon_type: WeaponType::Catalyst,
        star: 5,
        skill_name1: locale!(
            zh_cn: "普通攻击·隆咚咚·破魔之锤",
            en: "Normal Attack: Bang-Boom-Bash, Hammer of Bane"
        ),
        skill_name2: locale!(
            zh_cn: "叮铃铃·猎魔之音",
            en: "Ring-A-Ling, Sound of the Hunt"
        ),
        skill_name3: locale!(
            zh_cn: "铃鸣·狩魔之刻",
            en: "Bell Toll, Hour of the Hunt"
        ),
    };
    type SkillType = PruneSkillType;
    const SKILL: Self::SkillType = PRUNE_SKILL;
    type DamageEnumType = PruneDamageEnum;
    type RoleEnum = ();

    #[cfg(not(target_family = "wasm"))]
    const SKILL_MAP: CharacterSkillMap = CharacterSkillMap {
        skill1: skill_map!(
            PruneDamageEnum
            Normal1 hit_n_dmg!(1)
            Normal2 hit_n_dmg!(2)
            Normal3 hit_n_dmg!(3)
            Charged charged_dmg!()
            Plunging1 plunging_dmg!(1)
            Plunging2 plunging_dmg!(2)
            Plunging3 plunging_dmg!(3)
        ),
        skill2: skill_map!(
            PruneDamageEnum
            E1 locale!(zh_cn: "叮铃铃·猎魔之音伤害", en: "Ring-A-Ling DMG")
            E2Pyro locale!(zh_cn: "咚锵锵·裁魔之惩伤害-火", en: "Bang-Clang DMG-Pyro")
            E2Hydro locale!(zh_cn: "咚锵锵·裁魔之惩伤害-水", en: "Bang-Clang DMG-Hydro")
            E2Cryo locale!(zh_cn: "咚锵锵·裁魔之惩伤害-冰", en: "Bang-Clang DMG-Cryo")
            E2Electro locale!(zh_cn: "咚锵锵·裁魔之惩伤害-雷", en: "Bang-Clang DMG-Electro")
        ),
        skill3: skill_map!(
            PruneDamageEnum
            Q1 locale!(zh_cn: "铃鸣·狩魔之刻伤害", en: "Bell Toll DMG")
            Q2 locale!(zh_cn: "诱巫饱铃伤害", en: "Witch-Luring Bell DMG")
            A1HammerPyro locale!(zh_cn: "天赋「裁断追惩」狩灾誓锤伤害-火", en: "A1 Hammer DMG-Pyro")
            A1HammerHydro locale!(zh_cn: "天赋「裁断追惩」狩灾誓锤伤害-水", en: "A1 Hammer DMG-Hydro")
            A1HammerCryo locale!(zh_cn: "天赋「裁断追惩」狩灾誓锤伤害-冰", en: "A1 Hammer DMG-Cryo")
            A1HammerElectro locale!(zh_cn: "天赋「裁断追惩」狩灾誓锤伤害-雷", en: "A1 Hammer DMG-Electro")
            C4BouncePyro locale!(zh_cn: "C4「循风同行回头看」弹起伤害-火", en: "C4 Bounce DMG-Pyro")
            C4BounceHydro locale!(zh_cn: "C4「循风同行回头看」弹起伤害-水", en: "C4 Bounce DMG-Hydro")
            C4BounceCryo locale!(zh_cn: "C4「循风同行回头看」弹起伤害-冰", en: "C4 Bounce DMG-Cryo")
            C4BounceElectro locale!(zh_cn: "C4「循风同行回头看」弹起伤害-雷", en: "C4 Bounce DMG-Electro")
        ),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG_DATA: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "arcane_atk_active",
            title: locale!(
                zh_cn: "魔导·秘仪：攻击力 +60%",
                en: "Arcane Mystery: ATK +60%"
            ),
            config: ItemConfigType::Bool { default: true }
        },
        ItemConfig {
            name: "arcane_swirl_atk_active",
            title: locale!(
                zh_cn: "魔导·秘仪：扩散反应额外 +30% 攻击力",
                en: "Arcane Mystery Swirl: Extra ATK +30%"
            ),
            config: ItemConfigType::Bool { default: true }
        },
        ItemConfig {
            name: "a4_active",
            title: locale!(
                zh_cn: "天赋「振铃同心」",
                en: "A4 Bell-Ringing Heart: +0.025% DMG per ATK above 2000 (cap +50%)"
            ),
            config: ItemConfigType::Bool { default: true }
        },
        ItemConfig {
            name: "c2_hunt_active",
            title: locale!(
                zh_cn: "二命：寻猎模式 +10% 攻击力",
                en: "C2 Witch Hunter Hunt Mode +10% ATK"
            ),
            config: ItemConfigType::Bool { default: true }
        },
        ItemConfig {
            name: "c2_hit_stack",
            title: locale!(
                zh_cn: "二命：命中层数（0~6，每层 +5% 攻击力）",
                en: "C2 Witch Hunter Hit Stacks (0~6, +5% ATK each)"
            ),
            config: ItemConfigType::Int { min: 0, max: 6, default: 6 }
        },
        ItemConfig {
            name: "c6_buff_active",
            title: locale!(
                zh_cn: "六命：+350 攻击力",
                en: "C6: +350 Flat ATK"
            ),
            config: ItemConfigType::Bool { default: true }
        },
    ]);

    fn damage_internal<D: DamageBuilder>(
        context: &DamageContext<'_, D::AttributeType>,
        s: usize,
        _config: &CharacterSkillConfig,
        fumo: Option<Element>
    ) -> D::Result {
        let s: PruneDamageEnum = num::FromPrimitive::from_usize(s).unwrap();
        let (s1, s2, s3) = context.character_common_data.get_3_skill();

        use PruneDamageEnum::*;
        let mut builder = D::new();

        let ratio = match s {
            Normal1 => PRUNE_SKILL.normal_dmg1[s1],
            Normal2 => PRUNE_SKILL.normal_dmg2[s1],
            Normal3 => PRUNE_SKILL.normal_dmg3[s1],
            Charged => PRUNE_SKILL.charged_dmg[s1],
            Plunging1 => PRUNE_SKILL.plunging_dmg1[s1],
            Plunging2 => PRUNE_SKILL.plunging_dmg2[s1],
            Plunging3 => PRUNE_SKILL.plunging_dmg3[s1],
            E1 => PRUNE_SKILL.e_dmg1[s2],
            E2Pyro | E2Hydro | E2Cryo | E2Electro => PRUNE_SKILL.e_dmg2[s2],
            Q1 => PRUNE_SKILL.q_dmg1[s3],
            Q2 => PRUNE_SKILL.q_dmg2[s3],
            A1HammerPyro | A1HammerHydro | A1HammerCryo | A1HammerElectro => 1.50,
            C4BouncePyro | C4BounceHydro | C4BounceCryo | C4BounceElectro => 0.80,
        };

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
        let (arcane_atk_active, arcane_swirl_atk_active, a4_active, c2_hunt_active, c2_hit_stack, c6_buff_active) = match *config {
            CharacterConfig::Prune { arcane_atk_active, arcane_swirl_atk_active, a4_active, c2_hunt_active, c2_hit_stack, c6_buff_active } =>
                (arcane_atk_active, arcane_swirl_atk_active, a4_active, c2_hunt_active, c2_hit_stack, c6_buff_active),
            _ => (true, true, true, true, 6, true),
        };

        Some(Box::new(PruneEffect {
            constellation: common_data.constellation as usize,
            has_talent2: common_data.has_talent2,
            arcane_atk_active,
            arcane_swirl_atk_active,
            a4_active,
            c2_hunt_active,
            c2_hit_stack,
            c6_buff_active,
        }))
    }

    fn get_target_function_by_role(_role_index: usize, _team: &TeamQuantization, _c: &CharacterCommonData, _w: &WeaponCommonData) -> Box<dyn TargetFunction> {
        Box::new(crate::target_functions::target_functions::PruneDefaultTargetFunction)
    }
}
