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

pub struct ManekinaSkillType {
    pub normal_dmg1: [f64; 15],
    pub normal_dmg2: [f64; 15],
    pub normal_dmg3: [f64; 15],
    pub normal_dmg4: [f64; 15],
    pub charged_dmg1: [f64; 15],
    pub charged_dmg2: [f64; 15],
    pub plunging_dmg: [f64; 15],
    pub plunging_low: [f64; 15],
    pub plunging_high: [f64; 15],
    pub e_dmg: [f64; 15],
    pub q_dmg1: [f64; 15],
    pub q_dmg2: [f64; 15],
    pub p1_dmg: f64,
}

pub const MANEKINA_SKILL: ManekinaSkillType = ManekinaSkillType {
    normal_dmg1: [0.518, 0.5602, 0.6023, 0.6626, 0.7047, 0.7529, 0.8192, 0.8854, 0.9517, 1.0239, 1.0962, 1.1685, 1.2408, 1.3131, 1.3853],
    normal_dmg2: [0.4971, 0.5376, 0.578, 0.6358, 0.6763, 0.7226, 0.7861, 0.8497, 0.9133, 0.9827, 1.052, 1.1214, 1.1908, 1.2601, 1.3295],
    normal_dmg3: [0.337, 0.3644, 0.3918, 0.431, 0.4584, 0.4898, 0.5329, 0.576, 0.6191, 0.6661, 0.7131, 0.7601, 0.8071, 0.8542, 0.9012],
    normal_dmg4: [0.8093, 0.8752, 0.9411, 1.0352, 1.1011, 1.1764, 1.2799, 1.3834, 1.4869, 1.5999, 1.7128, 1.8257, 1.9386, 2.0516, 2.1645],
    charged_dmg1: [0.5263, 0.5692, 0.612, 0.6732, 0.716, 0.765, 0.8323, 0.8996, 0.967, 1.0404, 1.1138, 1.1873, 1.2607, 1.3342, 1.4076],
    charged_dmg2: [0.5908, 0.6389, 0.687, 0.7557, 0.8038, 0.8588, 0.9343, 1.0099, 1.0855, 1.1679, 1.2503, 1.3328, 1.4152, 1.4977, 1.5801],
    plunging_dmg: [0.6393, 0.6914, 0.7434, 0.8177, 0.8698, 0.9293, 1.011, 1.0928, 1.1746, 1.2638, 1.353, 1.4422, 1.5314, 1.6206, 1.7098],
    plunging_low: [1.2784, 1.3824, 1.4865, 1.6351, 1.7392, 1.8581, 2.0216, 2.1851, 2.3486, 2.527, 2.7054, 2.8838, 3.0622, 3.2405, 3.4189],
    plunging_high: [1.5968, 1.7267, 1.8567, 2.0424, 2.1723, 2.3209, 2.5251, 2.7293, 2.9336, 3.1564, 3.3792, 3.602, 3.8248, 4.0476, 4.2704],
    e_dmg: [1.344, 1.4448, 1.5456, 1.68, 1.7808, 1.8816, 2.016, 2.1504, 2.2848, 2.4192, 2.5536, 2.688, 2.856, 3.024, 3.192],
    q_dmg1: [3.24, 3.483, 3.726, 4.05, 4.293, 4.536, 4.86, 5.184, 5.508, 5.832, 6.156, 6.48, 6.885, 7.29, 7.695],
    q_dmg2: [0.28, 0.301, 0.322, 0.35, 0.371, 0.392, 0.42, 0.448, 0.476, 0.504, 0.532, 0.56, 0.595, 0.63, 0.665],
    p1_dmg: 2.0,
};

damage_enum!(ManekinaDamageEnum
    Normal1
    Normal2
    Normal3
    Normal4
    Charged1
    Charged2
    Plunging
    PlungingLow
    PlungingHigh
    EDmg
    QDmg1
    QDmg2
    P1Dmg
);

impl ManekinaDamageEnum {
    pub fn get_element(&self, element: Element, infusion: bool) -> Element {
        match self {
            ManekinaDamageEnum::Normal1 | ManekinaDamageEnum::Normal2 | ManekinaDamageEnum::Normal3 | ManekinaDamageEnum::Normal4 |
            ManekinaDamageEnum::Charged1 | ManekinaDamageEnum::Charged2 |
            ManekinaDamageEnum::Plunging | ManekinaDamageEnum::PlungingLow | ManekinaDamageEnum::PlungingHigh => {
                if infusion {
                    element
                } else {
                    Element::Physical
                }
            },
            _ => element
        }
    }

    pub fn get_skill_type(&self) -> SkillType {
        match self {
            ManekinaDamageEnum::Normal1 | ManekinaDamageEnum::Normal2 | ManekinaDamageEnum::Normal3 | ManekinaDamageEnum::Normal4 => SkillType::NormalAttack,
            ManekinaDamageEnum::Charged1 | ManekinaDamageEnum::Charged2 => SkillType::ChargedAttack,
            ManekinaDamageEnum::Plunging => SkillType::PlungingAttackInAction,
            ManekinaDamageEnum::PlungingLow | ManekinaDamageEnum::PlungingHigh => SkillType::PlungingAttackOnGround,
            ManekinaDamageEnum::EDmg => SkillType::ElementalSkill,
            ManekinaDamageEnum::QDmg1 | ManekinaDamageEnum::QDmg2 | ManekinaDamageEnum::P1Dmg => SkillType::ElementalBurst,
        }
    }
}

pub struct ManekinaPyro;

impl CharacterTrait for ManekinaPyro {
    const STATIC_DATA: CharacterStaticData = CharacterStaticData {
        name: CharacterName::ManekinaPyro,
        internal_name: "ManekinaPyro",
        name_locale: locale!(zh_cn: "奇偶·火", en: "Manekina (Pyro)"),
        element: Element::Pyro,
        hp: [912.0, 2342.0, 3024.0, 4529.0, 5013.0, 5766.0, 6411.0, 7164.0, 7648.0, 8401.0, 8885.0, 9638.0, 10122.0, 10875.0, 11627.0],
        atk: [17.0, 45.0, 59.0, 88.0, 97.0, 112.0, 125.0, 139.0, 149.0, 164.0, 173.0, 188.0, 197.0, 212.0, 266.0],
        def: [57.0, 147.0, 189.0, 284.0, 314.0, 361.0, 402.0, 449.0, 480.0, 527.0, 557.0, 604.0, 635.0, 682.0, 729.0],
        sub_stat: CharacterSubStatFamily::ATK240,
        weapon_type: WeaponType::Sword,
        star: 5,
        skill_name1: locale!(zh_cn: "外域剑术·安谨守望", en: "Otherworld Swordplay: Serene Watch"),
        skill_name2: locale!(zh_cn: "戒惩轰击", en: "Punitive Bombardment"),
        skill_name3: locale!(zh_cn: "禁入限区", en: "Forbidden Zone"),
    };

    type SkillType = ManekinaSkillType;
    const SKILL: Self::SkillType = MANEKINA_SKILL;
    type DamageEnumType = ManekinaDamageEnum;
    type RoleEnum = ();

    #[cfg(not(target_family = "wasm"))]
    const SKILL_MAP: CharacterSkillMap = CharacterSkillMap {
        skill1: skill_map!(ManekinaDamageEnum
            Normal1 locale!(zh_cn: "一段伤害", en: "1-Hit DMG")
            Normal2 locale!(zh_cn: "二段伤害", en: "2-Hit DMG")
            Normal3 locale!(zh_cn: "三段伤害", en: "3-Hit DMG")
            Normal4 locale!(zh_cn: "四段伤害", en: "4-Hit DMG")
            Charged1 locale!(zh_cn: "重击伤害1", en: "Charged Attack DMG 1")
            Charged2 locale!(zh_cn: "重击伤害2", en: "Charged Attack DMG 2")
            Plunging locale!(zh_cn: "下坠期间伤害", en: "Plunging DMG")
            PlungingLow locale!(zh_cn: "低空坠地冲击伤害", en: "Low Plunge DMG")
            PlungingHigh locale!(zh_cn: "高空坠地冲击伤害", en: "High Plunge DMG")
        ),
        skill2: skill_map!(ManekinaDamageEnum
            EDmg locale!(zh_cn: "技能伤害", en: "Skill DMG")
        ),
        skill3: skill_map!(ManekinaDamageEnum
            QDmg1 locale!(zh_cn: "禁限区域生成伤害", en: "Forbidden Zone Generation DMG")
            QDmg2 locale!(zh_cn: "禁限区域踏入伤害", en: "Forbidden Zone Entry DMG")
            P1Dmg locale!(zh_cn: "战域重划爆炸伤害", en: "Forbidden Zone Explosion DMG")
        ),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG_DATA: Option<&'static [ItemConfig]> = None;

    #[cfg(not(target_family = "wasm"))]
    const CONFIG_SKILL: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "e_infusion",
            title: locale!(zh_cn: "元素转化", en: "Elemental Infusion"),
            config: ItemConfigType::Bool { default: true }
        },
    ]);

    fn damage_internal<D: DamageBuilder>(context: &DamageContext<'_, D::AttributeType>, s: usize, config: &CharacterSkillConfig, fumo: Option<Element>) -> D::Result {
        let s: ManekinaDamageEnum = num::FromPrimitive::from_usize(s).unwrap();
        let (s1, s2, s3) = context.character_common_data.get_3_skill();

        let infusion = match config {
            CharacterSkillConfig::ManekinaAnemo { e_infusion } => *e_infusion,
            CharacterSkillConfig::ManekinaCryo { e_infusion } => *e_infusion,
            CharacterSkillConfig::ManekinaDendro { e_infusion } => *e_infusion,
            CharacterSkillConfig::ManekinaElectro { e_infusion } => *e_infusion,
            CharacterSkillConfig::ManekinaGeo { e_infusion } => *e_infusion,
            CharacterSkillConfig::ManekinaHydro { e_infusion } => *e_infusion,
            CharacterSkillConfig::ManekinaPyro { e_infusion } => *e_infusion,
            _ => false
        };

        let element = Self::STATIC_DATA.element;

        let mut builder = D::new();
        match s {
            ManekinaDamageEnum::Normal1 => builder.add_atk_ratio("技能倍率", MANEKINA_SKILL.normal_dmg1[s1]),
            ManekinaDamageEnum::Normal2 => builder.add_atk_ratio("技能倍率", MANEKINA_SKILL.normal_dmg2[s1]),
            ManekinaDamageEnum::Normal3 => builder.add_atk_ratio("技能倍率", MANEKINA_SKILL.normal_dmg3[s1]),
            ManekinaDamageEnum::Normal4 => builder.add_atk_ratio("技能倍率", MANEKINA_SKILL.normal_dmg4[s1]),
            ManekinaDamageEnum::Charged1 => builder.add_atk_ratio("技能倍率", MANEKINA_SKILL.charged_dmg1[s1]),
            ManekinaDamageEnum::Charged2 => builder.add_atk_ratio("技能倍率", MANEKINA_SKILL.charged_dmg2[s1]),
            ManekinaDamageEnum::Plunging => builder.add_atk_ratio("技能倍率", MANEKINA_SKILL.plunging_dmg[s1]),
            ManekinaDamageEnum::PlungingLow => builder.add_atk_ratio("技能倍率", MANEKINA_SKILL.plunging_low[s1]),
            ManekinaDamageEnum::PlungingHigh => builder.add_atk_ratio("技能倍率", MANEKINA_SKILL.plunging_high[s1]),
            ManekinaDamageEnum::EDmg => builder.add_atk_ratio("技能倍率", MANEKINA_SKILL.e_dmg[s2]),
            ManekinaDamageEnum::QDmg1 => builder.add_atk_ratio("技能倍率", MANEKINA_SKILL.q_dmg1[s3]),
            ManekinaDamageEnum::QDmg2 => builder.add_atk_ratio("技能倍率", MANEKINA_SKILL.q_dmg2[s3]),
            ManekinaDamageEnum::P1Dmg => builder.add_atk_ratio("技能倍率", MANEKINA_SKILL.p1_dmg),
        }

        builder.damage(
            &context.attribute,
            &context.enemy,
            s.get_element(element, infusion),
            s.get_skill_type(),
            context.character_common_data.level,
            fumo
        )
    }

    fn new_effect<A: Attribute>(_common_data: &CharacterCommonData, _config: &CharacterConfig) -> Option<Box<dyn ChangeAttribute<A>>> {
        None
    }

    fn get_target_function_by_role(_role_index: usize, _team: &TeamQuantization, _character: &CharacterCommonData, _weapon: &WeaponCommonData) -> Box<dyn TargetFunction> {
        Box::new(crate::target_functions::target_functions::pyro::manekina_default::ManekinaDefaultTargetFunction)
    }
}
