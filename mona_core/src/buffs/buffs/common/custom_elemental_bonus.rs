use crate::attribute::{Attribute, AttributeName};
use crate::buffs::{Buff, BuffConfig};
use crate::buffs::buff::BuffMeta;
use crate::buffs::buff_meta::{BuffFrom, BuffGenre, BuffImage, BuffMetaData};
use crate::buffs::buff_name::BuffName;
use crate::common::{Element};
use crate::common::item_config_type::{ItemConfig, ItemConfigType};

pub struct BuffCustomElementalBonus {
    pub element: Element,
    pub value: f64,
}

impl<A: Attribute> Buff<A> for BuffCustomElementalBonus {
    fn change_attribute(&self, attribute: &mut A) {
        let name = match self.element {
            Element::Pyro => AttributeName::BonusPyro,
            Element::Electro => AttributeName::BonusElectro,
            Element::Hydro => AttributeName::BonusHydro,
            Element::Cryo => AttributeName::BonusCryo,
            Element::Anemo => AttributeName::BonusAnemo,
            Element::Geo => AttributeName::BonusGeo,
            Element::Dendro => AttributeName::BonusDendro,
            Element::Physical => AttributeName::BonusPhysical,
        };
        attribute.set_value_by(name, "BUFF: 元素伤害加成", self.value);
    }
}

impl BuffMeta for BuffCustomElementalBonus {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::CustomElementalBonus,
        name_locale: crate::common::i18n::locale!(
            zh_cn: "元素伤害加成",
            en: "Elemental DMG Bonus",
        ),
        image: BuffImage::Misc("sword"),
        genre: BuffGenre::Common,
        description: None,
        from: BuffFrom::Common,
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "element",
            title: crate::common::i18n::locale!(
                zh_cn: "元素",
                en: "Element",
            ),
            config: ItemConfigType::Element8 { default: Element::Pyro },
        },
        ItemConfig::BUFFV1P
    ]);

    fn create<A: Attribute>(b: &BuffConfig) -> Box<dyn Buff<A>> {
        let (element, value) = match *b {
            BuffConfig::CustomElementalBonus { element, p } => (element, p / 100.0),
            _ => (Element::Pyro, 0.0)
        };

        Box::new(BuffCustomElementalBonus {
            element,
            value
        })
    }
}
