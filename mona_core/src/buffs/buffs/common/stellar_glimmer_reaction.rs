use crate::attribute::{Attribute, AttributeName};
use crate::buffs::buff::BuffMeta;
use crate::buffs::buff_meta::{BuffFrom, BuffGenre, BuffImage, BuffMetaData};
use crate::buffs::buff_name::BuffName;
use crate::buffs::{Buff, BuffConfig};
use crate::common::i18n::locale;
use crate::common::item_config_type::ItemConfig;

pub struct BuffEnhanceStellarGlimmerReaction {
    pub value: f64,
}

impl<A: Attribute> Buff<A> for BuffEnhanceStellarGlimmerReaction {
    fn change_attribute(&self, attribute: &mut A) {
        attribute.set_value_by(
            AttributeName::EnhanceStellarGlimmerReaction,
            "BUFF: 星烁反应伤害加成",
            self.value,
        );
    }
}

impl BuffMeta for BuffEnhanceStellarGlimmerReaction {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::EnhanceStellarGlimmerReaction,
        name_locale: locale!(zh_cn: "星烁反应伤害加成", en: "Stellar Glimmer Reaction DMG Bonus"),
        image: BuffImage::Misc("sword"),
        genre: BuffGenre::Common,
        description: Some(locale!(zh_cn: "提高星超导和星扩散反应伤害加成。", en: "Increases Stellar Conduct and Stellar Swirl reaction DMG bonus.")),
        from: BuffFrom::Common,
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[ItemConfig::BUFFV1P]);

    fn create<A: Attribute>(b: &BuffConfig) -> Box<dyn Buff<A>> {
        let value = match *b {
            BuffConfig::EnhanceStellarGlimmerReaction { p } => p / 100.0,
            _ => 0.0,
        };
        Box::new(Self { value })
    }
}

pub struct BuffElevateStellarGlimmerReaction {
    pub value: f64,
}

impl<A: Attribute> Buff<A> for BuffElevateStellarGlimmerReaction {
    fn change_attribute(&self, attribute: &mut A) {
        attribute.set_value_by(
            AttributeName::ElevateStellarGlimmerReaction,
            "BUFF: 星烁反应擢升",
            self.value,
        );
    }
}

impl BuffMeta for BuffElevateStellarGlimmerReaction {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::ElevateStellarGlimmerReaction,
        name_locale: locale!(zh_cn: "星烁反应擢升", en: "Stellar Glimmer Reaction Elevation"),
        image: BuffImage::Misc("sword"),
        genre: BuffGenre::Common,
        description: Some(locale!(zh_cn: "提升星烁反应最终伤害。", en: "Elevates the final damage of Stellar Glimmer reactions.")),
        from: BuffFrom::Common,
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[ItemConfig::BUFFV1P]);

    fn create<A: Attribute>(b: &BuffConfig) -> Box<dyn Buff<A>> {
        let value = match *b {
            BuffConfig::ElevateStellarGlimmerReaction { p } => p / 100.0,
            _ => 0.0,
        };
        Box::new(Self { value })
    }
}