use crate::attribute::{Attribute, AttributeName};
use crate::buffs::{Buff, BuffConfig};
use crate::buffs::buff::BuffMeta;
use crate::buffs::buff_meta::{BuffFrom, BuffGenre, BuffImage, BuffMetaData};
use crate::buffs::buff_name::BuffName;
use crate::character::CharacterName;

pub struct BuffBeidouC6;

impl<A: Attribute> Buff<A> for BuffBeidouC6 {
    fn change_attribute(&self, attribute: &mut A) {
        attribute.set_value_by(AttributeName::ResMinusElectro, "BUFF：北斗命座「北斗祓幽孽」", 0.15);
    }
}

impl BuffMeta for BuffBeidouC6 {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::BeidouC6,
        name_locale: crate::common::i18n::locale!(
            zh_cn: "北斗-「北斗祓幽孽」",
            en: "Beidou-「Bane of Evil」",
        ),
        image: BuffImage::Avatar(CharacterName::Beidou),
        genre: BuffGenre::Character,
        description: Some(crate::common::i18n::locale!(
            zh_cn: "北斗命座6：斫雷持续期间，周围敌人的雷元素抗性降低15%。",
            en: "Beidou C6: 斫雷持续期间，周围敌人的雷元素抗性降低15%。",
        )),
        from: BuffFrom::Character(CharacterName::Beidou),
    };

    fn create<A: Attribute>(_b: &BuffConfig) -> Box<dyn Buff<A>> {
        Box::new(BuffBeidouC6)
    }
}

pub struct BuffBeidouC6StellarConduct;

impl<A: Attribute> Buff<A> for BuffBeidouC6StellarConduct {
    fn change_attribute(&self, attribute: &mut A) {
        attribute.set_value_by(AttributeName::ResMinusCryo, "BUFF：北斗命座「辛映·星超导」", 0.15);
        attribute.set_value_by(AttributeName::ElementalMastery, "BUFF：北斗命座「辛映·星超导」", 200.0);
    }
}

impl BuffMeta for BuffBeidouC6StellarConduct {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::BeidouC6StellarConduct,
        name_locale: crate::common::i18n::locale!(
            zh_cn: "北斗-「辛映·星超导」",
            en: "Beidou - Stellar Conduct",
        ),
        image: BuffImage::Avatar(CharacterName::Beidou),
        genre: BuffGenre::Character,
        description: Some(crate::common::i18n::locale!(
            zh_cn: "北斗命座6（辛映·星超导）：斫雷持续期间，附近敌人的冰元素抗性降低15%，且当前场上角色元素精通提升200点。",
            en: "Beidou C6 (Stellar Conduct): During Stormbreaker, nearby enemies' Cryo RES -15% and active character gains 200 Elemental Mastery.",
        )),
        from: BuffFrom::Character(CharacterName::Beidou),
    };

    fn create<A: Attribute>(_b: &BuffConfig) -> Box<dyn Buff<A>> {
        Box::new(BuffBeidouC6StellarConduct)
    }
}
