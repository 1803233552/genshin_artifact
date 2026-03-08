use crate::attribute::{Attribute, AttributeName, AttributeCommon};
use crate::character::character_common_data::CharacterCommonData;
use crate::character::character_sub_stat::CharacterSubStatFamily;
use crate::character::{CharacterConfig, CharacterName, CharacterStaticData};
use crate::character::macros::damage_enum;
use crate::character::prelude::CharacterTrait;
use crate::character::skill_config::CharacterSkillConfig;
use crate::character::traits::{CharacterSkillMap, CharacterSkillMapItem};
use crate::common::{ChangeAttribute, Element, SkillType, StatName, WeaponType};
use crate::damage::damage_builder::DamageBuilder;
use crate::damage::DamageContext;
use crate::target_functions::target_functions::ZhongliDefaultTargetFunction;
use crate::target_functions::TargetFunction;
use crate::team::TeamQuantization;
use crate::weapon::weapon_common_data::WeaponCommonData;
use crate::common::i18n::{charged_dmg, hit_n_dmg, locale, plunging_dmg};
use crate::common::item_config_type::{ItemConfig, ItemConfigType};

pub struct ZhongliSkillType {
    pub normal_dmg1: [f64; 15],
    pub normal_dmg2: [f64; 15],
    pub normal_dmg3: [f64; 15],
    pub normal_dmg4: [f64; 15],
    pub normal_dmg5: [f64; 15],
    pub normal_dmg6: [f64; 15],
    pub charged_dmg1: [f64; 15],
    pub plunging_dmg1: [f64; 15],
    pub plunging_dmg2: [f64; 15],
    pub plunging_dmg3: [f64; 15],

    pub elemental_skill_dmg1: [f64; 15],
    pub elemental_skill_dmg2: [f64; 15],
    pub elemental_skill_dmg3: [f64; 15],
    pub elemental_skill_shield_base: [f64; 15],
    pub elemental_skill_shield_additional: [f64; 15],

    pub elemental_burst_dmg1: [f64; 15],
}

pub const ZHONGLI_SKILL: ZhongliSkillType = ZhongliSkillType {
    normal_dmg1: [0.3077, 0.3327, 0.3578, 0.3936, 0.4186, 0.4472, 0.4866, 0.5259, 0.5653, 0.6082, 0.6574, 0.7153, 0.7731, 0.831, 0.8941],
    normal_dmg2: [0.3115, 0.3369, 0.3622, 0.3985, 0.4238, 0.4528, 0.4926, 0.5325, 0.5723, 0.6158, 0.6656, 0.7242, 0.7827, 0.8413, 0.9052],
    normal_dmg3: [0.3858, 0.4172, 0.4486, 0.4934, 0.5248, 0.5607, 0.61, 0.6594, 0.7087, 0.7626, 0.8242, 0.8968, 0.9693, 1.0418, 1.121],
    normal_dmg4: [0.4294, 0.4643, 0.4993, 0.5492, 0.5842, 0.6241, 0.679, 0.734, 0.7889, 0.8488, 0.9174, 0.9982, 1.0789, 1.1597, 1.2477],
    normal_dmg5: [0.1075, 0.1163, 0.125, 0.1375, 0.1463, 0.1563, 0.17, 0.1838, 0.1975, 0.2125, 0.2297, 0.2499, 0.2701, 0.2903, 0.3124],
    normal_dmg6: [0.545, 0.5893, 0.6337, 0.697, 0.7414, 0.7921, 0.8618, 0.9315, 1.0012, 1.0773, 1.1644, 1.2669, 1.3693, 1.4718, 1.5836],
    charged_dmg1: [1.1103, 1.2006, 1.291, 1.4201, 1.5105, 1.6138, 1.7558, 1.8978, 2.0398, 2.1947, 2.3722, 2.581, 2.7897, 2.9985, 3.2262],
    plunging_dmg1: [0.6393, 0.6914, 0.7434, 0.8177, 0.8698, 0.9293, 1.011, 1.0928, 1.1746, 1.2638, 1.353, 1.4422, 1.5314, 1.6206, 1.7098],
    plunging_dmg2: [1.2784, 1.3824, 1.4865, 1.6351, 1.7392, 1.8581, 2.0216, 2.1851, 2.3486, 2.527, 2.7054, 2.8838, 3.0622, 3.2405, 3.4189],
    plunging_dmg3: [1.5968, 1.7267, 1.8567, 2.0424, 2.1723, 2.3209, 2.5251, 2.7293, 2.9336, 3.1564, 3.3792, 3.602, 3.8248, 4.0476, 4.2704],
    elemental_skill_dmg1: [0.16, 0.172, 0.184, 0.2, 0.212, 0.224, 0.24, 0.256, 0.272, 0.288, 0.304, 0.32, 0.34, 0.36, 0.38],
    elemental_skill_dmg2: [0.32, 0.344, 0.368, 0.4, 0.424, 0.448, 0.48, 0.512, 0.544, 0.576, 0.608, 0.64, 0.68, 0.72, 0.76],
    elemental_skill_dmg3: [0.8, 0.86, 0.92, 1., 1.06, 1.12, 1.2, 1.28, 1.36, 1.44, 1.52, 1.6, 1.7, 1.8, 1.9],
    elemental_skill_shield_base: [1232.0, 1356.0, 1489.0, 1633.0, 1787.0, 1951.0, 2126.0, 2311.0, 2506.0, 2712.0, 2927.0, 3153.0, 3389.0, 3636.0, 3893.0],
    elemental_skill_shield_additional: [0.128, 0.1376, 0.1472, 0.16, 0.1696, 0.1792, 0.192, 0.2048, 0.2176, 0.2304, 0.2432, 0.256, 0.272, 0.288, 0.304],
    elemental_burst_dmg1: [4.0108, 4.4444, 4.878, 5.42, 5.9078, 6.3956, 7.046, 7.6964, 8.3468, 8.9972, 9.6476, 10.298, 10.84, 11.382, 11.924]
};

pub const ZHONGLI_STATIC_DATA: CharacterStaticData = CharacterStaticData {
    name: CharacterName::Zhongli,
    internal_name: "Zhongli",
    element:Element::Geo,
    hp: [1144.0, 2967.0, 3948.0, 5908.0, 6605.0, 7599.0, 8528.0, 9533.0, 10230.0, 11243.0, 11940.0, 12965.0, 13662.0, 14695.0, 15740.0],
    atk: [20.0, 51.0, 67.0, 101.0, 113.0, 130.0, 146.0, 163.0, 175.0, 192.0, 204.0, 222.0, 233.0, 251.0, 308.0],
    def: [57.0, 149.0, 198.0, 297.0, 332.0, 382.0, 428.0, 479.0, 514.0, 564.0, 599.0, 651.0, 686.0, 738.0, 790.0],
    sub_stat: CharacterSubStatFamily::Bonus288(StatName::GeoBonus),
    weapon_type: WeaponType::Polearm,
    star: 5,
    skill_name1: locale!(
        zh_cn: "普通攻击·岩雨",
        en: "Normal Attack: Rain of Stone",
    ),
    skill_name2: locale!(
        zh_cn: "地心",
        en: "Dominus Lapidis",
    ),
    skill_name3: locale!(
        zh_cn: "天星",
        en: "Planet Befall",
    ),
    name_locale: locale!(
        zh_cn: "钟离",
        en: "Zhongli",
    )
};

pub struct ZhongliEffect {
    pub has_talent1: bool,
    pub has_talent2: bool,
    pub talent1_stack: f64,
}

impl ZhongliEffect {
    pub fn new(common_data: &CharacterCommonData, config: &CharacterConfig) -> ZhongliEffect {
        let talent1_stack = match *config {
            CharacterConfig::Zhongli { talent1_stack } => talent1_stack,
            _ => 0.0,
        };
        ZhongliEffect {
            has_talent1: common_data.has_talent1,
            has_talent2: common_data.has_talent2,
            talent1_stack,
        }
    }
}

impl<T: Attribute> ChangeAttribute<T> for ZhongliEffect {
    fn change_attribute(&self, attribute: &mut T) {
        if self.has_talent1 {
            attribute.set_value_by(AttributeName::ShieldStrength, "钟离天赋：悬岩宸断", self.talent1_stack * 0.05);
        }
        if self.has_talent2 {
            attribute.set_value_by(AttributeName::HPRatioNormalAttack, "钟离天赋：炊金馔玉", 0.0139);
            attribute.set_value_by(AttributeName::HPRatioChargedAttack, "钟离天赋：炊金馔玉", 0.0139);
            attribute.set_value_by(AttributeName::HPRatioPlungingAttack, "钟离天赋：炊金馔玉", 0.0139);
            attribute.set_value_by(AttributeName::HPRatioElementalSkill, "钟离天赋：炊金馔玉", 0.019);
            attribute.set_value_by(AttributeName::HPRatioElementalBurst, "钟离天赋：炊金馔玉", 0.33);
        }
    }
}

pub struct Zhongli;

damage_enum!(
    ZhongliDamageEnum
    Normal1
    Normal2
    Normal3
    Normal4
    Normal5
    Normal6
    Charged
    Plunging1
    Plunging2
    Plunging3
    E1
    E2
    E3
    EShield
    Q1
);

impl ZhongliDamageEnum {
    pub fn get_element(&self) -> Element {
        use ZhongliDamageEnum::*;
        match *self {
            E1 | E2 | E3 | EShield | Q1 => Element::Geo,
            _ => Element::Physical
        }
    }

    pub fn get_skill_type(&self) -> SkillType {
        use ZhongliDamageEnum::*;
        match *self {
            Normal1 | Normal2 | Normal3 | Normal4 | Normal5 | Normal6 => SkillType::NormalAttack,
            Charged => SkillType::ChargedAttack,
            Plunging1 => SkillType::PlungingAttackInAction,
            Plunging2 | Plunging3 => SkillType::PlungingAttackOnGround,
            E1 | E2 | E3 | EShield => SkillType::ElementalSkill,
            Q1 => SkillType::ElementalBurst
        }
    }
}

#[derive(Copy, Clone, FromPrimitive)]
pub enum ZhongliRoleEnum {
    QTE
}

impl CharacterTrait for Zhongli {
    const STATIC_DATA: CharacterStaticData = ZHONGLI_STATIC_DATA;
    type SkillType = ZhongliSkillType;
    const SKILL: Self::SkillType = ZHONGLI_SKILL;
    type DamageEnumType = ZhongliDamageEnum;
    type RoleEnum = ZhongliRoleEnum;

    #[cfg(not(target_family = "wasm"))]
    const SKILL_MAP: CharacterSkillMap = CharacterSkillMap {
        skill1: Some(&[
            CharacterSkillMapItem { index: ZhongliDamageEnum::Normal1 as usize, text: hit_n_dmg!(1) },
            CharacterSkillMapItem { index: ZhongliDamageEnum::Normal2 as usize, text: hit_n_dmg!(2) },
            CharacterSkillMapItem { index: ZhongliDamageEnum::Normal3 as usize, text: hit_n_dmg!(3) },
            CharacterSkillMapItem { index: ZhongliDamageEnum::Normal4 as usize, text: hit_n_dmg!(4) },
            CharacterSkillMapItem { index: ZhongliDamageEnum::Normal5 as usize, text: locale!(zh_cn: "五段伤害/4", en: "5-Hit DMG/4") },
            CharacterSkillMapItem { index: ZhongliDamageEnum::Normal6 as usize, text: hit_n_dmg!(6) },
            CharacterSkillMapItem { index: ZhongliDamageEnum::Charged as usize, text: charged_dmg!() },
            CharacterSkillMapItem { index: ZhongliDamageEnum::Plunging1 as usize, text: plunging_dmg!(1) },
            CharacterSkillMapItem { index: ZhongliDamageEnum::Plunging2 as usize, text: plunging_dmg!(2) },
            CharacterSkillMapItem { index: ZhongliDamageEnum::Plunging3 as usize, text: plunging_dmg!(3) },
        ]),
        skill2: Some(&[
            CharacterSkillMapItem { index: ZhongliDamageEnum::E1 as usize, text: locale!(zh_cn: "岩脊伤害", en: "Stone Stele DMG") },
            CharacterSkillMapItem { index: ZhongliDamageEnum::E2 as usize, text: locale!(zh_cn: "共鸣伤害", en: "Resonance DMG") },
            CharacterSkillMapItem { index: ZhongliDamageEnum::E3 as usize, text: locale!(zh_cn: "长按伤害", en: "Hold DMG") },
            CharacterSkillMapItem { index: ZhongliDamageEnum::EShield as usize, text: locale!(zh_cn: "护盾吸收量", en: "Shield DMG Absorption") },
        ]),
        skill3: Some(&[
            CharacterSkillMapItem { index: ZhongliDamageEnum::Q1 as usize, text: locale!(zh_cn: "技能伤害", en: "Skill DMG") },
        ])
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG_DATA: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "talent1_stack",
            title: locale!(zh_cn: "「悬岩宸断」叠层", en: "Resonant Waves Stacks"),
            config: ItemConfigType::Float { default: 0.0, min: 0.0, max: 5.0 }
        }
    ]);

    fn damage_internal<D: DamageBuilder>(context: &DamageContext<'_, D::AttributeType>, s: usize, config: &CharacterSkillConfig, fumo: Option<Element>) -> D::Result {
        let s: ZhongliDamageEnum = num::FromPrimitive::from_usize(s).unwrap();
        let (s1, s2, s3) = context.character_common_data.get_3_skill();

        use ZhongliDamageEnum::*;

        let mut builder = D::new();

        if let EShield = s {
            let base = ZHONGLI_SKILL.elemental_skill_shield_base[s2];
            let additional = ZHONGLI_SKILL.elemental_skill_shield_additional[s2];

            builder.add_hp_ratio("技能倍率", additional);
            builder.add_extra_damage("技能倍率", base);

            builder.shield(&context.attribute, Element::Geo)
        } else {
            let ratio = match s {
                Normal1 => ZHONGLI_SKILL.normal_dmg1[s1],
                Normal2 => ZHONGLI_SKILL.normal_dmg2[s1],
                Normal3 => ZHONGLI_SKILL.normal_dmg3[s1],
                Normal4 => ZHONGLI_SKILL.normal_dmg4[s1],
                Normal5 => ZHONGLI_SKILL.normal_dmg5[s1],
                Normal6 => ZHONGLI_SKILL.normal_dmg6[s1],
                Charged => ZHONGLI_SKILL.charged_dmg1[s1],
                Plunging1 => ZHONGLI_SKILL.plunging_dmg1[s1],
                Plunging2 => ZHONGLI_SKILL.plunging_dmg2[s1],
                Plunging3 => ZHONGLI_SKILL.plunging_dmg3[s1],
                E1 => ZHONGLI_SKILL.elemental_skill_dmg1[s2],
                E2 => ZHONGLI_SKILL.elemental_skill_dmg2[s2],
                E3 => ZHONGLI_SKILL.elemental_skill_dmg3[s2],
                Q1 => ZHONGLI_SKILL.elemental_burst_dmg1[s3],
                _ => 0.0
            };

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
    }

    fn new_effect<A: Attribute>(common_data: &CharacterCommonData, config: &CharacterConfig) -> Option<Box<dyn ChangeAttribute<A>>> {
        Some(Box::new(ZhongliEffect::new(common_data, config)))
    }

    fn get_target_function_by_role(role_index: usize, _team: &TeamQuantization, _c: &CharacterCommonData, _w: &WeaponCommonData) -> Box<dyn TargetFunction> {
        let role: ZhongliRoleEnum = num::FromPrimitive::from_usize(role_index).unwrap();
        match role {
            ZhongliRoleEnum::QTE => Box::new(ZhongliDefaultTargetFunction {
                recharge_demand: 1.4
            })
        }
    }
}
