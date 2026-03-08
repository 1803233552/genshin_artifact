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

pub use super::super::pyro::manekina_pyro::{MANEKINA_SKILL, ManekinaSkillType, ManekinaDamageEnum};

pub struct ManekinaElectro;

impl CharacterTrait for ManekinaElectro {
    const STATIC_DATA: CharacterStaticData = CharacterStaticData {
        name: CharacterName::ManekinaElectro,
        internal_name: "ManekinaElectro",
        name_locale: locale!(zh_cn: "奇偶·雷", en: "Manekina (Electro)"),
        element: Element::Electro,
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
            CharacterSkillConfig::ManekinaElectro { e_infusion } => *e_infusion,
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
