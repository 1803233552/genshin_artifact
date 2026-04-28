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
use crate::target_functions::target_functions::common::pyro_damage::PyroDamageTargetFunction;

use crate::target_functions::target_functions::pyro::durin_default::DurinDefaultTargetFunction;

pub struct DurinSkill {
    pub normal_dmg1: [f64; 15],
    pub normal_dmg2: [f64; 15],
    pub normal_dmg31: [f64; 15],
    pub normal_dmg32: [f64; 15],
    pub normal_dmg4: [f64; 15],
    pub charged_dmg1: [f64; 15],
    pub plunging_dmg1: [f64; 15],
    pub plunging_dmg2: [f64; 15],
    pub plunging_dmg3: [f64; 15],

    pub e_white_dmg: [f64; 15],
    pub e_black_dmg1: [f64; 15],
    pub e_black_dmg2: [f64; 15],
    pub e_black_dmg3: [f64; 15],

    pub q_white_dmg1: [f64; 15],
    pub q_white_dmg2: [f64; 15],
    pub q_white_dmg3: [f64; 15],
    pub q_black_dmg1: [f64; 15],
    pub q_black_dmg2: [f64; 15],
    pub q_black_dmg3: [f64; 15],
    pub q_white_dragon_dmg: [f64; 15],
    pub q_black_dragon_dmg: [f64; 15],
}

pub const DURIN_SKILL: DurinSkill = DurinSkill {
    normal_dmg1: [0.4565, 0.4937, 0.5308, 0.5839, 0.6211, 0.6635, 0.7219, 0.7803, 0.8387, 0.9024, 0.9661, 1.0298, 1.0935, 1.1572, 1.2209],
    normal_dmg2: [0.41, 0.4434, 0.4768, 0.5245, 0.5579, 0.596, 0.6484, 0.7009, 0.7533, 0.8106, 0.8678, 0.925, 0.9822, 1.0394, 1.0966],
    normal_dmg31: [0.2916, 0.3154, 0.3391, 0.373, 0.3967, 0.4239, 0.4612, 0.4985, 0.5358, 0.5765, 0.6171, 0.6578, 0.6985, 0.7392, 0.7799],
    normal_dmg32: [0.2916, 0.3154, 0.3391, 0.373, 0.3967, 0.4239, 0.4612, 0.4985, 0.5358, 0.5765, 0.6171, 0.6578, 0.6985, 0.7392, 0.7799],
    normal_dmg4: [0.7115, 0.7694, 0.8274, 0.9101, 0.968, 1.0342, 1.1252, 1.2162, 1.3072, 1.4065, 1.5058, 1.6051, 1.7043, 1.8036, 1.9029],
    charged_dmg1: [1.1343, 1.2267, 1.319, 1.4509, 1.5432, 1.6488, 1.7938, 1.9389, 2.084, 2.2423, 2.4006, 2.5589, 2.7171, 2.8754, 3.0337],
    plunging_dmg1: [0.6393, 0.6914, 0.7434, 0.8177, 0.8698, 0.9293, 1.011, 1.0928, 1.1746, 1.2638, 1.353, 1.4422, 1.5314, 1.6206, 1.7098],
    plunging_dmg2: [1.2784, 1.3824, 1.4865, 1.6351, 1.7392, 1.8581, 2.0216, 2.1851, 2.3486, 2.527, 2.7054, 2.8838, 3.0622, 3.2405, 3.4189],
    plunging_dmg3: [1.5968, 1.7267, 1.8567, 2.0424, 2.1723, 2.3209, 2.5251, 2.7293, 2.9336, 3.1564, 3.3792, 3.602, 3.8248, 4.0476, 4.2704],
    e_white_dmg: [1.056, 1.1352, 1.2144, 1.32, 1.3992, 1.4784, 1.584, 1.6896, 1.7952, 1.9008, 2.0064, 2.112, 2.244, 2.376, 2.508],
    e_black_dmg1: [0.7224, 0.7766, 0.8308, 0.903, 0.9572, 1.0114, 1.0836, 1.1558, 1.2281, 1.3003, 1.3726, 1.4448, 1.5351, 1.6254, 1.7157],
    e_black_dmg2: [0.532, 0.5719, 0.6118, 0.665, 0.7049, 0.7448, 0.798, 0.8512, 0.9044, 0.9576, 1.0108, 1.064, 1.1305, 1.197, 1.2635],
    e_black_dmg3: [0.6464, 0.6949, 0.7434, 0.808, 0.8565, 0.905, 0.9696, 1.0342, 1.0989, 1.1635, 1.2282, 1.2928, 1.3736, 1.4544, 1.5352],
    q_white_dmg1: [1.1896, 1.2788, 1.368, 1.487, 1.5762, 1.6654, 1.7844, 1.9034, 2.0223, 2.1413, 2.2602, 2.3792, 2.5279, 2.6766, 2.8253],
    q_white_dmg2: [0.964, 1.0363, 1.1086, 1.205, 1.2773, 1.3496, 1.446, 1.5424, 1.6388, 1.7352, 1.8316, 1.928, 2.0485, 2.169, 2.2895],
    q_white_dmg3: [1.1184, 1.2023, 1.2862, 1.398, 1.4819, 1.5658, 1.6776, 1.7894, 1.9013, 2.0131, 2.125, 2.2368, 2.3766, 2.5164, 2.6562],
    q_black_dmg1: [1.2544, 1.3485, 1.4426, 1.568, 1.6621, 1.7562, 1.8816, 2.007, 2.1325, 2.2579, 2.3834, 2.5088, 2.6656, 2.8224, 2.9792],
    q_black_dmg2: [1.0176, 1.0939, 1.1702, 1.272, 1.3483, 1.4246, 1.5264, 1.6282, 1.7299, 1.8317, 1.9334, 2.0352, 2.1624, 2.2896, 2.4168],
    q_black_dmg3: [1.1184, 1.2023, 1.2862, 1.398, 1.4819, 1.5658, 1.6776, 1.7894, 1.9013, 2.0131, 2.125, 2.2368, 2.3766, 2.5164, 2.6562],
    q_white_dragon_dmg: [0.9464, 1.0174, 1.0884, 1.183, 1.254, 1.325, 1.4196, 1.5142, 1.6089, 1.7035, 1.7982, 1.8928, 2.0111, 2.1294, 2.2477],
    q_black_dragon_dmg: [1.2984, 1.3958, 1.4932, 1.623, 1.7204, 1.8178, 1.9476, 2.0774, 2.2073, 2.3371, 2.467, 2.5968, 2.7591, 2.9214, 3.0837],
};

damage_enum!(
    DurinDamageEnum
    Normal1
    Normal2
    Normal31
    Normal32
    Normal4
    Charged1
    Plunging1
    Plunging2
    Plunging3
    EWhite
    EBlack1
    EBlack2
    EBlack3
    QWhite1
    QWhite2
    QWhite3
    QBlack1
    QBlack2
    QBlack3
    QWhiteDragon
    QBlackDragon
);

impl DurinDamageEnum {
    pub fn get_element(&self, transmutation: usize) -> Element {
        use DurinDamageEnum::*;
        match *self {
            EWhite | EBlack1 | EBlack2 | EBlack3 | QWhite1 | QWhite2 | QWhite3 | QBlack1 | QBlack2 | QBlack3 | QWhiteDragon | QBlackDragon => Element::Pyro,
            _ => Element::Physical
        }
    }

    pub fn get_skill_type(&self) -> SkillType {
        use DurinDamageEnum::*;
        match *self {
            Normal1 | Normal2 | Normal31 | Normal32 | Normal4 => SkillType::NormalAttack,
            Charged1 => SkillType::ChargedAttack,
            Plunging1 => SkillType::PlungingAttackInAction,
            Plunging2 | Plunging3 => SkillType::PlungingAttackOnGround,
            EWhite | EBlack1 | EBlack2 | EBlack3 => SkillType::ElementalSkill,
            QWhite1 | QWhite2 | QWhite3 | QBlack1 | QBlack2 | QBlack3 | QWhiteDragon | QBlackDragon => SkillType::ElementalBurst
        }
    }
}

pub struct DurinEffect {
    pub transmutation: usize,
    pub magical_mystery: bool,
    pub auspice_smelting: f64,
    pub c1_ratio: f64,
    pub c2_active: bool,
    pub c4_active: bool,
    pub c6_active: bool,
    pub constellation: i32,
}

impl<A: Attribute> ChangeAttribute<A> for DurinEffect {
    fn change_attribute(&self, attribute: &mut A) {
        let multiplier = if self.magical_mystery { 1.75 } else { 1.0 };

        // 天赋 1: 光灵遵神数显现
        if self.transmutation == 1 {
            // 白焰之龙：火元素抗性与参与反应的对应元素抗性降低20%
            let shred = 0.20 * multiplier;
            attribute.set_value_by(AttributeName::ResMinusPyro, "杜林-光灵遵神数显现(白)", shred);
            attribute.set_value_by(AttributeName::ResMinusDendro, "杜林-光灵遵神数显现(白)", shred);
            attribute.set_value_by(AttributeName::ResMinusElectro, "杜林-光灵遵神数显现(白)", shred);
            attribute.set_value_by(AttributeName::ResMinusAnemo, "杜林-光灵遵神数显现(白)", shred);
            attribute.set_value_by(AttributeName::ResMinusGeo, "杜林-光灵遵神数显现(白)", shred);
        } else if self.transmutation == 2 {
            // 黑蚀之龙：蒸发、融化伤害提升40%
            attribute.set_value_by(AttributeName::EnhanceVaporize, "杜林-光灵遵神数显现(黑)", 0.40 * multiplier);
            attribute.set_value_by(AttributeName::EnhanceMelt, "杜林-光灵遵神数显现(黑)", 0.40 * multiplier);
        }


        // 命座 2: 无底之想
        if self.c2_active && self.constellation >= 2 {
            attribute.set_value_by(AttributeName::BonusPyro, "杜林-无底之想", 0.50);
        }

        // 命座 4: 流溢之原
        if self.c4_active && self.constellation >= 4 {
            attribute.set_value_by(AttributeName::BonusElementalBurst, "杜林-流溢之原", 0.40);
        }

        // 命座 6: 双重诞生
        if self.c6_active && self.constellation >= 6 {
            if self.transmutation == 1 {
                attribute.set_value_by(AttributeName::DefMinus, "杜林-双重诞生(减防)", 0.30);
            }
        }

        attribute.set_value_by(AttributeName::DurinAuspiceSmeltingRatio, "杜林-肇象熔炼比例", self.auspice_smelting);
        attribute.set_value_by(AttributeName::DurinTransmutation, "杜林-精质转变状态", self.transmutation as f64);
        attribute.set_value_by(AttributeName::DurinC1Ratio, "杜林-一命比例", if self.constellation >= 1 { self.c1_ratio } else { 0.0 });
        attribute.set_value_by(AttributeName::DurinC6Active, "杜林-六命激活", if self.c6_active && self.constellation >= 6 { 1.0 } else { 0.0 });
    }
}

pub struct Durin;

impl CharacterTrait for Durin {
    const STATIC_DATA: CharacterStaticData = CharacterStaticData {
        name: CharacterName::Durin,
        internal_name: "Durin",
        name_locale: locale!(zh_cn: "杜林", en: "Durin"),
        star: 5,
        element: Element::Pyro,
        weapon_type: WeaponType::Sword,
        sub_stat: CharacterSubStatFamily::CriticalDamage384,
        hp: [968.0, 2510.0, 3340.0, 4997.0, 5587.0, 6428.0, 7214.0, 8063.0, 8653.0, 9510.0, 10099.0, 10966.0, 11556.0, 12430.0, 13313.0],
        atk: [27.0, 70.04, 93.18, 139.43, 155.88, 179.34, 201.27, 224.98, 241.42, 265.34, 281.79, 305.98, 322.43, 346.81, 424.84],
        def: [64.02, 166.06, 220.95, 330.62, 369.62, 425.25, 477.25, 533.46, 572.46, 629.18, 668.18, 725.54, 764.54, 822.35, 880.8],
        skill_name1: locale!(zh_cn: "普通攻击·弗朗茨的礼仪", en: "Normal Attack: Franz's Etiquette"),
        skill_name2: locale!(zh_cn: "双重诞生", en: "Dual Birth"),
        skill_name3: locale!(zh_cn: "原初融合", en: "Primordial Fusion"),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG_SKILL: Option<&'static [ItemConfig]> = None;

    #[cfg(not(target_family = "wasm"))]
    const CONFIG_DATA: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "transmutation",
            title: locale!(zh_cn: "精质转变状态", en: "Transmutation State"),
            config: ItemConfigType::Option {
                options: "无,白化之是,黑度之否",
                default: 0,
            },
        },
        ItemConfig {
            name: "magical_mystery",
            title: locale!(zh_cn: "魔导·秘仪", en: "Magical Mystery"),
            config: ItemConfigType::Bool { default: false },
        },
        ItemConfig {
            name: "auspice_smelting",
            title: locale!(zh_cn: "肇象熔炼覆盖率", en: "Auspice Smelting Ratio"),
            config: ItemConfigType::Float { min: 0.0, max: 1.0, default: 0.0 },
        },
        ItemConfig {
            name: "c1_ratio",
            title: locale!(zh_cn: "C1-轮变启迪覆盖率", en: "C1-Cycle of Enlightenment Ratio"),
            config: ItemConfigType::Float { min: 0.0, max: 1.0, default: 0.0 },
        },
        ItemConfig {
            name: "c2_active",
            title: locale!(zh_cn: "C2-无底之想", en: "C2-Bottomless Thought"),
            config: ItemConfigType::Bool { default: false },
        },
        ItemConfig {
            name: "c4_active",
            title: locale!(zh_cn: "C4-流溢之原", en: "C4-Overflowing Plain"),
            config: ItemConfigType::Bool { default: false },
        },
        ItemConfig {
            name: "c6_active",
            title: locale!(zh_cn: "C6-双重诞生", en: "C6-Dual Birth"),
            config: ItemConfigType::Bool { default: false },
        },
    ]);

    type SkillType = DurinSkill;
    const SKILL: Self::SkillType = DURIN_SKILL;

    type DamageEnumType = DurinDamageEnum;
    type RoleEnum = ();

    #[cfg(not(target_family = "wasm"))]
    const SKILL_MAP: CharacterSkillMap = CharacterSkillMap {
        skill1: Some(&[
            CharacterSkillMapItem { index: DurinDamageEnum::Normal1 as usize, text: locale!(zh_cn: "普通攻击 1段", en: "Normal Attack 1") },
            CharacterSkillMapItem { index: DurinDamageEnum::Normal2 as usize, text: locale!(zh_cn: "普通攻击 2段", en: "Normal Attack 2") },
            CharacterSkillMapItem { index: DurinDamageEnum::Normal31 as usize, text: locale!(zh_cn: "普通攻击 3段-1", en: "Normal Attack 3-1") },
            CharacterSkillMapItem { index: DurinDamageEnum::Normal32 as usize, text: locale!(zh_cn: "普通攻击 3段-2", en: "Normal Attack 3-2") },
            CharacterSkillMapItem { index: DurinDamageEnum::Normal4 as usize, text: locale!(zh_cn: "普通攻击 4段", en: "Normal Attack 4") },
            CharacterSkillMapItem { index: DurinDamageEnum::Charged1 as usize, text: locale!(zh_cn: "重击伤害", en: "Charged Attack") },
            CharacterSkillMapItem { index: DurinDamageEnum::Plunging1 as usize, text: locale!(zh_cn: "下落期间伤害", en: "Plunging DMG") },
            CharacterSkillMapItem { index: DurinDamageEnum::Plunging2 as usize, text: locale!(zh_cn: "低空下落攻击伤害", en: "Low Plunge DMG") },
            CharacterSkillMapItem { index: DurinDamageEnum::Plunging3 as usize, text: locale!(zh_cn: "高空下落攻击伤害", en: "High Plunge DMG") },
        ]),
        skill2: Some(&[
            CharacterSkillMapItem { index: DurinDamageEnum::EWhite as usize, text: locale!(zh_cn: "转变·白化之是", en: "Elemental Skill: White") },
            CharacterSkillMapItem { index: DurinDamageEnum::EBlack1 as usize, text: locale!(zh_cn: "转变·黑度之否-1", en: "Elemental Skill: Black 1") },
            CharacterSkillMapItem { index: DurinDamageEnum::EBlack2 as usize, text: locale!(zh_cn: "转变·黑度之否-2", en: "Elemental Skill: Black 2") },
            CharacterSkillMapItem { index: DurinDamageEnum::EBlack3 as usize, text: locale!(zh_cn: "转变·黑度之否-3", en: "Elemental Skill: Black 3") },
        ]),
        skill3: Some(&[
            CharacterSkillMapItem { index: DurinDamageEnum::QWhite1 as usize, text: locale!(zh_cn: "白化法·如光流变-1", en: "Elemental Burst: White 1") },
            CharacterSkillMapItem { index: DurinDamageEnum::QWhite2 as usize, text: locale!(zh_cn: "白化法·如光流变-2", en: "Elemental Burst: White 2") },
            CharacterSkillMapItem { index: DurinDamageEnum::QWhite3 as usize, text: locale!(zh_cn: "白化法·如光流变-3", en: "Elemental Burst: White 3") },
            CharacterSkillMapItem { index: DurinDamageEnum::QBlack1 as usize, text: locale!(zh_cn: "黑度法·如星阴燃-1", en: "Elemental Burst: Black 1") },
            CharacterSkillMapItem { index: DurinDamageEnum::QBlack2 as usize, text: locale!(zh_cn: "黑度法·如星阴燃-2", en: "Elemental Burst: Black 2") },
            CharacterSkillMapItem { index: DurinDamageEnum::QBlack3 as usize, text: locale!(zh_cn: "黑度法·如星阴燃-3", en: "Elemental Burst: Black 3") },
            CharacterSkillMapItem { index: DurinDamageEnum::QWhiteDragon as usize, text: locale!(zh_cn: "白焰之龙伤害", en: "White Dragon DMG") },
            CharacterSkillMapItem { index: DurinDamageEnum::QBlackDragon as usize, text: locale!(zh_cn: "黑蚀之龙伤害", en: "Black Dragon DMG") },
        ]),
    };

    fn damage_internal<D: DamageBuilder>(
        context: &DamageContext<'_, D::AttributeType>,
        s: usize,
        config: &CharacterSkillConfig,
        fumo: Option<Element>
    ) -> D::Result {
        let damage_enum: DurinDamageEnum = num::FromPrimitive::from_usize(s).unwrap();
        let (s1, s2, s3) = context.character_common_data.get_3_skill();
        
        let transmutation = context.attribute.get_value(AttributeName::DurinTransmutation) as usize;
        let auspice_smelting = context.attribute.get_value(AttributeName::DurinAuspiceSmeltingRatio);
        let c1_ratio = context.attribute.get_value(AttributeName::DurinC1Ratio);
        let c6_active = context.attribute.get_value(AttributeName::DurinC6Active) > 0.5;

        let ratio = match damage_enum {
            DurinDamageEnum::Normal1 => DURIN_SKILL.normal_dmg1[s1],
            DurinDamageEnum::Normal2 => DURIN_SKILL.normal_dmg2[s1],
            DurinDamageEnum::Normal31 => DURIN_SKILL.normal_dmg31[s1],
            DurinDamageEnum::Normal32 => DURIN_SKILL.normal_dmg32[s1],
            DurinDamageEnum::Normal4 => DURIN_SKILL.normal_dmg4[s1],
            DurinDamageEnum::Charged1 => DURIN_SKILL.charged_dmg1[s1],
            DurinDamageEnum::Plunging1 => DURIN_SKILL.plunging_dmg1[s1],
            DurinDamageEnum::Plunging2 => DURIN_SKILL.plunging_dmg2[s1],
            DurinDamageEnum::Plunging3 => DURIN_SKILL.plunging_dmg3[s1],
            DurinDamageEnum::EWhite => DURIN_SKILL.e_white_dmg[s2],
            DurinDamageEnum::EBlack1 => DURIN_SKILL.e_black_dmg1[s2],
            DurinDamageEnum::EBlack2 => DURIN_SKILL.e_black_dmg2[s2],
            DurinDamageEnum::EBlack3 => DURIN_SKILL.e_black_dmg3[s2],
            DurinDamageEnum::QWhite1 => DURIN_SKILL.q_white_dmg1[s3],
            DurinDamageEnum::QWhite2 => DURIN_SKILL.q_white_dmg2[s3],
            DurinDamageEnum::QWhite3 => DURIN_SKILL.q_white_dmg3[s3],
            DurinDamageEnum::QBlack1 => DURIN_SKILL.q_black_dmg1[s3],
            DurinDamageEnum::QBlack2 => DURIN_SKILL.q_black_dmg2[s3],
            DurinDamageEnum::QBlack3 => DURIN_SKILL.q_black_dmg3[s3],
            DurinDamageEnum::QWhiteDragon => DURIN_SKILL.q_white_dragon_dmg[s3],
            DurinDamageEnum::QBlackDragon => DURIN_SKILL.q_black_dragon_dmg[s3],
        };

        let mut builder = D::new();
        builder.add_atk_ratio("技能倍率", ratio);

        // 天赋 2: 混沌如黑夜构成 (肇象熔炼)
        let auspice_smelting = context.attribute.get_value(AttributeName::DurinAuspiceSmeltingRatio);
        if auspice_smelting > 0.0 && matches!(damage_enum, DurinDamageEnum::QWhiteDragon | DurinDamageEnum::QBlackDragon) {
            let atk = context.attribute.get_value(AttributeName::ATK);
            let bonus = (atk / 100.0 * 0.03).min(0.75) * auspice_smelting;
            builder.add_extra_independent_multiplier("肇象熔炼", bonus);
        }

        // C1 轮变启迪
        if c1_ratio > 0.0 && context.character_common_data.constellation >= 1 {
            if transmutation == 1 {
                builder.add_extra_damage("轮变启迪(白)", context.attribute.get_value(AttributeName::ATK) * 0.6 * c1_ratio);
            } else if transmutation == 2 {
                if matches!(damage_enum.get_skill_type(), SkillType::ElementalBurst) {
                    builder.add_extra_damage("轮变启迪(黑)", context.attribute.get_value(AttributeName::ATK) * 1.5 * c1_ratio);
                }
            }
        }

        // C6 双重诞生
        if c6_active && context.character_common_data.constellation >= 6 {
            if matches!(damage_enum.get_skill_type(), SkillType::ElementalBurst) {
                if transmutation == 2 {
                    builder.add_extra_def_penetration("双重诞生", 0.70);
                } else {
                    builder.add_extra_def_penetration("双重诞生", 0.30);
                }
            }
        }

        builder.damage(
            &context.attribute,
            &context.enemy,
            damage_enum.get_element(transmutation),
            damage_enum.get_skill_type(),
            context.character_common_data.level,
            fumo,
        )
    }

    fn new_effect<A: Attribute>(common_data: &CharacterCommonData, config: &CharacterConfig) -> Option<Box<dyn ChangeAttribute<A>>> {
        match *config {
            CharacterConfig::Durin { 
                transmutation, 
                magical_mystery,
                auspice_smelting,
                c1_ratio,
                c2_active,
                c4_active,
                c6_active,
            } => {
                Some(Box::new(DurinEffect {
                    transmutation,
                    magical_mystery,
                    auspice_smelting,
                    c1_ratio,
                    c2_active,
                    c4_active,
                    c6_active,
                    constellation: common_data.constellation,
                }))
            },
            _ => None
        }
    }

    fn get_target_function_by_role(
        _role_index: usize,
        _team: &TeamQuantization,
        _c: &CharacterCommonData,
        _w: &WeaponCommonData
    ) -> Box<dyn TargetFunction> {
        Box::new(DurinDefaultTargetFunction { vaporize_rate: 0.0, melt_rate: 0.0 })
    }
}
