use crate::attribute::{Attribute, AttributeName};
use crate::buffs::buff::BuffMeta;
use crate::buffs::buff_meta::{BuffFrom, BuffGenre, BuffImage, BuffMetaData};
use crate::buffs::buff_name::BuffName;
use crate::buffs::{Buff, BuffConfig};
use crate::character::characters::hydro::vodyanitsa::VODYANITSA_SKILL;
use crate::character::CharacterName;
use crate::common::i18n::locale;
use crate::common::item_config_type::{ItemConfig, ItemConfigType};

pub struct BuffVodyanitsaQ {
    pub skill2: usize,
}

pub struct BuffVodyanitsaTalent {
    pub hp: f64,
}

impl<A: Attribute> Buff<A> for BuffVodyanitsaTalent {
    fn change_attribute(&self, attribute: &mut A) {
        let stacks = ((self.hp - 40000.0).max(0.0) / 1000.0).floor().min(25.0);
        attribute.set_value_by(AttributeName::ExtraDmgHydro, "BUFF: 沃雅妮莎天赋「十二弦的泪歌」", stacks * 140.0);
        attribute.set_value_by(AttributeName::ExtraDmgCryo, "BUFF: 沃雅妮莎天赋「十二弦的泪歌」", stacks * 140.0);
        attribute.set_value_by(AttributeName::StellarSwirlExtraFixedDmg, "BUFF: 沃雅妮莎天赋「十二弦的泪歌」", stacks * 260.0);
    }
}

impl BuffMeta for BuffVodyanitsaTalent {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::VodyanitsaTalent,
        name_locale: locale!(zh_cn: "沃雅妮莎天赋-「十二弦的泪歌」", en: "Vodyanitsa Talent - Song of Twelve Strings"),
        image: BuffImage::Avatar(CharacterName::Vodyanitsa),
        genre: BuffGenre::Character,
        description: Some(locale!(zh_cn: "基于沃雅妮莎超过40000点的生命值，提升当前角色的水、冰伤害和星扩散伤害。", en: "Based on Vodyanitsa's HP above 40000, increases the current character's Hydro, Cryo, and Stellar Swirl damage.")),
        from: BuffFrom::Character(CharacterName::Vodyanitsa),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[ItemConfig {
        name: "hp",
        title: locale!(zh_cn: "沃雅妮莎生命值上限", en: "Vodyanitsa Max HP"),
        config: ItemConfigType::Float { min: 0.0, max: 100000.0, default: 40000.0 },
    }]);

    fn create<A: Attribute>(b: &BuffConfig) -> Box<dyn Buff<A>> {
        let hp = match *b { BuffConfig::VodyanitsaTalent { hp } => hp, _ => 40000.0 };
        Box::new(BuffVodyanitsaTalent { hp })
    }
}

impl<A: Attribute> Buff<A> for BuffVodyanitsaQ {
    fn change_attribute(&self, attribute: &mut A) {
        let level = self.skill2.clamp(1, 15) - 1;
        let res_minus = VODYANITSA_SKILL.e_res_minus[level];
        attribute.set_value_by(
            AttributeName::ResMinusHydro,
            "BUFF: 沃雅妮莎「遥久之歌」",
            res_minus,
        );
        attribute.set_value_by(
            AttributeName::ResMinusCryo,
            "BUFF: 沃雅妮莎「遥久之歌」",
            res_minus,
        );
    }
}

impl BuffMeta for BuffVodyanitsaQ {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::VodyanitsaQ,
        name_locale: locale!(zh_cn: "沃雅妮莎-「遥久之歌」", en: "Vodyanitsa - Song of Long Ago"),
        image: BuffImage::Avatar(CharacterName::Vodyanitsa),
        genre: BuffGenre::Character,
        description: Some(locale!(zh_cn: "遥久之歌：降低敌人的水元素抗性与冰元素抗性，降低数值按元素战技等级计算。", en: "Song of Long Ago: decreases the opponent's Hydro and Cryo RES based on Elemental Skill level.")),
        from: BuffFrom::Character(CharacterName::Vodyanitsa),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "skill2",
            title: locale!(zh_cn: "元素战技等级", en: "Elemental Skill Level"),
            config: ItemConfigType::Int { min: 1, max: 15, default: 9 },
        },
    ]);

    fn create<A: Attribute>(b: &BuffConfig) -> Box<dyn Buff<A>> {
        let skill2 = match *b {
            BuffConfig::VodyanitsaQ { skill2 } => skill2,
            _ => 1,
        };
        Box::new(BuffVodyanitsaQ { skill2 })
    }
}

pub struct BuffVodyanitsaP2;

impl<A: Attribute> Buff<A> for BuffVodyanitsaP2 {
    fn change_attribute(&self, attribute: &mut A) {
        attribute.set_value_by(
            AttributeName::ResMinusAnemo,
            "BUFF: 沃雅妮莎天赋「最后的塑诗者」",
            0.35,
        );
    }
}

impl BuffMeta for BuffVodyanitsaP2 {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::VodyanitsaP2,
        name_locale: locale!(zh_cn: "沃雅妮莎天赋-「最后的塑诗者」", en: "Vodyanitsa Talent - The Final Poet"),
        image: BuffImage::Avatar(CharacterName::Vodyanitsa),
        genre: BuffGenre::Character,
        description: Some(locale!(zh_cn: "沃雅妮莎的流荡风旋相关效果生效期间，降低敌人的风元素抗性35%。", en: "While Vodyanitsa's Stellar Swirl-related effects are active, decreases the opponent's Anemo RES by 35%.")),
        from: BuffFrom::Character(CharacterName::Vodyanitsa),
    };

    fn create<A: Attribute>(_b: &BuffConfig) -> Box<dyn Buff<A>> {
        Box::new(BuffVodyanitsaP2)
    }
}

pub struct BuffVodyanitsaC1 {
    pub hp: f64,
}

impl<A: Attribute> Buff<A> for BuffVodyanitsaC1 {
    fn change_attribute(&self, attribute: &mut A) {
        attribute.set_value_by(
            AttributeName::ATKFixed,
            "BUFF: 沃雅妮莎一命「聚光灯下的水华」",
            self.hp * 0.008,
        );
    }
}

impl BuffMeta for BuffVodyanitsaC1 {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::VodyanitsaC1,
        name_locale: locale!(zh_cn: "沃雅妮莎一命-「聚光灯下的水华」", en: "Vodyanitsa C1 - Spotlight on the Water Lily"),
        image: BuffImage::Avatar(CharacterName::Vodyanitsa),
        genre: BuffGenre::Character,
        description: Some(locale!(zh_cn: "触发「遥久之歌」的治疗效果后，附近队伍中所有角色的攻击力提升，提升值相当于沃雅妮莎生命值上限的0.8%。", en: "After Song of Long Ago's healing effect is triggered, nearby party members gain ATK equal to 0.8% of Vodyanitsa's Max HP.")),
        from: BuffFrom::Character(CharacterName::Vodyanitsa),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "hp",
            title: locale!(zh_cn: "沃雅妮莎生命值上限", en: "Vodyanitsa Max HP"),
            config: ItemConfigType::Float { min: 0.0, max: 100000.0, default: 65000.0 },
        },
    ]);

    fn create<A: Attribute>(b: &BuffConfig) -> Box<dyn Buff<A>> {
        let hp = match *b {
            BuffConfig::VodyanitsaC1 { hp } => hp,
            _ => 30000.0,
        };
        Box::new(BuffVodyanitsaC1 { hp })
    }
}

pub struct BuffVodyanitsaC2 {
    pub stellar_swirl: bool,
}

impl<A: Attribute> Buff<A> for BuffVodyanitsaC2 {
    fn change_attribute(&self, attribute: &mut A) {
        if self.stellar_swirl {
            attribute.set_value_by(AttributeName::CriticalDamageStellarSwirl, "BUFF: 沃雅妮莎二命「黑与白的双音」", 0.60);
        } else {
            attribute.set_value_by(AttributeName::CriticalDamageHydro, "BUFF: 沃雅妮莎二命「黑与白的双音」", 0.50);
            attribute.set_value_by(AttributeName::CriticalDamageCryo, "BUFF: 沃雅妮莎二命「黑与白的双音」", 0.50);
        }
    }
}

impl BuffMeta for BuffVodyanitsaC2 {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::VodyanitsaC2,
        name_locale: locale!(zh_cn: "沃雅妮莎二命-「黑与白的双音」", en: "Vodyanitsa C2 - Duet of Black and White"),
        image: BuffImage::Avatar(CharacterName::Vodyanitsa),
        genre: BuffGenre::Character,
        description: Some(locale!(zh_cn: "提升当前角色的水冰或星扩散暴击伤害。", en: "Increases the current character's Hydro/Cryo or Stellar Swirl CRIT DMG.")),
        from: BuffFrom::Character(CharacterName::Vodyanitsa),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "stellar_swirl",
            title: locale!(zh_cn: "流荡风旋状态", en: "Stellar Swirl State"),
            config: ItemConfigType::Bool { default: false },
        },
    ]);

    fn create<A: Attribute>(b: &BuffConfig) -> Box<dyn Buff<A>> {
        let stellar_swirl = match *b {
            BuffConfig::VodyanitsaC2 { stellar_swirl } => stellar_swirl,
            _ => false,
        };
        Box::new(BuffVodyanitsaC2 { stellar_swirl })
    }
}

pub struct BuffVodyanitsaC6;

impl<A: Attribute> Buff<A> for BuffVodyanitsaC6 {
    fn change_attribute(&self, attribute: &mut A) {
        attribute.set_value_by(AttributeName::BonusHydro, "BUFF: 沃雅妮莎六命「永不落幕的盛歌」", 0.60);
        attribute.set_value_by(AttributeName::BonusCryo, "BUFF: 沃雅妮莎六命「永不落幕的盛歌」", 0.60);
        attribute.set_value_by(AttributeName::ElevateStellarSwirl, "BUFF: 沃雅妮莎六命「永不落幕的盛歌」", 0.30);
    }
}

impl BuffMeta for BuffVodyanitsaC6 {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::VodyanitsaC6,
        name_locale: locale!(zh_cn: "沃雅妮莎六命-「永不落幕的盛歌」", en: "Vodyanitsa C6 - Never-Ending Song"),
        image: BuffImage::Avatar(CharacterName::Vodyanitsa),
        genre: BuffGenre::Character,
        description: Some(locale!(zh_cn: "水元素与冰元素伤害提升60%，星扩散反应伤害擢升30%。", en: "Increases Hydro and Cryo DMG by 60% and elevates Stellar Swirl DMG by 30%.")),
        from: BuffFrom::Character(CharacterName::Vodyanitsa),
    };

    fn create<A: Attribute>(_b: &BuffConfig) -> Box<dyn Buff<A>> {
        Box::new(BuffVodyanitsaC6)
    }
}