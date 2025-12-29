use crate::attribute::{Attribute, AttributeName, AttributeCommon};
use crate::buffs::{Buff};
use crate::buffs::buff::BuffMeta;
use crate::buffs::buff_meta::{BuffFrom, BuffGenre, BuffImage, BuffMetaData};
use crate::buffs::buff_name::BuffName;
use crate::character::CharacterName;
use crate::common::item_config_type::{ItemConfig, ItemConfigType};

pub struct BuffFlinsTalent1 {
    pub atk: f64,
}

impl<A: Attribute> Buff<A> for BuffFlinsTalent1 {
    fn change_attribute(&self, attribute: &mut A) {
        // 使用传入的菲林斯攻击力计算 bonus：每100点攻击力提升0.7%，至多14%
        let bonus = (self.atk / 100.0 * 0.007).min(0.14);
        attribute.set_value_by(AttributeName::EnhanceMoonelectroBase, "月兆祝赐·旧世潜藏", bonus);
    }
}

impl BuffMeta for BuffFlinsTalent1 {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::FlinsTalent1,
        name_locale: crate::common::i18n::locale!(
            zh_cn: "菲林斯-「月兆祝赐·旧世潜藏」",
            en: "Flins - Moonsign Benediction: Hidden of the Old World",
        ),
        image: BuffImage::Avatar(CharacterName::Flins),
        genre: BuffGenre::Character,
        description: Some(crate::common::i18n::locale!(
            zh_cn: "菲林斯天赋1：月兆祝赐·旧世潜藏\n\n基于菲林斯的攻击力，提升月感电基础伤害：每100点攻击力提升0.7%，至多提升14%。",
            en: "Flins Talent 1: Moonsign Benediction - Based on Flins' ATK, increases Moon Electro base DMG: +0.7% per 100 ATK, up to 14%. Implemented as a dynamic edge from ATK to EnhanceMoonelectroBase.",
        )),
        from: BuffFrom::Character(CharacterName::Flins),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "atk",
            title: crate::common::i18n::locale!(zh_cn: "菲林斯攻击力", en: "Flins' ATK"),
            config: ItemConfigType::Float { min: 0.0, max: 5000.0, default: 2000.0 },
        }
    ]);

    fn create<A: Attribute>(b: &crate::buffs::BuffConfig) -> Box<dyn Buff<A>> {
        let atk = match *b {
            crate::buffs::BuffConfig::FlinsTalent1 { atk } => atk,
            _ => 1000.0,
        };

        Box::new(BuffFlinsTalent1 { atk })
    }
}

pub struct BuffFlinsC6;

impl<A: Attribute> Buff<A> for BuffFlinsC6 {
    fn change_attribute(&self, attribute: &mut A) {
        // 六命满辉：队伍中附近的所有角色造成的月感电反应伤害擢升10%
        attribute.set_value_by(AttributeName::ElevateMoonelectro, "歌与亡者之舞·满辉", 0.10);
    }
}

impl BuffMeta for BuffFlinsC6 {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::FlinsC6,
        name_locale: crate::common::i18n::locale!(
            zh_cn: "菲林斯-「歌与亡者之舞」",
            en: "Flins - Dance with the Departed",
        ),
        image: BuffImage::Avatar(CharacterName::Flins),
        genre: BuffGenre::Character,
        description: Some(crate::common::i18n::locale!(
            zh_cn: "菲林斯六命：歌与亡者之舞\n\n月兆·满辉：队伍中附近的所有角色造成的月感电反应伤害擢升10%。",
            en: "Flins C6: Dance with the Departed\n\nFull Moon Radiance: Nearby party members' Moonelectro reaction DMG elevation +10%.",
        )),
        from: BuffFrom::Character(CharacterName::Flins),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = None;

    fn create<A: Attribute>(_b: &crate::buffs::BuffConfig) -> Box<dyn Buff<A>> {
        Box::new(BuffFlinsC6)
    }
}
