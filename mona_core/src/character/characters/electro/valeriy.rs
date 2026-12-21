use crate::attribute::{Attribute, AttributeCommon, AttributeName};
use crate::character::character_common_data::CharacterCommonData;
use crate::character::character_sub_stat::CharacterSubStatFamily;
use crate::character::macros::{damage_enum, skill_map};
use crate::character::skill_config::CharacterSkillConfig;
use crate::character::traits::{CharacterSkillMap, CharacterSkillMapItem, CharacterTrait};
use crate::character::{CharacterConfig, CharacterName, CharacterStaticData};
use crate::common::i18n::{charged_dmg, hit_n_dmg, locale, plunging_dmg};
use crate::common::item_config_type::{ItemConfig, ItemConfigType};
use crate::common::{ChangeAttribute, Element, SkillType, WeaponType};
use crate::damage::damage_builder::DamageBuilder;
use crate::damage::DamageContext;
use crate::target_functions::target_functions::electro::ValeriyDefaultTargetFunction;
use crate::target_functions::TargetFunction;
use crate::team::TeamQuantization;
use crate::weapon::weapon_common_data::WeaponCommonData;

pub struct ValeriySkillType {
    pub normal_dmg1: [f64; 15],
    pub normal_dmg2: [f64; 15],
    pub normal_dmg3: [f64; 15],
    pub charged_dmg: [f64; 15],
    pub cannon_dmg: [f64; 15],
    // 攻斥指令：雷元素伤害增加 / 星超导反应伤害增加
    pub attack_command_electro_dmg: [f64; 15],
    pub attack_command_stellar_conduct_dmg: [f64; 15],
    pub plunging_dmg: [f64; 15],
    pub plunging_low: [f64; 15],
    pub plunging_high: [f64; 15],
    pub elemental_skill_dmg: [f64; 15],
    pub shield_ratio: [f64; 15],
    pub shield_fixed: [f64; 15],
    pub elemental_burst_dmg: [f64; 15],
    pub burst_bullet_dmg: [f64; 15],
}

pub const VALERIY_SKILL: ValeriySkillType = ValeriySkillType {
    normal_dmg1: [0.324839, 0.35128, 0.37772, 0.415492, 0.441932, 0.47215, 0.513699, 0.555248, 0.596798, 0.642124, 0.68745, 0.732777, 0.778103, 0.82343, 0.868756],
    normal_dmg2: [0.29326, 0.31713, 0.341, 0.3751, 0.39897, 0.42625, 0.46376, 0.50127, 0.53878, 0.5797, 0.62062, 0.66154, 0.70246, 0.74338, 0.7843],
    normal_dmg3: [0.454175, 0.491142, 0.52811, 0.580921, 0.617889, 0.660137, 0.71823, 0.776322, 0.834414, 0.897787, 0.96116, 1.024533, 1.087907, 1.15128, 1.214653],
    charged_dmg: [1.00276, 1.08438, 1.166, 1.2826, 1.36422, 1.4575, 1.58576, 1.71402, 1.84228, 1.9822, 2.12212, 2.26204, 2.40196, 2.54188, 2.6818],
    cannon_dmg: [2.292, 2.4639, 2.6358, 2.865, 3.0369, 3.2088, 3.438, 3.6672, 3.8964, 4.1256, 4.3548, 4.584, 4.8705, 5.157, 5.4435],
    attack_command_electro_dmg: [0.2432, 0.26144, 0.27968, 0.304, 0.32224, 0.34048, 0.3648, 0.38912, 0.41344, 0.43776, 0.46208, 0.4864, 0.5168, 0.5472, 0.5776],
    attack_command_stellar_conduct_dmg: [0.7296, 0.78432, 0.83904, 0.912, 0.96672, 1.02144, 1.0944, 1.16736, 1.24032, 1.31328, 1.38624, 1.4592, 1.5504, 1.6416, 1.7328],
    plunging_dmg: [0.639324, 0.691362, 0.7434, 0.81774, 0.869778, 0.92925, 1.011024, 1.092798, 1.174572, 1.26378, 1.352988, 1.442196, 1.531404, 1.620612, 1.70982],
    plunging_low: [1.278377, 1.382431, 1.486485, 1.635134, 1.739187, 1.858106, 2.02162, 2.185133, 2.348646, 2.527025, 2.705403, 2.883781, 3.062159, 3.240537, 3.418915],
    plunging_high: [1.596762, 1.726731, 1.8567, 2.04237, 2.172339, 2.320875, 2.525112, 2.729349, 2.933586, 3.15639, 3.379194, 3.601998, 3.824802, 4.047606, 4.27041],
    elemental_skill_dmg: [1.66, 1.7845, 1.909, 2.075, 2.1995, 2.324, 2.49, 2.656, 2.822, 2.988, 3.154, 3.32, 3.5275, 3.735, 3.9425],
    shield_ratio: [2.08896, 2.245632, 2.402304, 2.6112, 2.767872, 2.924544, 3.13344, 3.342336, 3.551232, 3.760128, 3.969024, 4.17792, 4.43904, 4.70016, 4.96128],
    shield_fixed: [1309.6384, 1440.6204, 1582.5176, 1735.33, 1899.0575, 2073.7002, 2259.258, 2455.7312, 2663.1194, 2881.4229, 3110.6414, 3350.7751, 3601.824, 3863.788, 4136.6675],
    elemental_burst_dmg: [1.3512, 1.45254, 1.55388, 1.689, 1.79034, 1.89168, 2.0268, 2.16192, 2.29704, 2.43216, 2.56728, 2.7024, 2.8713, 3.0402, 3.2091],
    burst_bullet_dmg: [0.3152, 0.33884, 0.36248, 0.394, 0.41764, 0.44128, 0.4728, 0.50432, 0.53584, 0.56736, 0.59888, 0.6304, 0.6698, 0.7092, 0.7486],
};

damage_enum!(
    ValeriyDamageEnum
    Normal1
    Normal2
    Normal3
    Charged
    SpecialCharged
    Plunging
    PlungingLow
    PlungingHigh
    Skill
    Burst
    BurstBullet
    EShield
);

impl ValeriyDamageEnum {
    pub fn get_skill_type(&self) -> SkillType {
        use ValeriyDamageEnum::*;
        match *self {
            Normal1 | Normal2 | Normal3 => SkillType::NormalAttack,
            Charged | SpecialCharged => SkillType::ChargedAttack,
            Plunging => SkillType::PlungingAttackInAction,
            PlungingLow | PlungingHigh => SkillType::PlungingAttackOnGround,
            Skill | EShield => SkillType::ElementalSkill,
            Burst | BurstBullet => SkillType::ElementalBurst,
        }
    }

    pub fn get_element(&self) -> Element {
        use ValeriyDamageEnum::*;
        match *self {
            SpecialCharged | Skill | Burst | BurstBullet => Element::Electro,
            _ => Element::Physical,
        }
    }
}

pub struct ValeriyEffect {
    pub attack_command: bool,
    pub impetus_consumed: usize,
    pub radiance_mode: bool,
    pub c2_active: bool,
    pub constellation: usize,
    pub na_level: usize,
}

impl<A: Attribute> ChangeAttribute<A> for ValeriyEffect {
    fn change_attribute(&self, attribute: &mut A) {
        if self.constellation >= 2 && self.c2_active {
            // 二命「伴随冲阵的队型」：施放元素战技后 18 秒内，队伍中附近所有角色元素精通提升 100 点。
            attribute.set_value_by(AttributeName::ElementalMastery, "瓦列里二命：伴随冲阵的队型", 100.0);
        }

        // 攻斥指令：依据瓦列里是否处于辉映·星超导状态，提升当前场上角色造成的雷元素 / 星超导伤害。
        // 每消耗一点冲击势能，还会使攻斥指令的伤害加成效果进一步提升（0.3% / 0.9% 攻击力）。
        if self.attack_command {
            let idx = self.na_level.clamp(1, 15) - 1;
            let per_point = if self.radiance_mode { 0.009 } else { 0.003 };
            let bonus = (VALERIY_SKILL.attack_command_electro_dmg[idx]
                + per_point * self.impetus_consumed as f64)
                .max(0.0);
            let stellar_bonus = bonus * 3.0;

            attribute.add_edge1(
                AttributeName::ATK,
                AttributeName::ExtraDmgElectro,
                Box::new(move |atk, _| atk * bonus),
                Box::new(move |grad, _, _| (grad * bonus, 0.0)),
                "瓦列里：攻斥指令（雷元素）",
            );
            attribute.add_edge1(
                AttributeName::ATK,
                AttributeName::StellarConductExtraFixedDmg,
                Box::new(move |atk, _| atk * stellar_bonus),
                Box::new(move |grad, _, _| (grad * stellar_bonus, 0.0)),
                "瓦列里：攻斥指令（星超导）",
            );
        }
    }
}

pub struct Valeriy;

impl CharacterTrait for Valeriy {
    const STATIC_DATA: CharacterStaticData = CharacterStaticData {
        name: CharacterName::Valeriy,
        internal_name: "Valeriy",
        name_locale: locale!(zh_cn: "瓦列里", en: "Valeriy"),
        element: Element::Electro,
        hp: [839.0, 2155.0, 2782.0, 4167.0, 4612.0, 5305.0, 5898.0, 6591.0, 7037.0, 7729.0, 8174.0, 8867.0, 9312.0, 10005.0, 10697.0],
        atk: [21.37, 54.9, 70.87, 106.14, 117.49, 135.14, 150.26, 167.92, 179.26, 196.89, 208.23, 225.88, 237.22, 254.88, 319.55],
        def: [59.0, 151.0, 195.0, 293.0, 324.0, 373.0, 414.0, 463.0, 494.0, 543.0, 574.0, 623.0, 654.0, 703.0, 752.0],
        sub_stat: CharacterSubStatFamily::ATK240,
        weapon_type: WeaponType::Sword,
        star: 4,
        skill_name1: locale!(zh_cn: "普通攻击·近卫战法·盾剑攻斥", en: "Normal Attack: Guard Tactics: Sword and Shield"),
        skill_name2: locale!(zh_cn: "攻势防御·堡垒骤进", en: "Active Defense: Bastion Charge"),
        skill_name3: locale!(zh_cn: "火力焦点·雷霰急袭", en: "Focused Fire: Lightning Salvo"),
    };
    type SkillType = ValeriySkillType;
    const SKILL: Self::SkillType = VALERIY_SKILL;
    type DamageEnumType = ValeriyDamageEnum;
    type RoleEnum = ();

    #[cfg(not(target_family = "wasm"))]
    const SKILL_MAP: CharacterSkillMap = CharacterSkillMap {
        skill1: skill_map!(
            ValeriyDamageEnum
            Normal1 hit_n_dmg!(1)
            Normal2 hit_n_dmg!(2)
            Normal3 hit_n_dmg!(3)
            Charged charged_dmg!()
            SpecialCharged locale!(zh_cn: "特殊重击：臼炮直射·抵近轰击伤害", en: "Special Charged Attack: Cannon Fire - Point-Blank Bombardment DMG")
            Plunging plunging_dmg!(1)
            PlungingLow plunging_dmg!(2)
            PlungingHigh plunging_dmg!(3)
        ),
        skill2: skill_map!(
            ValeriyDamageEnum
            Skill locale!(zh_cn: "技能伤害", en: "Skill DMG")
            EShield locale!(zh_cn: "蓄雷护盾吸收量", en: "Thunder Ward Shield Absorption")
        ),
        skill3: skill_map!(
            ValeriyDamageEnum
            Burst locale!(zh_cn: "技能伤害", en: "Skill DMG")
            BurstBullet locale!(zh_cn: "雷霰重弹伤害", en: "Lightning Salvo Bullet DMG")
        ),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG_DATA: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "attack_command",
            title: locale!(zh_cn: "攻斥指令（雷元素/星超导附加伤害）", en: "Attack Command (Electro / Stellar-Conduct Flat DMG)"),
            config: ItemConfigType::Bool { default: true },
        },
        ItemConfig {
            name: "impetus_consumed",
            title: locale!(zh_cn: "特殊重击消耗的冲击势能（0-130）", en: "Impetus Consumed by Special Charged Attack (0-130)"),
            config: ItemConfigType::Int { min: 0, max: 130, default: 40 },
        },
        ItemConfig {
            name: "radiance_mode",
            title: locale!(zh_cn: "辉映·星超导状态", en: "Radiance: Stellar-Conduct"),
            config: ItemConfigType::Bool { default: false },
        },
        ItemConfig {
            name: "c2_active",
            title: locale!(zh_cn: "二命「伴随冲阵的队型」：元素精通 +100", en: "C2 Ranks That Charge as One: EM +100"),
            config: ItemConfigType::Bool { default: true },
        },
    ]);

    #[cfg(not(target_family = "wasm"))]
    const CONFIG_SKILL: Option<&'static [ItemConfig]> = None;

    fn damage_internal<D: DamageBuilder>(context: &DamageContext<'_, D::AttributeType>, s: usize, _config: &CharacterSkillConfig, fumo: Option<Element>) -> D::Result {
        let s: ValeriyDamageEnum = num::FromPrimitive::from_usize(s).unwrap();
        let (s1, s2, s3) = context.character_common_data.get_3_skill();
        let constellation = context.character_common_data.constellation.max(0) as usize;
        use ValeriyDamageEnum::*;

        let ratio = match s {
            Normal1 => VALERIY_SKILL.normal_dmg1[s1],
            Normal2 => VALERIY_SKILL.normal_dmg2[s1],
            Normal3 => VALERIY_SKILL.normal_dmg3[s1],
            Charged => VALERIY_SKILL.charged_dmg[s1],
            SpecialCharged => VALERIY_SKILL.cannon_dmg[s1],
            Plunging => VALERIY_SKILL.plunging_dmg[s1],
            PlungingLow => VALERIY_SKILL.plunging_low[s1],
            PlungingHigh => VALERIY_SKILL.plunging_high[s1],
            Skill => VALERIY_SKILL.elemental_skill_dmg[s2],
            Burst => VALERIY_SKILL.elemental_burst_dmg[s3],
            BurstBullet => VALERIY_SKILL.burst_bullet_dmg[s3],
            EShield => 0.0,
        };

        let mut builder = D::new();

        if s == EShield {
            let ratio = VALERIY_SKILL.shield_ratio[s2];
            let fixed = VALERIY_SKILL.shield_fixed[s2];

            builder.add_atk_ratio("技能倍率", ratio);
            builder.add_extra_damage("技能倍率", fixed);

            return builder.shield(&context.attribute, Element::Electro);
        }

        builder.add_atk_ratio("技能倍率", ratio);

        if constellation >= 6 {
            // 六命「穿透敌阵的威能」：特殊重击与雷霰重弹造成的伤害提升 100%。
            if matches!(s, SpecialCharged | BurstBullet) {
                builder.add_extra_bonus("瓦列里六命：穿透敌阵的威能", 1.0);
            }
            // 命中敌人后 7 秒内，使其受到的雷元素伤害暴击率提升 10%。
            // （星超导反应伤害暴击伤害额外提升 40% 由队伍 Buff「瓦列里-六命」提供）
            if s.get_element() == Element::Electro {
                builder.add_extra_critical("瓦列里六命：雷元素暴击率", 0.10);
            }
        }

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
        let (attack_command, impetus_consumed, radiance_mode, c2_active) = match config {
            CharacterConfig::Valeriy { attack_command, impetus_consumed, radiance_mode, c2_active } => {
                (*attack_command, *impetus_consumed, *radiance_mode, *c2_active)
            }
            _ => (true, 40, false, true),
        };
        Some(Box::new(ValeriyEffect {
            attack_command,
            impetus_consumed: impetus_consumed.min(130),
            radiance_mode,
            c2_active,
            constellation: common_data.constellation.max(0) as usize,
            na_level: common_data.skill1,
        }))
    }

    fn get_target_function_by_role(_role_index: usize, _team: &TeamQuantization, _c: &CharacterCommonData, _w: &WeaponCommonData) -> Box<dyn TargetFunction> {
        Box::new(ValeriyDefaultTargetFunction)
    }
}
