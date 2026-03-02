use crate::attribute::{Attribute, AttributeName};
use crate::buffs::{Buff, BuffConfig};
use crate::buffs::buff::BuffMeta;
use crate::buffs::buff_meta::{BuffFrom, BuffGenre, BuffImage, BuffMetaData};
use crate::buffs::buff_name::BuffName;
use crate::common::i18n::locale;
use crate::common::item_config_type::{ItemConfig, ItemConfigType};

pub struct BuffMavuikaTalent2 {
    pub fighting_spirit: f64,
    pub c4_enabled: bool,
}

impl<A: Attribute> Buff<A> for BuffMavuikaTalent2 {
    fn change_attribute(&self, attribute: &mut A) {
        let bonus = (0.002 * self.fighting_spirit).min(0.4);
        attribute.set_value_by(AttributeName::BonusBase, "天赋「基扬戈兹」", bonus);

        if self.c4_enabled {
            attribute.set_value_by(AttributeName::BonusBase, "C4「「领袖」的觉悟」", 0.1);
        }
    }
}

impl BuffMeta for BuffMavuikaTalent2 {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::MavuikaTalent2,
        name_locale: locale!(
            zh_cn: "玛薇卡-「基扬戈兹」",
            en: "Mavuika: Giyangozi"
        ),
        image: BuffImage::Avatar(crate::character::CharacterName::Mavuika),
        genre: BuffGenre::Character,
        description: Some(locale!(
            zh_cn: "依据战意的数额，使队伍中自己的当前场上角色获得全伤害加成。每点战意提供0.2%加成，至多40%。四层命之座还额外提供10%全伤害加成。",
            en: "Increases the active character's DMG based on Fighting Spirit. Every point of Fighting Spirit grants a 0.2% DMG Bonus, up to 40%. C4 provides an additional 10% DMG Bonus."
        )),
        from: BuffFrom::Character(crate::character::CharacterName::Mavuika),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "fighting_spirit",
            title: locale!(
                zh_cn: "战意",
                en: "Fighting Spirit"
            ),
            config: ItemConfigType::Float { min: 0.0, max: 200.0, default: 200.0 }
        },
        ItemConfig {
            name: "c4_enabled",
            title: locale!(
                zh_cn: "C4「「领袖」的觉悟」",
                en: "C4: The Leader's Conviction"
            ),
            config: ItemConfigType::Bool { default: false }
        }
    ]);

    fn create<A: Attribute>(config: &BuffConfig) -> Box<dyn Buff<A>> {
        match *config {
            BuffConfig::MavuikaTalent2 { fighting_spirit, c4_enabled } => Box::new(BuffMavuikaTalent2 { fighting_spirit, c4_enabled }),
            _ => Box::new(BuffMavuikaTalent2 { fighting_spirit: 0.0, c4_enabled: false })
        }
    }
}

pub struct BuffMavuikaC6;

impl<A: Attribute> Buff<A> for BuffMavuikaC6 {
    fn change_attribute(&self, attribute: &mut A) {
        attribute.set_value_by(AttributeName::DefMinus, "BUFF: 玛薇卡-「焚曜之环·灼象」", 0.2);
    }
}

impl BuffMeta for BuffMavuikaC6 {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::MavuikaC6,
        name_locale: locale!(
            zh_cn: "玛薇卡-「焚曜之环·灼象」",
            en: "Mavuika: Rings of Scorching"
        ),
        image: BuffImage::Avatar(crate::character::CharacterName::Mavuika),
        genre: BuffGenre::Character,
        description: Some(locale!(
            zh_cn: "玛薇卡命座6：处于「焚曜之环」状态下时，使附近的敌人的防御力降低20%。",
            en: "Mavuika C6: While in the 'Rings of Scorching' state, nearby opponents' DEF is decreased by 20%."
        )),
        from: BuffFrom::Character(crate::character::CharacterName::Mavuika),
    };

    fn create<A: Attribute>(_config: &BuffConfig) -> Box<dyn Buff<A>> {
        Box::new(BuffMavuikaC6)
    }
}
