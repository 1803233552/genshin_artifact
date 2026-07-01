use crate::attribute::{Attribute, AttributeName};
use crate::buffs::{Buff, BuffConfig};
use crate::buffs::buff::BuffMeta;
use crate::buffs::buff_meta::{BuffFrom, BuffGenre, BuffImage, BuffMetaData};
use crate::buffs::buff_name::BuffName;
use crate::character::CharacterName;
use crate::character::characters::Mona;
use crate::character::traits::CharacterTrait;
use crate::common::item_config_type::{ItemConfig, ItemConfigType};
use crate::enemies::Enemy;

pub struct BuffMonaQ {
    pub c4: bool,
    pub c4_magus: bool,
    pub skill3: usize,
}

impl<A: Attribute> Buff<A> for BuffMonaQ {
    fn change_attribute(&self, attribute: &mut A) {
        let bonus = Mona::SKILL.elemental_burst_bonus[self.skill3 - 1];
        attribute.set_value_by(AttributeName::BonusBase, "BUFF: 莫娜「星异」", bonus);
        if self.c4 {
            attribute.set_value_by(AttributeName::CriticalBase, "BUFF: 莫娜四命「灭绝的预言」", 0.15);
        }
        if self.c4_magus {
            // 四命「灭绝的预言」（魔导·秘仪）：队伍中所有魔导角色攻击处于星异状态下的敌人时，暴击伤害提升15%
            attribute.set_value_by(AttributeName::CriticalDamageBase, "BUFF: 莫娜四命「灭绝的预言」（魔导·秘仪）", 0.15);
        }
    }
}

impl BuffMeta for BuffMonaQ {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::MonaQ,
        name_locale: crate::common::i18n::locale!(
            zh_cn: "莫娜-「星异」",
            en: "Mona-「Omen」",
        ),
        image: BuffImage::Avatar(CharacterName::Mona),
        genre: BuffGenre::Character,
        description: Some(crate::common::i18n::locale!(
            zh_cn: "莫娜Q技能：对敌人施加星异的伤害加成效果，并以此提高这一次造成的伤害。四命：队伍中所有角色攻击处于星异状态下的敌人时，暴击率提升15%；魔导·秘仪：魔导角色攻击星异敌人时暴击伤害提升15%。",
            en: "Mona Q: Applies Omen DMG bonus. C4: all party members gain +15% Crit Rate vs Omen enemies. Magus: Magus characters gain +15% Crit DMG vs Omen enemies.",
        )),
        from: BuffFrom::Character(CharacterName::Mona),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "skill3",
            title: crate::common::i18n::locale!(
                zh_cn: "Q技能等级",
                en: "Q Level",
            ),
            config: ItemConfigType::Int { min: 1, max: 15, default: 9 }
        },
        ItemConfig {
            name: "c4",
            title: crate::common::i18n::locale!(
                zh_cn: "是否4命",
                en: "C4",
            ),
            config: ItemConfigType::Bool { default: false }
        },
        ItemConfig {
            name: "c4_magus",
            title: crate::common::i18n::locale!(
                zh_cn: "4命魔导暴伤（魔导·秘仪）",
                en: "C4 Magus Crit DMG",
            ),
            config: ItemConfigType::Bool { default: false }
        }
    ]);

    fn create<A: Attribute>(b: &BuffConfig) -> Box<dyn Buff<A>> {
        let (c4, c4_magus, skill3) = match *b {
            BuffConfig::MonaQ { c4, c4_magus, skill3 } => (c4, c4_magus, skill3),
            _ => (false, false, 1)
        };
        Box::new(BuffMonaQ {
            c4, c4_magus, skill3
        })
    }
}


pub struct BuffMonaC1 {
    pub off_field: bool,
}

impl<A: Attribute> Buff<A> for BuffMonaC1 {
    fn change_attribute(&self, attribute: &mut A) {
        // 沉没的预言（魔导·秘仪强化态）：后台角色触发时，增伤提升至原本160%（即24%）
        let v = if self.off_field { 0.15 * 1.6 } else { 0.15 };
        attribute.set_value_by(AttributeName::EnhanceElectroCharged, "BUFF: 莫娜一命「沉没的预言」", v);
        attribute.set_value_by(AttributeName::EnhanceVaporize, "BUFF: 莫娜一命「沉没的预言」", v);
        attribute.set_value_by(AttributeName::EnhanceSwirlHydro, "BUFF: 莫娜一命「沉没的预言」", v);
    }
}

impl BuffMeta for BuffMonaC1 {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::MonaC1,
        name_locale: crate::common::i18n::locale!(
            zh_cn: "莫娜-「沉没的预言」",
            en: "Mona-「Prophecy of Submersion」",
        ),
        image: BuffImage::Avatar(CharacterName::Mona),
        genre: BuffGenre::Character,
        description: Some(crate::common::i18n::locale!(
            zh_cn: "莫娜命座1：队伍中自己的角色攻击命中处于星异状态下的敌人后的8秒内，水元素相关反应的效果提升15%；魔导·秘仪强化态下，后台角色触发时增伤提升至原本160%（即24%）。",
            en: "Mona C1: After hitting Omen enemies, Hydro-related reaction effects increase by 15% for 8s. Magus: off-field characters trigger at 160% (i.e. 24%).",
        )),
        from: BuffFrom::Character(CharacterName::Mona),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "off_field",
            title: crate::common::i18n::locale!(
                zh_cn: "后台角色触发（魔导·秘仪×1.6）",
                en: "Off-field (Magus ×1.6)",
            ),
            config: ItemConfigType::Bool { default: false }
        }
    ]);

    fn create<A: Attribute>(b: &BuffConfig) -> Box<dyn Buff<A>> {
        let off_field = match *b {
            BuffConfig::MonaC1 { off_field } => off_field,
            _ => false
        };
        Box::new(BuffMonaC1 { off_field })
    }
}

pub struct BuffMonaC2;

impl<A: Attribute> Buff<A> for BuffMonaC2 {
    fn change_attribute(&self, attribute: &mut A) {
        // 星月的连珠（魔导·秘仪强化态）：莫娜重击命中敌人时，使队伍中附近所有角色元素精通提升80点，持续12秒
        attribute.set_value_by(AttributeName::ElementalMastery, "BUFF: 莫娜二命「星月的连珠」", 80.0);
    }
}

impl BuffMeta for BuffMonaC2 {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::MonaC2,
        name_locale: crate::common::i18n::locale!(
            zh_cn: "莫娜-「星月的连珠」",
            en: "Mona-「Lunar Chain」",
        ),
        image: BuffImage::Avatar(CharacterName::Mona),
        genre: BuffGenre::Character,
        description: Some(crate::common::i18n::locale!(
            zh_cn: "莫娜命座2（魔导·秘仪）：莫娜的重击命中敌人时，会使队伍中附近的所有角色的元素精通提升80点，持续12秒。",
            en: "Mona C2 (Magus): When Mona's Charged Attack hits an enemy, all nearby party members' Elemental Mastery is increased by 80 for 12s.",
        )),
        from: BuffFrom::Character(CharacterName::Mona),
    };

    fn create<A: Attribute>(_b: &BuffConfig) -> Box<dyn Buff<A>> {
        Box::new(BuffMonaC2)
    }
}

pub struct BuffMonaMagusGlow {
    pub stack: f64,
}

impl<A: Attribute> Buff<A> for BuffMonaMagusGlow {
    fn change_attribute(&self, attribute: &mut A) {
        // 魔导·秘仪「水星天的辉光」：队伍中自己的其他角色触发蒸发反应时，每消耗一层使本次蒸发伤害提升5%，至多3层
        attribute.set_value_by(AttributeName::EnhanceVaporize, "BUFF: 莫娜「水星天的辉光」（魔导·秘仪）", 0.05 * self.stack);
    }
}

impl BuffMeta for BuffMonaMagusGlow {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::MonaMagusGlow,
        name_locale: crate::common::i18n::locale!(
            zh_cn: "莫娜-「水星天的辉光」（魔导·秘仪）",
            en: "Mona-「Aquarius Radiance」(Magus)",
        ),
        image: BuffImage::Avatar(CharacterName::Mona),
        genre: BuffGenre::Character,
        description: Some(crate::common::i18n::locale!(
            zh_cn: "莫娜魔导·秘仪：莫娜的普通攻击或重击命中敌人时获得「水星天的辉光」，至多3层。队伍中自己的其他角色触发蒸发反应时，消耗所有辉光，每层使本次蒸发伤害提升5%（至多15%）。",
            en: "Mona Magus: Mona gains Aquarius Radiance (up to 3 stacks). When other party members trigger Vaporize, all stacks are consumed, increasing Vaporize DMG by 5% per stack (up to 15%).",
        )),
        from: BuffFrom::Character(CharacterName::Mona),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "stack",
            title: crate::common::i18n::locale!(
                zh_cn: "辉光层数",
                en: "Stacks",
            ),
            config: ItemConfigType::Float { min: 0.0, max: 3.0, default: 3.0 }
        }
    ]);

    fn create<A: Attribute>(b: &BuffConfig) -> Box<dyn Buff<A>> {
        let stack = match *b {
            BuffConfig::MonaMagusGlow { stack } => stack,
            _ => 3.0
        };
        Box::new(BuffMonaMagusGlow { stack })
    }
}
