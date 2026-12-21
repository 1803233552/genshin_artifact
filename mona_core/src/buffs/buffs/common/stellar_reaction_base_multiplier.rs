use crate::attribute::{Attribute, AttributeName};
use crate::buffs::{Buff, BuffConfig};
use crate::buffs::buff::BuffMeta;
use crate::buffs::buff_meta::{BuffFrom, BuffGenre, BuffImage, BuffMetaData};
use crate::buffs::buff_name::BuffName;
use crate::common::i18n::locale;
use crate::common::item_config_type::ItemConfig;

pub struct BuffStellarConductBaseMultiplier {
    pub value: f64,
}

impl<A: Attribute> Buff<A> for BuffStellarConductBaseMultiplier {
    fn change_attribute(&self, attribute: &mut A) {
        attribute.set_value_by(
            AttributeName::StellarConductBaseMultiplier,
            "BUFF: 星超导基础倍率",
            self.value,
        );
    }
}

impl BuffMeta for BuffStellarConductBaseMultiplier {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::StellarConductBaseMultiplier,
        name_locale: locale!(zh_cn: "星超导基础倍率", en: "Stellar Conduct Base Multiplier"),
        image: BuffImage::Misc("sword"),
        genre: BuffGenre::Common,
        description: Some(locale!(zh_cn: "提高星超导基础倍率，输入0.70表示增加0.70。", en: "Increases Stellar Conduct base multiplier.")),
        from: BuffFrom::Common,
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[ItemConfig::BUFFV1]);

    fn create<A: Attribute>(b: &BuffConfig) -> Box<dyn Buff<A>> {
        let value = match *b {
            BuffConfig::StellarConductBaseMultiplier { value } => value,
            _ => 0.0,
        };
        Box::new(Self { value })
    }
}

pub struct BuffStellarSwirlBaseMultiplier {
    pub value: f64,
}

impl<A: Attribute> Buff<A> for BuffStellarSwirlBaseMultiplier {
    fn change_attribute(&self, attribute: &mut A) {
        attribute.set_value_by(
            AttributeName::StellarSwirlBaseMultiplier,
            "BUFF: 星扩散基础倍率",
            self.value,
        );
    }
}

impl BuffMeta for BuffStellarSwirlBaseMultiplier {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::StellarSwirlBaseMultiplier,
        name_locale: locale!(zh_cn: "星扩散基础倍率", en: "Stellar Swirl Base Multiplier"),
        image: BuffImage::Misc("sword"),
        genre: BuffGenre::Common,
        description: Some(locale!(zh_cn: "提高星扩散基础倍率（直伤星扩散与反应星扩散·风/冰均生效），输入1.00表示增加1.00。", en: "Increases Stellar Swirl base multiplier (applies to direct Stellar Swirl and both Anemo/Cryo reaction Stellar Swirl).")),
        from: BuffFrom::Common,
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[ItemConfig::BUFFV1]);

    fn create<A: Attribute>(b: &BuffConfig) -> Box<dyn Buff<A>> {
        let value = match *b {
            BuffConfig::StellarSwirlBaseMultiplier { value } => value,
            _ => 0.0,
        };
        Box::new(Self { value })
    }
}