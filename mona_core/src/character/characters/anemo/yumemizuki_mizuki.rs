use crate::attribute::{Attribute, AttributeCommon, AttributeName};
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

pub struct YumemizukiMizukiSkillType {
    pub normal_dmg1: [f64; 15],
    pub normal_dmg2: [f64; 15],
    pub normal_dmg3: [f64; 15],
    pub charged_dmg: [f64; 15],
    pub plunging_dmg1: [f64; 15],
    pub plunging_dmg2: [f64; 15],
    pub plunging_dmg3: [f64; 15],

    pub e_dmg1: [f64; 15],
    pub e_dmg2: [f64; 15],
    pub e_bonus: [f64; 15],

    pub q_dmg1: [f64; 15],
    pub q_dmg2: [f64; 15],
    pub q_heal: [f64; 15],
    pub q_heal_fixed: [f64; 15]
}

pub const YUMEMIZUKI_MIZUKI_SKILL: YumemizukiMizukiSkillType = YumemizukiMizukiSkillType {
    normal_dmg1: [0.5228, 0.562, 0.6012, 0.6535, 0.6927, 0.7319, 0.7842, 0.8364, 0.8887, 0.941, 0.9933, 1.0455, 1.1109, 1.1762, 1.2416],
    normal_dmg2: [0.4691, 0.5043, 0.5395, 0.5864, 0.6216, 0.6568, 0.7037, 0.7506, 0.7975, 0.8445, 0.8914, 0.9383, 0.9969, 1.0556, 1.1142],
    normal_dmg3: [0.7137, 0.7672, 0.8207, 0.8921, 0.9456, 0.9992, 1.0705, 1.1419, 1.2133, 1.2846, 1.356, 1.4274, 1.5166, 1.6058, 1.695],
    charged_dmg: [1.3, 1.3975, 1.495, 1.625, 1.7225, 1.82, 1.95, 2.08, 2.21, 2.34, 2.47, 2.6, 2.7625, 2.925, 3.0875],
    plunging_dmg1: [0.5683, 0.6145, 0.6608, 0.7269, 0.7731, 0.826, 0.8987, 0.9714, 1.0441, 1.1234, 1.2027, 1.282, 1.3612, 1.4405, 1.5198],
    plunging_dmg2: [1.1363, 1.2288, 1.3213, 1.4535, 1.5459, 1.6517, 1.797, 1.9423, 2.0877, 2.2462, 2.4048, 2.5634, 2.7219, 2.8805, 3.039],
    plunging_dmg3: [1.4193, 1.5349, 1.6504, 1.8154, 1.931, 2.063, 2.2445, 2.4261, 2.6076, 2.8057, 3.0037, 3.2018, 3.3998, 3.5979, 3.7959],
    e_dmg1: [0.5774, 0.6207, 0.6641, 0.7218, 0.7651, 0.8084, 0.8662, 0.9239, 0.9816, 1.0394, 1.0971, 1.1549, 1.2271, 1.2992, 1.3714],
    e_dmg2: [0.4491, 0.4828, 0.5165, 0.5614, 0.5951, 0.6288, 0.6737, 0.7186, 0.7635, 0.8084, 0.8533, 0.8982, 0.9544, 1.0105, 1.0667],
    e_bonus: [0.0018, 0.0021, 0.0024, 0.0027, 0.003, 0.0033, 0.0036, 0.0039, 0.0042, 0.0045, 0.0048, 0.0051, 0.0054, 0.0057, 0.006],
    q_dmg1: [0.9408, 1.0114, 1.0819, 1.176, 1.2466, 1.3171, 1.4112, 1.5053, 1.5994, 1.6934, 1.7875, 1.8816, 1.9992, 2.1168, 2.2344],
    q_dmg2: [0.7056, 0.7585, 0.8114, 0.882, 0.9349, 0.9878, 1.0584, 1.129, 1.1995, 1.2701, 1.3406, 1.4112, 1.4994, 1.5876, 1.6758],
    q_heal: [1.3056, 1.4035, 1.5014, 1.632, 1.7299, 1.8278, 1.9584, 2.089, 2.2195, 2.3501, 2.4806, 2.6112, 2.7744, 2.9376, 3.1008],
    q_heal_fixed: [314.57, 346.03, 380.11, 416.82, 456.15, 498.09, 542.66, 589.86, 639.67, 692.11, 747.16, 804.84, 865.14, 928.07, 993.61]
};

struct YumemizukiMizukiEffect {
    pub talent2_rate: f64,
    pub e_bonus: f64,
    pub enhanced_state: bool,
    pub c1_reaction_active: bool,
    pub constellation: i32,
}

impl<A: Attribute> ChangeAttribute<A> for YumemizukiMizukiEffect {
    fn change_attribute(&self, attribute: &mut A) {
        let em_bonus = self.talent2_rate * 100.0;
        attribute.set_value_by(AttributeName::ElementalMastery, "天赋「昼想夜梦」", em_bonus);

        let targets = [
            AttributeName::EnhanceSwirlPyro,
            AttributeName::EnhanceSwirlHydro,
            AttributeName::EnhanceSwirlCryo,
            AttributeName::EnhanceSwirlElectro
        ];

        for target in targets {
            let e_bonus = self.e_bonus;
            attribute.add_edge2(
                AttributeName::ElementalMastery,
                AttributeName::ElementalMasteryExtra,
                target,
                Box::new(move |em, em_extra| (em + em_extra) * e_bonus),
                Box::new(move |grad, _, _| {
                    let em_grad = grad * e_bonus;
                    (em_grad, em_grad)
                }),
                "梦见月瑞希E技能被动"
            );
        }

        let stellar_swirl_bonus = self.e_bonus * 0.1;
        attribute.add_edge2(
            AttributeName::ElementalMastery,
            AttributeName::ElementalMasteryExtra,
            AttributeName::EnhanceStellarSwirl,
            Box::new(move |em, em_extra| (em + em_extra) * stellar_swirl_bonus),
            Box::new(move |grad, _, _| {
                let em_grad = grad * stellar_swirl_bonus;
                (em_grad, em_grad)
            }),
            "梦见月瑞希E技能：星扩散增伤"
        );

        if self.enhanced_state {
            attribute.add_edge1(
                AttributeName::ElementalMastery,
                AttributeName::ElementalMasteryExtra,
                Box::new(|em, _| em * 0.1),
                Box::new(|grad, _, _| (grad * 0.1, 0.0)),
                "梦见月瑞希天赋「廓然梦生」"
            );

            if self.constellation >= 2 {
                for target in [
                    AttributeName::ResMinusPyro,
                    AttributeName::ResMinusHydro,
                    AttributeName::ResMinusCryo,
                    AttributeName::ResMinusElectro,
                    AttributeName::ResMinusAnemo,
                ] {
                    attribute.set_value_by(target, "梦见月瑞希二命：梦浮减抗", 0.20);
                }
            }
        }

        if self.constellation >= 1 && self.c1_reaction_active {
            attribute.add_edge1(
                AttributeName::ElementalMastery,
                AttributeName::SwirlExtraDmg,
                Box::new(|em, _| em * 11.0),
                Box::new(|grad, _, _| (grad * 11.0, 0.0)),
                "梦见月瑞希一命：二十三夜待·扩散"
            );
            attribute.add_edge1(
                AttributeName::ElementalMasteryExtra,
                AttributeName::SwirlExtraDmg,
                Box::new(|em, _| em * 11.0),
                Box::new(|grad, _, _| (grad * 11.0, 0.0)),
                "梦见月瑞希一命：二十三夜待·扩散（额外精通）"
            );
            attribute.add_edge1(
                AttributeName::ElementalMastery,
                AttributeName::StellarSwirlReactionExtraDmg,
                Box::new(|em, _| em * 5.5),
                Box::new(|grad, _, _| (grad * 5.5, 0.0)),
                "梦见月瑞希一命：二十三夜待·星扩散"
            );
            attribute.add_edge1(
                AttributeName::ElementalMasteryExtra,
                AttributeName::StellarSwirlReactionExtraDmg,
                Box::new(|em, _| em * 5.5),
                Box::new(|grad, _, _| (grad * 5.5, 0.0)),
                "梦见月瑞希一命：二十三夜待·星扩散（额外精通）"
            );
        }

        if self.constellation >= 6 {
            attribute.set_value_by(AttributeName::CriticalSwirl, "梦见月瑞希六命：扩散暴击率", 0.30);
            attribute.set_value_by(AttributeName::CriticalDamageSwirl, "梦见月瑞希六命：扩散暴击伤害", 1.00);
            attribute.set_value_by(AttributeName::CriticalStellarSwirl, "梦见月瑞希六命：星扩散暴击率", 0.10);
            attribute.set_value_by(AttributeName::CriticalDamageStellarSwirl, "梦见月瑞希六命：星扩散暴击伤害", 0.20);

            if self.enhanced_state {
                attribute.add_edge2(
                    AttributeName::ElementalMastery,
                    AttributeName::ElementalMasteryExtra,
                    AttributeName::CriticalBase,
                    Box::new(|em, em_extra| (((em + em_extra) - 500.0).max(0.0) * 0.0004).min(0.20)),
                    Box::new(|grad, em, em_extra| {
                        let value = (((em + em_extra) - 500.0).max(0.0) * 0.0004).min(0.20);
                        let em_grad = if value <= 0.0 || value >= 0.20 { 0.0 } else { grad * 0.0004 };
                        (em_grad, em_grad)
                    }),
                    "梦见月瑞希六命：精通转暴击率"
                );
                attribute.add_edge2(
                    AttributeName::ElementalMastery,
                    AttributeName::ElementalMasteryExtra,
                    AttributeName::CriticalDamageBase,
                    Box::new(|em, em_extra| (((em + em_extra) - 500.0).max(0.0) * 0.0016).min(0.80)),
                    Box::new(|grad, em, em_extra| {
                        let value = (((em + em_extra) - 500.0).max(0.0) * 0.0016).min(0.80);
                        let em_grad = if value <= 0.0 || value >= 0.80 { 0.0 } else { grad * 0.0016 };
                        (em_grad, em_grad)
                    }),
                    "梦见月瑞希六命：精通转暴击伤害"
                );
            }
        }
    }
}

damage_enum!(
    YumemizukiMizukiDamageEnum
    Normal1
    Normal2
    Normal3
    Charged
    Plunging1
    Plunging2
    Plunging3
    E1
    E2
    C1Extra
    Q1
    Q2
    QHeal
    C4ExtraHeal
    TalentStellarSwirl
    C1StellarSwirl
    TalentEnhancedAttack
);

impl YumemizukiMizukiDamageEnum {
    pub fn get_skill_type(&self) -> SkillType {
        use YumemizukiMizukiDamageEnum::*;
        match *self {
            Normal1 | Normal2 | Normal3 => SkillType::NormalAttack,
            Charged => SkillType::ChargedAttack,
            Plunging1 => SkillType::PlungingAttackInAction,
            Plunging2 | Plunging3 => SkillType::PlungingAttackOnGround,
            E1 | E2 | TalentEnhancedAttack => SkillType::ElementalSkill,
            C1Extra => SkillType::ElementalSkill,
            Q1 | Q2 | QHeal | C4ExtraHeal => SkillType::ElementalBurst,
            TalentStellarSwirl | C1StellarSwirl => SkillType::NoneType,
        }
    }
}

pub struct YumemizukiMizuki;

impl CharacterTrait for YumemizukiMizuki {
    const STATIC_DATA: CharacterStaticData = CharacterStaticData {
        name: CharacterName::YumemizukiMizuki,
        internal_name: "YumemizukiMizuki",
        name_locale: locale!(
            zh_cn: "梦见月瑞希",
            en: "Yumemizuki Mizuki"
        ),
        element: Element::Anemo,
        hp: [991.0, 2572.0, 3422.0, 5120.0, 5724.0, 6586.0, 7391.0, 8262.0, 8866.0, 9744.0, 10348.0, 11236.0, 11840.0, 12736.0, 13641.0],
        atk: [17.0, 43.0, 58.0, 87.0, 97.0, 111.0, 125.0, 140.0, 150.0, 165.0, 175.0, 190.0, 200.0, 215.0, 263.69],
        def: [59.0, 153.0, 203.0, 304.0, 340.0, 391.0, 439.0, 491.0, 527.0, 579.0, 615.0, 668.0, 704.0, 757.0, 810.83],
        sub_stat: CharacterSubStatFamily::ElementalMastery115,
        weapon_type: WeaponType::Catalyst,
        star: 5,
        skill_name1: locale!(
            zh_cn: "普通攻击·梦我梦心",
            en: "Normal Attack: Pure Heart, Pure Dreams"
        ),
        skill_name2: locale!(
            zh_cn: "秋沙歌枕巡礼",
            en: "Aisa Utamakura Pilgrimage"
        ),
        skill_name3: locale!(
            zh_cn: "安乐秘汤疗法",
            en: "Anraku Secret Spring Therapy"
        ),
    };
    type SkillType = YumemizukiMizukiSkillType;
    const SKILL: Self::SkillType = YUMEMIZUKI_MIZUKI_SKILL;
    type DamageEnumType = YumemizukiMizukiDamageEnum;
    type RoleEnum = ();

    #[cfg(not(target_family = "wasm"))]
    const SKILL_MAP: CharacterSkillMap = CharacterSkillMap {
        skill1: skill_map!(
            YumemizukiMizukiDamageEnum
            Normal1 hit_n_dmg!(1)
            Normal2 hit_n_dmg!(2)
            Normal3 hit_n_dmg!(3)
            Charged charged_dmg!()
            Plunging1 plunging_dmg!(1)
            Plunging2 plunging_dmg!(2)
            Plunging3 plunging_dmg!(3)
        ),
        skill2: skill_map!(
            YumemizukiMizukiDamageEnum
            E1 locale!(zh_cn: "技能伤害", en: "Skill DMG")
            E2 locale!(zh_cn: "持续攻击伤害", en: "Continuous Attack DMG")
            TalentEnhancedAttack locale!(zh_cn: "廓然梦生：强化持续攻击", en: "Unclouded Dream: Enhanced Continuous Attack")
            TalentStellarSwirl locale!(zh_cn: "廓然梦生：额外星扩散伤害", en: "Unclouded Dream: Additional Stellar Swirl DMG")
            C1Extra locale!(zh_cn: "一命：二十三夜待额外风伤", en: "C1: Extra Anemo DMG")
            C1StellarSwirl locale!(zh_cn: "一命：二十三夜待额外星扩散伤害", en: "C1: Additional Stellar Swirl DMG")
        ),
        skill3: skill_map!(
            YumemizukiMizukiDamageEnum
            Q1 locale!(zh_cn: "技能伤害", en: "Skill DMG")
            Q2 locale!(zh_cn: "梦念冲击波伤害", en: "Munen Shockwave DMG")
            QHeal locale!(zh_cn: "拾取点心回复生命值", en: "Snack Pick-Up HP Regeneration")
            C4ExtraHeal locale!(zh_cn: "四命：额外治疗量", en: "C4: Additional Healing")
        ),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG_DATA: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "talent2_rate",
            title: locale!(
                zh_cn: "天赋「昼想夜梦」比例",
                en: "Talent 2 Rate"
            ),
            config: ItemConfigType::Float { min: 0.0, max: 1.0, default: 0.0 }
        },
        ItemConfig {
            name: "enhanced_state",
            title: locale!(
                zh_cn: "强化状态（辉映·星扩散）",
                en: "Buffed State (Radiance: Stellar Swirl)"
            ),
            config: ItemConfigType::Bool { default: false }
        },
        ItemConfig {
            name: "c1_reaction_active",
            title: locale!(
                zh_cn: "一命「二十三夜待」生效",
                en: "C1 Twenty-Three Nights' Awaiting Active"
            ),
            config: ItemConfigType::Bool { default: true }
        }
    ]);

    fn damage_internal<D: DamageBuilder>(context: &DamageContext<'_, D::AttributeType>, s: usize, config: &CharacterSkillConfig, fumo: Option<Element>) -> D::Result {
        let s: YumemizukiMizukiDamageEnum = num::FromPrimitive::from_usize(s).unwrap();
        let (s1, s2, s3) = context.character_common_data.get_3_skill();

        use YumemizukiMizukiDamageEnum::*;
        let mut builder = D::new();

        if s == QHeal {
            let rate = YUMEMIZUKI_MIZUKI_SKILL.q_heal[s3];
            let fixed = YUMEMIZUKI_MIZUKI_SKILL.q_heal_fixed[s3];

            builder.add_em_ratio("技能倍率", rate);
            builder.add_extra_damage("技能倍率", fixed);

            return builder.heal(&context.attribute);
        }

        if s == C4ExtraHeal {
            builder.add_em_ratio("四命：额外治疗", 2.66);
            return builder.heal(&context.attribute);
        }

        if s == C1Extra {
            if context.character_common_data.constellation >= 1 {
                builder.add_em_ratio("一命：二十三夜待额外攻击", 10.0);
            }
            return builder.damage(
                &context.attribute,
                &context.enemy,
                Element::Anemo,
                SkillType::ElementalSkill,
                context.character_common_data.level,
                fumo
            );
        }

        if s == C1StellarSwirl {
            if context.character_common_data.constellation >= 1 {
                builder.add_em_ratio("一命：二十三夜待额外星扩散伤害", 4.0);
                builder.add_direct_stellarswirl_ratio("一命：二十三夜待额外星扩散伤害", 4.0);
            }
            return builder.damage(
                &context.attribute,
                &context.enemy,
                Element::Anemo,
                SkillType::NoneType,
                context.character_common_data.level,
                fumo
            );
        }

        if s == TalentEnhancedAttack {
            builder.add_atk_ratio("持续攻击技能倍率", YUMEMIZUKI_MIZUKI_SKILL.e_dmg2[s2]);
            builder.add_em_ratio(
                "廓然梦生：基础伤害提升",
                10.0,
            );
            return builder.damage(
                &context.attribute,
                &context.enemy,
                Element::Anemo,
                SkillType::ElementalSkill,
                context.character_common_data.level,
                fumo
            );
        }

        if s == TalentStellarSwirl {
            builder.add_em_ratio("辉映·星扩散额外伤害", 10.0);
            builder.add_direct_stellarswirl_ratio("辉映·星扩散额外伤害", 10.0);
            return builder.damage(
                &context.attribute,
                &context.enemy,
                Element::Anemo,
                SkillType::NoneType,
                context.character_common_data.level,
                fumo
            );
        }


        let rate = match s {
            Normal1 => YUMEMIZUKI_MIZUKI_SKILL.normal_dmg1[s1],
            Normal2 => YUMEMIZUKI_MIZUKI_SKILL.normal_dmg2[s1],
            Normal3 => YUMEMIZUKI_MIZUKI_SKILL.normal_dmg3[s1],
            Charged => YUMEMIZUKI_MIZUKI_SKILL.charged_dmg[s1],
            Plunging1 => YUMEMIZUKI_MIZUKI_SKILL.plunging_dmg1[s1],
            Plunging2 => YUMEMIZUKI_MIZUKI_SKILL.plunging_dmg2[s1],
            Plunging3 => YUMEMIZUKI_MIZUKI_SKILL.plunging_dmg3[s1],
            E1 => YUMEMIZUKI_MIZUKI_SKILL.e_dmg1[s2],
            E2 => YUMEMIZUKI_MIZUKI_SKILL.e_dmg2[s2],
            Q1 => YUMEMIZUKI_MIZUKI_SKILL.q_dmg1[s3],
            Q2 => YUMEMIZUKI_MIZUKI_SKILL.q_dmg2[s3],
            _ => 0.0
        };

        builder.add_atk_ratio("技能倍率", rate);
        builder.damage(
            &context.attribute,
            &context.enemy,
            Element::Anemo,
            s.get_skill_type(),
            context.character_common_data.level,
            fumo
        )
    }

    fn new_effect<A: Attribute>(common_data: &CharacterCommonData, config: &CharacterConfig) -> Option<Box<dyn ChangeAttribute<A>>> {
        match *config {
            CharacterConfig::YumemizukiMizuki { talent2_rate, enhanced_state, c1_reaction_active } => {
                let (_, s2, _) = common_data.get_3_skill();
                let e_bonus = YUMEMIZUKI_MIZUKI_SKILL.e_bonus[s2];
                Some(Box::new(YumemizukiMizukiEffect {
                    talent2_rate,
                    e_bonus,
                    enhanced_state,
                    c1_reaction_active,
                    constellation: common_data.constellation,
                }))
            },
            _ => None
        }
    }

    fn get_target_function_by_role(_role_index: usize, _team: &TeamQuantization, _c: &CharacterCommonData, _w: &WeaponCommonData) -> Box<dyn TargetFunction> {
        Box::new(crate::target_functions::target_functions::YumemizukiMizukiDefaultTargetFunction)
    }
}
