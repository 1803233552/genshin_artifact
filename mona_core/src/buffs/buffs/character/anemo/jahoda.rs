use crate::attribute::{Attribute, AttributeName};
use crate::buffs::{Buff, BuffConfig};
use crate::buffs::buff::BuffMeta;
use crate::buffs::buff_meta::{BuffFrom, BuffGenre, BuffImage, BuffMetaData};
use crate::buffs::buff_name::BuffName;
use crate::character::CharacterName;
use crate::common::i18n::locale;
use crate::common::item_config_type::ItemConfig;

pub struct BuffJahodaTalent2;

impl<A: Attribute> Buff<A> for BuffJahodaTalent2 {
    fn change_attribute(&self, attribute: &mut A) {
        attribute.set_value_by(AttributeName::ElementalMastery, "BUFF: 雅珂达-「蜜莓的嘉赏」", 100.0);
    }
}

impl BuffMeta for BuffJahodaTalent2 {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::JahodaTalent2,
        name_locale: locale!(
            zh_cn: "雅珂达-「蜜莓的嘉赏」",
            en: "Jahoda-「Berry's Reward」"
        ),
        image: BuffImage::Avatar(CharacterName::Jahoda),
        genre: BuffGenre::Character,
        description: Some(locale!(
            zh_cn: "雅珂达天赋：蜜莓的嘉赏：提供100点元素精通",
            en: "Jahoda Passive: Berry's Reward: 100 Elemental Mastery"
        )),
        from: BuffFrom::Character(CharacterName::Jahoda),
    };

    fn create<A: Attribute>(_: &BuffConfig) -> Box<dyn Buff<A>> {
        Box::new(BuffJahodaTalent2)
    }
}

pub struct BuffJahodaC6;

impl<A: Attribute> Buff<A> for BuffJahodaC6 {
    fn change_attribute(&self, attribute: &mut A) {
        attribute.set_value_by(AttributeName::CriticalBase, "BUFF: 雅珂达-「最渺小的幸运」", 0.05);
        attribute.set_value_by(AttributeName::CriticalDamageBase, "BUFF: 雅珂达-「最渺小的幸运」", 0.4);
    }
}

impl BuffMeta for BuffJahodaC6 {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::JahodaC6,
        name_locale: locale!(
            zh_cn: "雅珂达-「最渺小的幸运」",
            en: "Jahoda-「Smallest Luck」"
        ),
        image: BuffImage::Avatar(CharacterName::Jahoda),
        genre: BuffGenre::Character,
        description: Some(locale!(
            zh_cn: "雅珂达六命：最渺小的幸运：暴击率提升5%，暴击伤害提升40%",
            en: "Jahoda C6: Smallest Luck: 5% Crit Rate and 40% Crit Damage"
        )),
        from: BuffFrom::Character(CharacterName::Jahoda),
    };

    fn create<A: Attribute>(_: &BuffConfig) -> Box<dyn Buff<A>> {
        Box::new(BuffJahodaC6)
    }
}
