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
use crate::target_functions::target_functions::electro::DanicaDefaultTargetFunction;
use crate::target_functions::TargetFunction;
use crate::team::TeamQuantization;
use crate::weapon::weapon_common_data::WeaponCommonData;

pub struct DanicaSkillType {
    pub normal_dmg1: [f64; 15],
    pub normal_dmg2: [f64; 15],
    pub normal_dmg3: [f64; 15],
    pub normal_dmg4: [f64; 15],
    pub charged_loop: [f64; 15],
    pub charged_final: [f64; 15],
    pub plunging_dmg: [f64; 15],
    pub plunging_low: [f64; 15],
    pub plunging_high: [f64; 15],
    pub skill_dmg: [f64; 15],
    pub e_guard_stellar: [f64; 15],
    pub e_sweep_stellar: [f64; 15],
    pub e_coord_dmg: [f64; 15],
    pub shield_ratio: [f64; 15],
    pub shield_fixed: [f64; 15],
    pub anchor_normal1: [f64; 15],
    pub anchor_normal2: [f64; 15],
    pub anchor_normal3: [f64; 15],
    pub anchor_normal4: [f64; 15],
    pub burst1: [f64; 15],
    pub burst1_stellar: [f64; 15],
    pub burst234: [f64; 15],
    pub burst5: [f64; 15],
    pub burst5_stellar: [f64; 15],
    pub burst_atk_ratio: [f64; 15],
    pub burst_atk_cap: [f64; 15],
    pub burst_sweep_bonus: [f64; 15],
}

pub const DANICA_SKILL: DanicaSkillType = DanicaSkillType {
    normal_dmg1: [0.635007, 0.686693, 0.73838, 0.812218, 0.863905, 0.922975, 1.004197, 1.085419, 1.16664, 1.255246, 1.343852, 1.432457, 1.521063, 1.609668, 1.698274],
    normal_dmg2: [0.580896, 0.628178, 0.67546, 0.743006, 0.790288, 0.844325, 0.918626, 0.992926, 1.067227, 1.148282, 1.229337, 1.310392, 1.391448, 1.472503, 1.553558],
    normal_dmg3: [0.378817, 0.409651, 0.440485, 0.484534, 0.515367, 0.550606, 0.59906, 0.647513, 0.695966, 0.748825, 0.801683, 0.854541, 0.907399, 0.960257, 1.013116],
    normal_dmg4: [0.928293, 1.003851, 1.07941, 1.187351, 1.26291, 1.349263, 1.467998, 1.586733, 1.705468, 1.834997, 1.964526, 2.094055, 2.223585, 2.353114, 2.482643],
    charged_loop: [0.62522, 0.67611, 0.727, 0.7997, 0.85059, 0.90875, 0.98872, 1.06869, 1.14866, 1.2359, 1.32314, 1.41038, 1.49762, 1.58486, 1.6721],
    charged_final: [1.1309, 1.22295, 1.315, 1.4465, 1.53855, 1.64375, 1.7884, 1.93305, 2.0777, 2.2355, 2.3933, 2.5511, 2.7089, 2.8667, 3.0245],
    plunging_dmg: [0.745878, 0.806589, 0.8673, 0.95403, 1.014741, 1.084125, 1.179528, 1.274931, 1.370334, 1.47441, 1.578486, 1.682562, 1.786638, 1.890714, 1.99479],
    plunging_low: [1.49144, 1.612836, 1.734233, 1.907656, 2.029052, 2.167791, 2.358556, 2.549322, 2.740087, 2.948195, 3.156303, 3.364411, 3.572519, 3.780627, 3.988735],
    plunging_high: [1.862889, 2.01452, 2.16615, 2.382765, 2.534396, 2.707688, 2.945964, 3.184241, 3.422517, 3.682455, 3.942393, 4.202331, 4.462269, 4.722207, 4.982145],
    skill_dmg: [0.42752, 0.459584, 0.491648, 0.5344, 0.566464, 0.598528, 0.64128, 0.684032, 0.726784, 0.769536, 0.812288, 0.85504, 0.90848, 0.96192, 1.01536],
    e_guard_stellar: [0.6784, 0.72928, 0.78016, 0.848, 0.89888, 0.94976, 1.0176, 1.08544, 1.15328, 1.22112, 1.28896, 1.3568, 1.4416, 1.5264, 1.6112],
    e_sweep_stellar: [0.79808, 0.857936, 0.917792, 0.9976, 1.057456, 1.117312, 1.19712, 1.276928, 1.356736, 1.436544, 1.516352, 1.59616, 1.69592, 1.79568, 1.89544],
    e_coord_dmg: [0.3808, 0.40936, 0.43792, 0.476, 0.50456, 0.53312, 0.5712, 0.60928, 0.64736, 0.68544, 0.72352, 0.7616, 0.8092, 0.8568, 0.9044],
    shield_ratio: [2.33472, 2.509824, 2.684928, 2.9184, 3.093504, 3.268608, 3.50208, 3.735552, 3.969024, 4.202496, 4.435968, 4.66944, 4.96128, 5.25312, 5.54496],
    shield_fixed: [1463.7135, 1610.1051, 1768.6962, 1939.4865, 2122.476, 2317.665, 2525.0532, 2744.6406, 2976.4275, 3220.4138, 3476.599, 3744.984, 4025.568, 4318.3516, 4623.334],
    anchor_normal1: [0.73672, 0.791974, 0.847228, 0.9209, 0.976154, 1.031408, 1.10508, 1.178752, 1.252424, 1.326096, 1.399768, 1.47344, 1.56553, 1.65762, 1.74971],
    anchor_normal2: [0.673944, 0.72449, 0.775036, 0.84243, 0.892976, 0.943522, 1.010916, 1.07831, 1.145705, 1.213099, 1.280494, 1.347888, 1.432131, 1.516374, 1.600617],
    anchor_normal3: [0.439492, 0.472454, 0.505416, 0.549365, 0.582327, 0.615289, 0.659238, 0.703187, 0.747136, 0.791086, 0.835035, 0.878984, 0.93392, 0.988857, 1.043794],
    anchor_normal4: [1.076984, 1.157758, 1.238532, 1.34623, 1.427004, 1.507778, 1.615476, 1.723174, 1.830873, 1.938571, 2.04627, 2.153968, 2.288591, 2.423214, 2.557837],
    burst1: [0.74784, 0.803928, 0.860016, 0.9348, 0.990888, 1.046976, 1.12176, 1.196544, 1.271328, 1.346112, 1.420896, 1.49568, 1.58916, 1.68264, 1.77612],
    burst1_stellar: [0.44216, 0.475322, 0.508484, 0.5527, 0.585862, 0.619024, 0.66324, 0.707456, 0.751672, 0.795888, 0.840104, 0.88432, 0.93959, 0.99486, 1.05013],
    burst234: [0.11808, 0.126936, 0.135792, 0.1476, 0.156456, 0.165312, 0.17712, 0.188928, 0.200736, 0.212544, 0.224352, 0.23616, 0.25092, 0.26568, 0.28044],
    burst5: [0.86592, 0.930864, 0.995808, 1.0824, 1.147344, 1.212288, 1.29888, 1.385472, 1.472064, 1.558656, 1.645248, 1.73184, 1.84008, 1.94832, 2.05656],
    burst5_stellar: [0.66296, 0.712682, 0.762404, 0.8287, 0.878422, 0.928144, 0.99444, 1.060736, 1.127032, 1.193328, 1.259624, 1.32592, 1.40879, 1.49166, 1.57453],
    burst_atk_ratio: [0.055, 0.06, 0.065, 0.07, 0.075, 0.08, 0.085, 0.09, 0.095, 0.1, 0.106, 0.112, 0.118, 0.124, 0.13],
    burst_atk_cap: [220.0, 240.0, 260.0, 280.0, 300.0, 320.0, 340.0, 360.0, 380.0, 400.0, 424.0, 448.0, 472.0, 496.0, 520.0],
    burst_sweep_bonus: [0.3904, 0.41968, 0.44896, 0.488, 0.51728, 0.54656, 0.5856, 0.62464, 0.66368, 0.70272, 0.74176, 0.7808, 0.8296, 0.8784, 0.9272],
};

damage_enum!(
    DanicaDamageEnum
    Normal1
    Normal2
    Normal3
    Normal4
    ChargedLoop
    ChargedFinal
    Plunging
    PlungingLow
    PlungingHigh
    Skill
    EGuardStellar
    ESweepStellar
    ECoord
    AnchorNormal1
    AnchorNormal2
    AnchorNormal3
    AnchorNormal4
    Burst1
    Burst1Stellar
    Burst2
    Burst3
    Burst4
    Burst5
    Burst5Stellar
    EShield
    ESweepOrderStellar
);

impl DanicaDamageEnum {
    pub fn get_skill_type(&self) -> SkillType {
        use DanicaDamageEnum::*;
        match *self {
            Normal1 | Normal2 | Normal3 | Normal4 | AnchorNormal1 | AnchorNormal2 | AnchorNormal3 | AnchorNormal4 => SkillType::NormalAttack,
            ChargedLoop | ChargedFinal => SkillType::ChargedAttack,
            Plunging => SkillType::PlungingAttackInAction,
            PlungingLow | PlungingHigh => SkillType::PlungingAttackOnGround,
            Skill | EGuardStellar | ESweepStellar | ESweepOrderStellar | ECoord | EShield => SkillType::ElementalSkill,
            Burst1 | Burst1Stellar | Burst2 | Burst3 | Burst4 | Burst5 | Burst5Stellar => SkillType::ElementalBurst,
        }
    }

    pub fn get_element(&self) -> Element {
        use DanicaDamageEnum::*;
        match *self {
            Normal1 | Normal2 | Normal3 | Normal4 | ChargedLoop | ChargedFinal
            | Plunging | PlungingLow | PlungingHigh => Element::Physical,
            _ => Element::Electro,
        }
    }
}

pub struct DanicaEffect {
    pub stance: usize,
    pub radiance: bool,
    pub q_active: bool,
    pub c2_song_stacks: usize,
    pub constellation: usize,
    pub skill2: usize,
    pub skill3: usize,
    pub has_talent1: bool,
    pub has_talent2: bool,
}

impl<A: Attribute> ChangeAttribute<A> for DanicaEffect {
    fn change_attribute(&self, attribute: &mut A) {
        attribute.set_value_by(AttributeName::DanicaStance, "达妮卡侍者形态", self.stance as f64);
        attribute.set_value_by(AttributeName::DanicaQActive, "达妮卡净世卫仪强化", if self.q_active { 1.0 } else { 0.0 });

        // 星耀祝礼·纤毫不遗：基于达妮卡攻击力提升队伍星超导基础伤害，每 100 ATK +0.7%，上限 14%。
        // 该效果为星耀祝礼被动，不依赖突破天赋或辉映状态。
        attribute.add_edge1(
            AttributeName::ATK,
            AttributeName::EnhanceStellarConductBase,
            Box::new(|atk, _| (atk / 100.0 * 0.007).min(0.14)),
            Box::new(|grad, atk, _| {
                let g = if atk / 100.0 * 0.007 >= 0.14 { 0.0 } else { grad * 0.007 / 100.0 };
                (g, 0.0)
            }),
            "达妮卡天赋：星耀祝礼·纤毫不遗",
        );

        if self.has_talent1 {
            // 古海浪的咏歌（突破 1 解锁）：准雷定锚使附近敌人雷元素抗性降低 15%；
            // 辉映·星超导状态下雷元素抗性额外降低 15%，冰元素抗性降低 30%。
            attribute.set_value_by(AttributeName::ResMinusElectro, "达妮卡天赋：古海浪的咏歌", 0.15);
            if self.radiance {
                attribute.set_value_by(AttributeName::ResMinusElectro, "达妮卡天赋：古海浪的咏歌（辉映）", 0.15);
                attribute.set_value_by(AttributeName::ResMinusCryo, "达妮卡天赋：古海浪的咏歌（辉映）", 0.30);
            }
        }

        // 应是扫除之日（突破 4 解锁）：施放护持之志（御前护卫形态）后攻击力提升 20%。
        if self.has_talent2 && self.stance == 1 {
            attribute.add_atk_percentage("达妮卡天赋：应是扫除之日", 0.20);
        }

        if self.q_active {
            let q_idx = self.skill3.clamp(1, 15) - 1;
            let c1_mult = if self.constellation >= 1 { 2.0 } else { 1.0 };
            if self.stance == 1 {
                // 净世卫仪·御前护卫：基于达妮卡攻击力提升队伍攻击力（上限 220~520）。
                let ratio = DANICA_SKILL.burst_atk_ratio[q_idx] * c1_mult;
                let cap = DANICA_SKILL.burst_atk_cap[q_idx] * c1_mult;
                attribute.add_edge1(
                    AttributeName::ATKExcludingSecondaryConversion,
                    AttributeName::ATKFromSecondaryConversion,
                    Box::new(move |atk, _| (atk * ratio).min(cap)),
                    Box::new(move |grad, atk, _| {
                        let g = if atk * ratio >= cap { 0.0 } else { grad * ratio };
                        (g, 0.0)
                    }),
                    "达妮卡元素爆发：净世卫仪（御前护卫）",
                );
            }
        }

        if self.constellation >= 2 && self.c2_song_stacks > 0 {
            // 二命：持有祝歌时，每次造成星超导反应伤害消耗 1 层，提升值相当于达妮卡攻击力的 80%；
            // 女仆·清扫者形态下每次可消耗至多 2 层，每层提升值相当于达妮卡攻击力的 500%。
            let rate = if self.stance == 2 {
                5.0 * self.c2_song_stacks.min(2) as f64
            } else {
                0.80
            };
            attribute.add_edge1(
                AttributeName::ATK,
                AttributeName::StellarConductExtraFixedDmg,
                Box::new(move |atk, _| atk * rate),
                Box::new(move |grad, _, _| (grad * rate, 0.0)),
                "达妮卡二命：炽流砂的静心（祝歌）",
            );
        }

        if self.constellation >= 6 {
            attribute.set_value_by(AttributeName::ElevateStellarConduct, "达妮卡六命：醒于晨前之星", 0.15);
            if self.stance == 1 {
                // 六命·御前护卫：基于达妮卡攻击力，每 1000 ATK 使当前场上角色星超导反应伤害提升 10%，上限 40%。
                attribute.add_edge1(
                    AttributeName::ATKExcludingSecondaryConversion,
                    AttributeName::EnhanceStellarConduct,
                    Box::new(|atk, _| (atk / 1000.0 * 0.10).min(0.40)),
                    Box::new(|grad, atk, _| {
                        let g = if atk / 1000.0 * 0.10 >= 0.40 { 0.0 } else { grad * 0.10 / 1000.0 };
                        (g, 0.0)
                    }),
                    "达妮卡六命：醒于晨前之星（御前护卫）",
                );
            }
        }
    }
}

pub struct Danica;

impl CharacterTrait for Danica {
    const STATIC_DATA: CharacterStaticData = CharacterStaticData {
        name: CharacterName::Danica,
        internal_name: "Danica",
        name_locale: locale!(zh_cn: "达妮卡", en: "Danica"),
        element: Element::Electro,
        hp: [1015.0, 2633.0, 3504.0, 5243.0, 5862.0, 6744.0, 7569.0, 8460.0, 9079.0, 9978.0, 10597.0, 11507.0, 12125.0, 13042.0, 13969.0],
        atk: [26.25, 68.1, 90.61, 135.59, 151.58, 174.39, 195.72, 218.77, 234.76, 258.02, 274.02, 297.54, 313.53, 337.24, 413.12],
        def: [60.0, 157.0, 209.0, 312.0, 349.0, 401.0, 450.0, 504.0, 540.0, 594.0, 631.0, 685.0, 722.0, 776.0, 831.0],
        sub_stat: CharacterSubStatFamily::ATK288,
        weapon_type: WeaponType::Claymore,
        star: 5,
        skill_name1: locale!(zh_cn: "普通攻击·至洁典律", en: "Normal Attack: Canon of Cleanliness"),
        skill_name2: locale!(zh_cn: "涤尘准锚", en: "Scouring Anchor"),
        skill_name3: locale!(zh_cn: "净世卫仪", en: "Rite to Cleanse the World"),
    };
    type SkillType = DanicaSkillType;
    const SKILL: Self::SkillType = DANICA_SKILL;
    type DamageEnumType = DanicaDamageEnum;
    type RoleEnum = ();

    #[cfg(not(target_family = "wasm"))]
    const SKILL_MAP: CharacterSkillMap = CharacterSkillMap {
        skill1: skill_map!(
            DanicaDamageEnum
            Normal1 hit_n_dmg!(1)
            Normal2 hit_n_dmg!(2)
            Normal3 hit_n_dmg!(3)
            Normal4 hit_n_dmg!(4)
            ChargedLoop charged_dmg!("loop1")
            ChargedFinal charged_dmg!("loop2")
            Plunging plunging_dmg!(1)
            PlungingLow plunging_dmg!(2)
            PlungingHigh plunging_dmg!(3)
        ),
        skill2: skill_map!(
            DanicaDamageEnum
            Skill locale!(zh_cn: "技能伤害", en: "Skill DMG")
            EGuardStellar locale!(zh_cn: "护持之志·星超导伤害", en: "Guardian's Will: Stellar-Conduct DMG")
            ESweepStellar locale!(zh_cn: "荡除之志·星超导伤害", en: "Sweeping Will: Stellar-Conduct DMG")
            ESweepOrderStellar locale!(zh_cn: "荡除之志·清扫御令星超导伤害（150%）", en: "Sweeping Will (Sweeping Decree) Stellar-Conduct DMG (150%)")
            EShield locale!(zh_cn: "御卫护盾吸收量", en: "Guardian Shield Absorption")
            ECoord locale!(zh_cn: "准雷定锚协同攻击伤害", en: "Thunder Anchor Coordinated Attack DMG")
            AnchorNormal1 locale!(zh_cn: "准雷定锚普通攻击一段雷元素伤害", en: "Thunder Anchor NA 1-Hit Electro DMG")
            AnchorNormal2 locale!(zh_cn: "准雷定锚普通攻击二段雷元素伤害", en: "Thunder Anchor NA 2-Hit Electro DMG")
            AnchorNormal3 locale!(zh_cn: "准雷定锚普通攻击三段雷元素伤害 (2段)", en: "Thunder Anchor NA 3-Hit Electro DMG (2 hits)")
            AnchorNormal4 locale!(zh_cn: "准雷定锚普通攻击四段雷元素伤害", en: "Thunder Anchor NA 4-Hit Electro DMG")
        ),
        skill3: skill_map!(
            DanicaDamageEnum
            Burst1 locale!(zh_cn: "一段雷元素伤害", en: "1-Hit Electro DMG")
            Burst1Stellar locale!(zh_cn: "一段星超导伤害", en: "1-Hit Stellar-Conduct DMG")
            Burst2 locale!(zh_cn: "二段雷元素伤害", en: "2-Hit Electro DMG")
            Burst3 locale!(zh_cn: "三段雷元素伤害", en: "3-Hit Electro DMG")
            Burst4 locale!(zh_cn: "四段雷元素伤害", en: "4-Hit Electro DMG")
            Burst5 locale!(zh_cn: "五段雷元素伤害", en: "5-Hit Electro DMG")
            Burst5Stellar locale!(zh_cn: "五段星超导伤害", en: "5-Hit Stellar-Conduct DMG")
        ),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG_DATA: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "stance",
            title: locale!(zh_cn: "侍者形态", en: "Attendant Stance"),
            config: ItemConfigType::Option { options: "无,御前护卫,清扫者", default: 1 },
        },
        ItemConfig {
            name: "radiance",
            title: locale!(zh_cn: "辉映·星超导状态", en: "Radiance: Stellar-Conduct"),
            config: ItemConfigType::Bool { default: true },
        },
        ItemConfig {
            name: "q_active",
            title: locale!(zh_cn: "净世卫仪强化效果生效", en: "Rite to Cleanse the World Buff Active"),
            config: ItemConfigType::Bool { default: true },
        },
        ItemConfig {
            name: "c2_song_stacks",
            title: locale!(zh_cn: "二命：祝歌层数（0-10）", en: "C2 Hymn Stacks (0-10)"),
            config: ItemConfigType::Int { min: 0, max: 10, default: 0 },
        },
    ]);

    #[cfg(not(target_family = "wasm"))]
    const CONFIG_SKILL: Option<&'static [ItemConfig]> = None;

    fn damage_internal<D: DamageBuilder>(context: &DamageContext<'_, D::AttributeType>, s: usize, _config: &CharacterSkillConfig, fumo: Option<Element>) -> D::Result {
        let s: DanicaDamageEnum = num::FromPrimitive::from_usize(s).unwrap();
        let (s1, s2, s3) = context.character_common_data.get_3_skill();
        let constellation = context.character_common_data.constellation.max(0) as usize;
        let stance = context.attribute.get_value(AttributeName::DanicaStance).round() as usize;
        let q_active = context.attribute.get_value(AttributeName::DanicaQActive) > 0.5;
        use DanicaDamageEnum::*;

        let mut builder = D::new();

        if s == EShield {
            let ratio = DANICA_SKILL.shield_ratio[s2];
            let fixed = DANICA_SKILL.shield_fixed[s2];

            builder.add_atk_ratio("技能倍率", ratio);
            builder.add_extra_damage("技能倍率", fixed);

            return builder.shield(&context.attribute, Element::Electro);
        }

        match s {
            Normal1 => builder.add_atk_ratio("一段伤害", DANICA_SKILL.normal_dmg1[s1]),
            Normal2 => builder.add_atk_ratio("二段伤害", DANICA_SKILL.normal_dmg2[s1]),
            Normal3 => builder.add_atk_ratio("三段伤害 (1/2)", DANICA_SKILL.normal_dmg3[s1]),
            Normal4 => builder.add_atk_ratio("四段伤害", DANICA_SKILL.normal_dmg4[s1]),
            ChargedLoop => builder.add_atk_ratio("重击循环伤害", DANICA_SKILL.charged_loop[s1]),
            ChargedFinal => builder.add_atk_ratio("重击终结伤害", DANICA_SKILL.charged_final[s1]),
            Plunging => builder.add_atk_ratio("下坠期间伤害", DANICA_SKILL.plunging_dmg[s1]),
            PlungingLow => builder.add_atk_ratio("低空坠地冲击伤害", DANICA_SKILL.plunging_low[s1]),
            PlungingHigh => builder.add_atk_ratio("高空坠地冲击伤害", DANICA_SKILL.plunging_high[s1]),
            Skill => builder.add_atk_ratio("技能伤害", DANICA_SKILL.skill_dmg[s2]),
            EGuardStellar => builder.add_direct_stellarconduct_ratio("护持之志·星超导", DANICA_SKILL.e_guard_stellar[s2]),
            ESweepStellar | ESweepOrderStellar => {
                let order_mult = if s == ESweepOrderStellar { 1.5 } else { 1.0 };
                builder.add_direct_stellarconduct_ratio("荡除之志·星超导", DANICA_SKILL.e_sweep_stellar[s2] * order_mult);
                if q_active && stance == 2 {
                    let c1_mult = if constellation >= 1 { 2.2 } else { 1.0 };
                    builder.add_extra_enhance_direct_stellarconduct("净世卫仪：清扫者强化", DANICA_SKILL.burst_sweep_bonus[s3] * c1_mult);
                }
                if constellation >= 6 && stance == 2 {
                    let atk = context.attribute.get_value(AttributeName::ATK);
                    let steps = atk / 500.0;
                    builder.add_extra_critical("达妮卡六命：清扫者暴击率", (steps * 0.025).min(0.10));
                    builder.add_extra_critical_damage("达妮卡六命：清扫者暴击伤害", (steps * 0.25).min(1.00));
                }
            }
            ECoord => builder.add_atk_ratio("准雷定锚协同攻击伤害", DANICA_SKILL.e_coord_dmg[s2]),
            AnchorNormal1 => builder.add_atk_ratio("准雷定锚普通攻击一段", DANICA_SKILL.anchor_normal1[s2]),
            AnchorNormal2 => builder.add_atk_ratio("准雷定锚普通攻击二段", DANICA_SKILL.anchor_normal2[s2]),
            AnchorNormal3 => builder.add_atk_ratio("准雷定锚普通攻击三段 (1/2)", DANICA_SKILL.anchor_normal3[s2]),
            AnchorNormal4 => builder.add_atk_ratio("准雷定锚普通攻击四段", DANICA_SKILL.anchor_normal4[s2]),
            Burst1 => builder.add_atk_ratio("一段雷元素伤害", DANICA_SKILL.burst1[s3]),
            Burst1Stellar => builder.add_direct_stellarconduct_ratio("一段星超导伤害", DANICA_SKILL.burst1_stellar[s3]),
            Burst2 => builder.add_atk_ratio("二段雷元素伤害", DANICA_SKILL.burst234[s3]),
            Burst3 => builder.add_atk_ratio("三段雷元素伤害", DANICA_SKILL.burst234[s3]),
            Burst4 => builder.add_atk_ratio("四段雷元素伤害", DANICA_SKILL.burst234[s3]),
            Burst5 => builder.add_atk_ratio("五段雷元素伤害", DANICA_SKILL.burst5[s3]),
            Burst5Stellar => builder.add_direct_stellarconduct_ratio("五段星超导伤害", DANICA_SKILL.burst5_stellar[s3]),
            EShield => {}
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
        let (stance, radiance, q_active, c2_song_stacks) = match config {
            CharacterConfig::Danica { stance, radiance, q_active, c2_song_stacks } => {
                ((*stance).min(2), *radiance, *q_active, (*c2_song_stacks).min(10))
            }
            _ => (1, true, true, 0),
        };
        Some(Box::new(DanicaEffect {
            stance,
            radiance,
            q_active,
            c2_song_stacks,
            constellation: common_data.constellation.max(0) as usize,
            skill2: common_data.skill2,
            skill3: common_data.skill3,
            has_talent1: common_data.has_talent1,
            has_talent2: common_data.has_talent2,
        }))
    }

    fn get_target_function_by_role(_role_index: usize, _team: &TeamQuantization, _c: &CharacterCommonData, _w: &WeaponCommonData) -> Box<dyn TargetFunction> {
        Box::new(DanicaDefaultTargetFunction::default())
    }
}
