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

pub struct LohenSkillType {
    // 普通攻击·西风枪术·破誓 (常态)
    pub normal_dmg1: [f64; 15],
    pub normal_dmg2: [f64; 15],
    pub normal_dmg3: [f64; 15], // ×3
    pub normal_dmg4: [f64; 15],
    pub normal_dmg51: [f64; 15],
    pub normal_dmg52: [f64; 15],
    pub charged_dmg: [f64; 15], // ×2
    pub plunging_dmg1: [f64; 15],
    pub plunging_dmg2: [f64; 15],
    pub plunging_dmg3: [f64; 15],

    // 奇兵诡出 (奇谋状态强化普攻数据)
    pub covert_normal_dmg1: [f64; 15],
    pub covert_normal_dmg2: [f64; 15],
    pub covert_normal_dmg3: [f64; 15], // ×3
    pub covert_normal_dmg4: [f64; 15],
    pub covert_normal_dmg51: [f64; 15],
    pub covert_normal_dmg52: [f64; 15],
    pub covert_charged_dmg: [f64; 15], // ×2

    // 镂骨彻心 (4段，按争胜数提升 0.4%/点)
    pub e_carve_dmg: [f64; 15], // ×4

    // 元素爆发·裁罚遂成 (6段，按争胜数提升 0.4%/点)
    pub q_dmg: [f64; 15], // ×6
}

pub const LOHEN_SKILL: LohenSkillType = LohenSkillType {
    normal_dmg1: [0.5399, 0.5839, 0.6278, 0.6906, 0.7345, 0.7848, 0.8538, 0.9229, 0.9919, 1.0673, 1.1426, 1.218, 1.2933, 1.3686, 1.444],
    normal_dmg2: [0.5644, 0.6104, 0.6563, 0.7219, 0.7679, 0.8204, 0.8926, 0.9648, 1.037, 1.1157, 1.1945, 1.2732, 1.352, 1.4308, 1.5095],
    normal_dmg3: [0.2542, 0.2749, 0.2956, 0.3251, 0.3458, 0.3695, 0.402, 0.4345, 0.467, 0.5025, 0.538, 0.5734, 0.6089, 0.6444, 0.6798],
    normal_dmg4: [0.7523, 0.8135, 0.8747, 0.9622, 1.0234, 1.0934, 1.1896, 1.2858, 1.3821, 1.487, 1.592, 1.697, 1.8019, 1.9069, 2.0119],
    normal_dmg51: [0.3686, 0.3986, 0.4286, 0.4714, 0.5014, 0.5357, 0.5829, 0.63, 0.6772, 0.7286, 0.78, 0.8314, 0.8829, 0.9343, 0.9857],
    normal_dmg52: [0.5529, 0.5979, 0.6429, 0.7072, 0.7522, 0.8036, 0.8743, 0.945, 1.0157, 1.0929, 1.17, 1.2472, 1.3243, 1.4015, 1.4786],
    charged_dmg: [0.6588, 0.7124, 0.766, 0.8426, 0.8962, 0.9575, 1.0418, 1.126, 1.2103, 1.3022, 1.3941, 1.486, 1.578, 1.6699, 1.7618],
    plunging_dmg1: [0.6393, 0.6914, 0.7434, 0.8177, 0.8698, 0.9293, 1.011, 1.0928, 1.1746, 1.2638, 1.353, 1.4422, 1.5314, 1.6206, 1.7098],
    plunging_dmg2: [1.2784, 1.3824, 1.4865, 1.6351, 1.7392, 1.8581, 2.0216, 2.1851, 2.3486, 2.527, 2.7054, 2.8838, 3.0622, 3.2405, 3.4189],
    plunging_dmg3: [1.5968, 1.7267, 1.8567, 2.0424, 2.1723, 2.3209, 2.5251, 2.7293, 2.9336, 3.1564, 3.3792, 3.602, 3.8248, 4.0476, 4.2704],

    covert_normal_dmg1: [0.8099, 0.8758, 0.9417, 1.0359, 1.1018, 1.1771, 1.2807, 1.3843, 1.4879, 1.6009, 1.7139, 1.8269, 1.9399, 2.0529, 2.1659],
    covert_normal_dmg2: [0.8466, 0.9156, 0.9845, 1.0829, 1.1518, 1.2306, 1.3389, 1.4472, 1.5555, 1.6736, 1.7917, 1.9099, 2.028, 2.1461, 2.2643],
    covert_normal_dmg3: [0.3813, 0.4123, 0.4434, 0.4877, 0.5187, 0.5542, 0.603, 0.6518, 0.7005, 0.7537, 0.8069, 0.8601, 0.9133, 0.9665, 1.0198],
    covert_normal_dmg4: [1.1284, 1.2202, 1.3121, 1.4433, 1.5351, 1.6401, 1.7844, 1.9288, 2.0731, 2.2305, 2.388, 2.5454, 2.7029, 2.8603, 3.0178],
    covert_normal_dmg51: [0.5529, 0.5979, 0.6429, 0.7072, 0.7522, 0.8036, 0.8743, 0.945, 1.0157, 1.0929, 1.17, 1.2472, 1.3243, 1.4015, 1.4786],
    covert_normal_dmg52: [0.8293, 0.8968, 0.9643, 1.0607, 1.1282, 1.2054, 1.3115, 1.4175, 1.5236, 1.6393, 1.755, 1.8708, 1.9865, 2.1022, 2.2179],
    covert_charged_dmg: [0.9881, 1.0686, 1.149, 1.2639, 1.3443, 1.4363, 1.5626, 1.689, 1.8154, 1.9533, 2.0912, 2.2291, 2.3669, 2.5048, 2.6427],

    // 镂骨彻心 60% × 4
    e_carve_dmg: [0.60, 0.645, 0.69, 0.75, 0.795, 0.84, 0.90, 0.96, 1.02, 1.08, 1.14, 1.20, 1.275, 1.35, 1.425],
    // 裁罚遂成 118.8% × 6
    q_dmg: [1.188, 1.2771, 1.3662, 1.485, 1.5741, 1.6632, 1.782, 1.9008, 2.0196, 2.1384, 2.2572, 2.376, 2.5245, 2.673, 2.8215],
};

pub const LOHEN_STATIC_DATA: CharacterStaticData = CharacterStaticData {
    name: CharacterName::Lohen,
    internal_name: "Lohen",
    name_locale: locale!(zh_cn: "洛恩", en: "Lohen"),
    element: Element::Cryo,
    hp: [1001.0, 2597.0, 3455.0, 5170.0, 5779.0, 6649.0, 7462.0, 8341.0, 8951.0, 9838.0, 10448.0, 11345.0, 11954.0, 12858.0, 13772.0],
    atk: [26.81, 69.55, 92.54, 138.47, 154.8, 178.1, 199.88, 223.42, 239.76, 263.51, 279.85, 303.87, 320.2, 344.42, 421.91],
    def: [61.03, 158.3, 210.63, 315.17, 352.35, 405.38, 454.95, 508.53, 545.71, 599.78, 636.96, 691.64, 728.82, 783.93, 839.64],
    sub_stat: CharacterSubStatFamily::CriticalDamage384,
    weapon_type: WeaponType::Polearm,
    star: 5,
    skill_name1: locale!(zh_cn: "普通攻击·西风枪术·破誓", en: "Normal Attack: Favonius Bladework - Oath"),
    skill_name2: locale!(zh_cn: "奇兵诡出", en: "Covert Stratagem"),
    skill_name3: locale!(zh_cn: "裁罚遂成", en: "Verdict Carried Out"),
};

damage_enum!(
    LohenDamageEnum
    Normal1
    Normal2
    Normal3
    Normal4
    Normal51
    Normal52
    Charged
    Plunging1
    Plunging2
    Plunging3
    CovertNormal1
    CovertNormal2
    CovertNormal3
    CovertNormal4
    CovertNormal51
    CovertNormal52
    CovertCharged
    CovertPlunging1
    CovertPlunging2
    CovertPlunging3
    ECarve
    Q1
    C2Slash
);

impl LohenDamageEnum {
    pub fn get_skill_type(&self) -> SkillType {
        use LohenDamageEnum::*;
        match *self {
            Normal1 | Normal2 | Normal3 | Normal4 | Normal51 | Normal52 => SkillType::NormalAttack,
            Charged => SkillType::ChargedAttack,
            Plunging1 => SkillType::PlungingAttackInAction,
            Plunging2 | Plunging3 => SkillType::PlungingAttackOnGround,
            CovertNormal1 | CovertNormal2 | CovertNormal3 | CovertNormal4 | CovertNormal51 | CovertNormal52 => SkillType::NormalAttack,
            CovertCharged => SkillType::ChargedAttack,
            CovertPlunging1 => SkillType::PlungingAttackInAction,
            CovertPlunging2 | CovertPlunging3 => SkillType::PlungingAttackOnGround,
            ECarve | C2Slash => SkillType::ElementalSkill,
            Q1 => SkillType::ElementalBurst,
        }
    }

    pub fn get_element(&self) -> Element {
        use LohenDamageEnum::*;
        match *self {
            Normal1 | Normal2 | Normal3 | Normal4 | Normal51 | Normal52 | Charged
            | Plunging1 | Plunging2 | Plunging3 => Element::Physical,
            // 奇谋状态下的普攻/重击/下落都强制冰元素
            _ => Element::Cryo,
        }
    }
}

pub struct LohenEffect {
    pub constellation: usize,
    pub has_talent2: bool,
    pub has_talent1: bool,
    /// A4 戏言的杰作: 队友触发冰反应 → 全队 +15% ATK
    pub talent_atk_buff_active: bool,
    /// 隐藏天赋「魔女的前夜礼·不愈之刺」: 争胜≥50%上限 → 普攻+重击 +40%伤害
    pub arcane_active: bool,
    /// 争胜数 (0-300, C1后上限300)，按 0.4%/点 提升镂骨彻心/Q伤害
    pub vie_count: f64,
    /// C6 身沦魂销，唯余欢悦: 镂骨彻心/裁罚遂成 暴击伤害 +175%
    pub c6_buff_active: bool,
}

impl<A: Attribute> ChangeAttribute<A> for LohenEffect {
    fn change_attribute(&self, attribute: &mut A) {
        // A4 戏言的杰作: +15% ATK (队友触发冰反应后)
        if self.has_talent2 && self.talent_atk_buff_active {
            attribute.add_atk_percentage("天赋「戏言的杰作」", 0.15);
        }

        // 魔女·秘仪: 普通攻击 / 重击 +40%伤害
        if self.arcane_active {
            attribute.set_value_by(AttributeName::BonusNormalAttack, "魔导·秘仪", 0.40);
            attribute.set_value_by(AttributeName::BonusChargedAttack, "魔导·秘仪", 0.40);
        }

        // 桥接争胜数到 USER1，供 damage_internal 读取
        // C0 时上限 100，C1 后上限提升至 300（命座「往昔微风，载满悲歌」）
        let cap = if self.constellation >= 1 { 300.0 } else { 100.0 };
        let vie_clamped = self.vie_count.min(cap).max(0.0);
        attribute.set_value_by(AttributeName::USER1, "争胜点数", vie_clamped);

        // 桥接 C6 开关到 USER2
        if self.c6_buff_active {
            attribute.set_value_by(AttributeName::USER2, "C6「身沦魂销，唯余欢悦」", 1.0);
        }
    }
}

pub struct Lohen;

impl CharacterTrait for Lohen {
    const STATIC_DATA: CharacterStaticData = LOHEN_STATIC_DATA;
    type SkillType = LohenSkillType;
    const SKILL: Self::SkillType = LOHEN_SKILL;
    type DamageEnumType = LohenDamageEnum;
    type RoleEnum = ();

    #[cfg(not(target_family = "wasm"))]
    const SKILL_MAP: CharacterSkillMap = CharacterSkillMap {
        skill1: skill_map!(
            LohenDamageEnum
            Normal1 hit_n_dmg!(1)
            Normal2 hit_n_dmg!(2)
            Normal3 locale!(zh_cn: "三段伤害/3", en: "3-Hit DMG/3")
            Normal4 hit_n_dmg!(4)
            Normal51 hit_n_dmg!(5, 1)
            Normal52 hit_n_dmg!(5, 2)
            Charged locale!(zh_cn: "重击伤害/2", en: "Charged Attack DMG/2")
            Plunging1 plunging_dmg!(1)
            Plunging2 plunging_dmg!(2)
            Plunging3 plunging_dmg!(3)
        ),
        skill2: skill_map!(
            LohenDamageEnum
            CovertNormal1 locale!(zh_cn: "奇谋·一段伤害", en: "Covert 1-Hit DMG")
            CovertNormal2 locale!(zh_cn: "奇谋·二段伤害", en: "Covert 2-Hit DMG")
            CovertNormal3 locale!(zh_cn: "奇谋·三段伤害/3", en: "Covert 3-Hit DMG/3")
            CovertNormal4 locale!(zh_cn: "奇谋·四段伤害", en: "Covert 4-Hit DMG")
            CovertNormal51 locale!(zh_cn: "奇谋·五段伤害-1", en: "Covert 5-Hit DMG-1")
            CovertNormal52 locale!(zh_cn: "奇谋·五段伤害-2", en: "Covert 5-Hit DMG-2")
            CovertCharged locale!(zh_cn: "奇谋·重击伤害/2", en: "Covert Charged DMG/2")
            CovertPlunging1 locale!(zh_cn: "奇谋·下坠期间伤害", en: "Covert Plunge DMG")
            CovertPlunging2 locale!(zh_cn: "奇谋·低空坠地冲击伤害", en: "Covert Low Plunge DMG")
            CovertPlunging3 locale!(zh_cn: "奇谋·高空坠地冲击伤害", en: "Covert High Plunge DMG")
            ECarve locale!(zh_cn: "镂骨彻心伤害/4", en: "Bone-Carving Strike DMG/4")
            C2Slash locale!(zh_cn: "C2「凡飞翔者，皆为靶标」追加伤害", en: "C2 Extra DMG")
        ),
        skill3: skill_map!(
            LohenDamageEnum
            Q1 locale!(zh_cn: "裁罚遂成伤害/6", en: "Verdict Carried Out DMG/6")
        ),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG_DATA: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "talent_atk_buff_active",
            title: locale!(
                zh_cn: "天赋「戏言的杰作」：+15% 攻击力",
                en: "Tactful Wit: +15% ATK"
            ),
            config: ItemConfigType::Bool { default: true }
        },
        ItemConfig {
            name: "arcane_active",
            title: locale!(
                zh_cn: "魔导·秘仪：普通攻击/重击 +40% 伤害",
                en: "Arcane Mystery: Normal/Charged +40% DMG"
            ),
            config: ItemConfigType::Bool { default: true }
        },
        ItemConfig {
            name: "vie_count",
            title: locale!(
                zh_cn: "争胜点数：提升镂骨彻心/裁罚遂成伤害（0~300，0.4%/点）",
                en: "Vie Stacks: +0.4% Carve/Burst DMG per stack (0~300)"
            ),
            config: ItemConfigType::Float { min: 0.0, max: 300.0, default: 300.0 }
        },
        ItemConfig {
            name: "c6_buff_active",
            title: locale!(
                zh_cn: "六命：镂骨彻心/裁罚遂成暴击伤害 +175%",
                en: "C6: ECarve/Burst Crit DMG +175%"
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
        let s: LohenDamageEnum = num::FromPrimitive::from_usize(s).unwrap();
        let (s1, s2, s3) = context.character_common_data.get_3_skill();

        use LohenDamageEnum::*;
        let mut builder = D::new();

        let ratio = match s {
            Normal1 => LOHEN_SKILL.normal_dmg1[s1],
            Normal2 => LOHEN_SKILL.normal_dmg2[s1],
            Normal3 => LOHEN_SKILL.normal_dmg3[s1],
            Normal4 => LOHEN_SKILL.normal_dmg4[s1],
            Normal51 => LOHEN_SKILL.normal_dmg51[s1],
            Normal52 => LOHEN_SKILL.normal_dmg52[s1],
            Charged => LOHEN_SKILL.charged_dmg[s1],
            Plunging1 => LOHEN_SKILL.plunging_dmg1[s1],
            Plunging2 => LOHEN_SKILL.plunging_dmg2[s1],
            Plunging3 => LOHEN_SKILL.plunging_dmg3[s1],
            CovertNormal1 => LOHEN_SKILL.covert_normal_dmg1[s2],
            CovertNormal2 => LOHEN_SKILL.covert_normal_dmg2[s2],
            CovertNormal3 => LOHEN_SKILL.covert_normal_dmg3[s2],
            CovertNormal4 => LOHEN_SKILL.covert_normal_dmg4[s2],
            CovertNormal51 => LOHEN_SKILL.covert_normal_dmg51[s2],
            CovertNormal52 => LOHEN_SKILL.covert_normal_dmg52[s2],
            CovertCharged => LOHEN_SKILL.covert_charged_dmg[s2],
            CovertPlunging1 => LOHEN_SKILL.plunging_dmg1[s2],
            CovertPlunging2 => LOHEN_SKILL.plunging_dmg2[s2],
            CovertPlunging3 => LOHEN_SKILL.plunging_dmg3[s2],
            ECarve => LOHEN_SKILL.e_carve_dmg[s2],
            Q1 => LOHEN_SKILL.q_dmg[s3],
            C2Slash => 5.00,
        };
        builder.add_atk_ratio("技能倍率", ratio);

        // 镂骨彻心 / 裁罚遂成: 每点争胜提升原本伤害 0.4%（独立乘区，从 USER1 桥接读取）
        let vie_used = context.attribute.get_value(AttributeName::USER1);
        if matches!(s, ECarve | Q1) && vie_used > 0.0 {
            builder.add_extra_independent_multiplier("争胜加成", 0.004 * vie_used);
        }

        // C6 身沦魂销，唯余欢悗: 镂骨彻心 / 裁罚遂成 暴击伤害 +175%（需启用开关，不作用于 C2 追加斩）
        let c6_active = context.character_common_data.constellation >= 6
            && context.attribute.get_value(AttributeName::USER2) > 0.5;
        if c6_active && matches!(s, ECarve | Q1) {
            builder.add_extra_critical_damage("C6 暴击伤害提升", 1.75);
        }

        // 奇谋状态下的冰元素附魔不可被外部附魔覆盖
        let effective_fumo = if matches!(
            s,
            CovertNormal1 | CovertNormal2 | CovertNormal3 | CovertNormal4
                | CovertCharged
                | CovertPlunging1 | CovertPlunging2 | CovertPlunging3
        ) {
            None
        } else {
            fumo
        };

        builder.damage(
            &context.attribute,
            &context.enemy,
            s.get_element(),
            s.get_skill_type(),
            context.character_common_data.level,
            effective_fumo,
        )
    }

    fn new_effect<A: Attribute>(common_data: &CharacterCommonData, config: &CharacterConfig) -> Option<Box<dyn ChangeAttribute<A>>> {
        let (talent_atk_buff_active, arcane_active, vie_count, c6_buff_active) = match *config {
            CharacterConfig::Lohen { talent_atk_buff_active, arcane_active, vie_count, c6_buff_active } =>
                (talent_atk_buff_active, arcane_active, vie_count, c6_buff_active),
            _ => (true, true, 100.0, false),
        };

        Some(Box::new(LohenEffect {
            constellation: common_data.constellation as usize,
            has_talent2: common_data.has_talent2,
            has_talent1: common_data.has_talent1,
            talent_atk_buff_active,
            arcane_active,
            vie_count,
            c6_buff_active,
        }))
    }

    fn get_target_function_by_role(_role_index: usize, _team: &TeamQuantization, _c: &CharacterCommonData, _w: &WeaponCommonData) -> Box<dyn TargetFunction> {
        Box::new(crate::target_functions::target_functions::cryo::lohen_default::LohenDefaultTargetFunction)
    }
}
