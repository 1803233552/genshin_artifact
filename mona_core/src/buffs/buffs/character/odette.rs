use crate::attribute::{Attribute, AttributeCommon, AttributeName};
use crate::buffs::buff::BuffMeta;
use crate::buffs::buff_meta::{BuffFrom, BuffGenre, BuffImage, BuffMetaData};
use crate::buffs::buff_name::BuffName;
use crate::buffs::{Buff, BuffConfig};
use crate::character::characters::cryo::odette::ODETTE_SKILL;
use crate::character::CharacterName;
use crate::common::i18n::locale;
use crate::common::item_config_type::{ItemConfig, ItemConfigType};

pub struct BuffOdetteTalent1 {
    pub atk: f64,
    pub radiance_mode: usize,
}

pub struct BuffOdetteMarvelousSplendor {
    pub stacks: usize,
}

pub struct BuffOdetteC2MarvelousSplendor {
    pub stacks: usize,
}

pub struct BuffOdetteC2SoloDance {
    pub radiance_mode: usize,
}

pub struct BuffOdetteC4SnowSwanDream {
    pub burst_level: usize,
}

pub struct BuffOdetteC6MarvelousSplendor;

impl<A: Attribute> Buff<A> for BuffOdetteTalent1 {
    fn change_attribute(&self, attribute: &mut A) {
        let base_bonus = (self.atk / 100.0 * 0.007).min(0.14);
        match self.radiance_mode {
            1 => attribute.set_value_by(
                AttributeName::EnhanceStellarConductBase,
                "BUFF: 奥黛塔「星耀祝礼·银晓之舞」",
                base_bonus,
            ),
            2 => attribute.set_value_by(
                AttributeName::EnhanceStellarSwirlBase,
                "BUFF: 奥黛塔「星耀祝礼·银晓之舞」",
                base_bonus,
            ),
            _ => {}
        }
    }
}

impl<A: Attribute> Buff<A> for BuffOdetteMarvelousSplendor {
    fn change_attribute(&self, attribute: &mut A) {
        let stacks = self.stacks.min(6);
        if stacks > 0 {
            attribute.set_value_by(
                AttributeName::EnhanceStellarGlimmerReaction,
                "BUFF: 奥黛塔「华彩」",
                0.15 * stacks as f64,
            );
        }
    }
}

impl<A: Attribute> Buff<A> for BuffOdetteC2MarvelousSplendor {
    fn change_attribute(&self, attribute: &mut A) {
        let stacks = self.stacks.min(6);
        if stacks > 0 {
            attribute.add_atk_percentage("BUFF: 奥黛塔二命「华彩」", 0.07 * stacks as f64);
        }
    }
}

impl<A: Attribute> Buff<A> for BuffOdetteC2SoloDance {
    fn change_attribute(&self, attribute: &mut A) {
        match self.radiance_mode {
            1 => {
                attribute.set_value_by(AttributeName::ResMinusCryo, "BUFF: 奥黛塔二命「独舞倒影」", 0.20);
                attribute.set_value_by(AttributeName::ResMinusElectro, "BUFF: 奥黛塔二命「独舞倒影」", 0.20);
            }
            2 => {
                attribute.set_value_by(AttributeName::ResMinusCryo, "BUFF: 奥黛塔二命「独舞倒影」", 0.20);
                attribute.set_value_by(AttributeName::ResMinusAnemo, "BUFF: 奥黛塔二命「独舞倒影」", 0.20);
            }
            _ => {}
        }
    }
}

impl<A: Attribute> Buff<A> for BuffOdetteC4SnowSwanDream {
    fn change_attribute(&self, attribute: &mut A) {
        let level = self.burst_level.clamp(1, 15) - 1;
        attribute.set_value_by(
            AttributeName::EnhanceStellarGlimmerReaction,
            "BUFF: 奥黛塔四命「雪鹄之梦」",
            ODETTE_SKILL.snow_swan_dream_bonus[level] * 0.5,
        );
    }
}

impl<A: Attribute> Buff<A> for BuffOdetteC6MarvelousSplendor {
    fn change_attribute(&self, attribute: &mut A) {
        attribute.set_value_by(
            AttributeName::ElevateStellarGlimmerReaction,
            "BUFF: 奥黛塔六命「华彩」",
            0.25,
        );
    }
}

impl BuffMeta for BuffOdetteTalent1 {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::OdetteTalent1,
        name_locale: locale!(zh_cn: "奥黛塔-「星耀祝礼·银晓之舞」", en: "Odette - Stellar Blessing"),
        image: BuffImage::Avatar(CharacterName::Odette),
        genre: BuffGenre::Character,
        description: Some(locale!(zh_cn: "基于奥黛塔攻击力提升对应星烁反应基础伤害。", en: "Increases the corresponding Stellar reaction base DMG based on Odette's ATK.")),
        from: BuffFrom::Character(CharacterName::Odette),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig { name: "atk", title: locale!(zh_cn: "奥黛塔攻击力", en: "Odette ATK"), config: ItemConfigType::Float { min: 0.0, max: 2000.0, default: 2000.0 } },
        ItemConfig { name: "radiance_mode", title: locale!(zh_cn: "辉映状态", en: "Radiance State"), config: ItemConfigType::Option { options: "无,星超导,星扩散", default: 1 } },
    ]);

    fn create<A: Attribute>(b: &BuffConfig) -> Box<dyn Buff<A>> {
        let (atk, radiance_mode) = match *b {
            BuffConfig::OdetteTalent1 { atk, radiance_mode } => (atk, radiance_mode),
            _ => (2000.0, 1),
        };
        Box::new(BuffOdetteTalent1 { atk, radiance_mode: radiance_mode.min(2) })
    }
}

impl BuffMeta for BuffOdetteMarvelousSplendor {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::OdetteMarvelousSplendor,
        name_locale: locale!(zh_cn: "奥黛塔-「华彩」", en: "Odette - Marvelous Splendor"),
        image: BuffImage::Avatar(CharacterName::Odette),
        genre: BuffGenre::Character,
        description: Some(locale!(zh_cn: "提升当前角色的星烁反应伤害。", en: "Increases the current character's Stellar reaction DMG.")),
        from: BuffFrom::Character(CharacterName::Odette),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig { name: "stacks", title: locale!(zh_cn: "华彩层数", en: "Marvelous Splendor Stacks"), config: ItemConfigType::Int { min: 0, max: 6, default: 4 } },
    ]);

    fn create<A: Attribute>(b: &BuffConfig) -> Box<dyn Buff<A>> {
        let stacks = match *b {
            BuffConfig::OdetteMarvelousSplendor { stacks } => stacks,
            _ => 4,
        };
        Box::new(BuffOdetteMarvelousSplendor { stacks })
    }
}

impl BuffMeta for BuffOdetteC2MarvelousSplendor {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::OdetteC2MarvelousSplendor,
        name_locale: locale!(zh_cn: "奥黛塔-「她想，我要见证雪鹄未见之梦」（华彩）", en: "Odette-「She Wishes to Witness the Snow Swan's Unseen Dream」 (Marvelous Splendor)"),
        image: BuffImage::Avatar(CharacterName::Odette),
        genre: BuffGenre::Character,
        description: Some(locale!(zh_cn: "奥黛塔命座2：每层华彩提升当前角色7%攻击力。", en: "Odette C2: Each Marvelous Splendor stack increases the current character's ATK by 7%.")),
        from: BuffFrom::Character(CharacterName::Odette),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig { name: "stacks", title: locale!(zh_cn: "华彩层数", en: "Marvelous Splendor Stacks"), config: ItemConfigType::Int { min: 0, max: 6, default: 4 } },
    ]);

    fn create<A: Attribute>(b: &BuffConfig) -> Box<dyn Buff<A>> {
        let stacks = match *b {
            BuffConfig::OdetteC2MarvelousSplendor { stacks } => stacks,
            _ => 4,
        };
        Box::new(BuffOdetteC2MarvelousSplendor { stacks })
    }
}

impl BuffMeta for BuffOdetteC2SoloDance {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::OdetteC2SoloDance,
        name_locale: locale!(zh_cn: "奥黛塔-「她想，我要见证雪鹄未见之梦」（独舞倒影）", en: "Odette-「She Wishes to Witness the Snow Swan's Unseen Dream」 (Solo Dance Reflection)"),
        image: BuffImage::Avatar(CharacterName::Odette),
        genre: BuffGenre::Character,
        description: Some(locale!(zh_cn: "奥黛塔命座2：独舞倒影在场时，根据辉映状态降低对应元素抗性20%。", en: "Odette C2: While Solo Dance Reflection is present, decreases the corresponding elemental RES by 20% based on the Radiance state.")),
        from: BuffFrom::Character(CharacterName::Odette),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig { name: "radiance_mode", title: locale!(zh_cn: "辉映状态", en: "Radiance State"), config: ItemConfigType::Option { options: "无,星超导,星扩散", default: 1 } },
    ]);

    fn create<A: Attribute>(b: &BuffConfig) -> Box<dyn Buff<A>> {
        let radiance_mode = match *b {
            BuffConfig::OdetteC2SoloDance { radiance_mode } => radiance_mode,
            _ => 1,
        };
        Box::new(BuffOdetteC2SoloDance { radiance_mode: radiance_mode.min(2) })
    }
}

impl BuffMeta for BuffOdetteC4SnowSwanDream {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::OdetteC4SnowSwanDream,
        name_locale: locale!(zh_cn: "奥黛塔-「向上，坠往恍惚、燃烧的蓝空」", en: "Odette-「Upward, Plunging into the Dazed, Burning Blue Sky」"),
        image: BuffImage::Avatar(CharacterName::Odette),
        genre: BuffGenre::Character,
        description: Some(locale!(zh_cn: "奥黛塔命座4：将奥黛塔雪鹄之梦效果的50%赋予当前角色。", en: "Odette C4: Grants the current character 50% of Odette's Snow Swan's Dream effect.")),
        from: BuffFrom::Character(CharacterName::Odette),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig { name: "burst_level", title: locale!(zh_cn: "元素爆发等级", en: "Elemental Burst Level"), config: ItemConfigType::Int { min: 1, max: 15, default: 10 } },
    ]);

    fn create<A: Attribute>(b: &BuffConfig) -> Box<dyn Buff<A>> {
        let burst_level = match *b {
            BuffConfig::OdetteC4SnowSwanDream { burst_level } => burst_level,
            _ => 10,
        };
        Box::new(BuffOdetteC4SnowSwanDream { burst_level })
    }
}

impl BuffMeta for BuffOdetteC6MarvelousSplendor {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::OdetteC6MarvelousSplendor,
        name_locale: locale!(zh_cn: "奥黛塔-「伸出手，触及苍穹永恒的面容」", en: "Odette-「Reach Out, Touch the Eternal Face of the Firmament」"),
        image: BuffImage::Avatar(CharacterName::Odette),
        genre: BuffGenre::Character,
        description: Some(locale!(zh_cn: "奥黛塔命座6：提升处于华彩影响下角色的星烁反应擢升25%。", en: "Odette C6: Increases Stellar reaction elevation for characters affected by Marvelous Splendor by 25%.")),
        from: BuffFrom::Character(CharacterName::Odette),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = None;

    fn create<A: Attribute>(_b: &BuffConfig) -> Box<dyn Buff<A>> {
        Box::new(BuffOdetteC6MarvelousSplendor)
    }
}
