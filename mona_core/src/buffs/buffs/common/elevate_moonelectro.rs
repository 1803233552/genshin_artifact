use crate::attribute::{Attribute, AttributeName};
use crate::buffs::{Buff, BuffConfig};
use crate::buffs::buff::BuffMeta;
use crate::buffs::buff_meta::{BuffFrom, BuffGenre, BuffImage, BuffMetaData};
use crate::buffs::buff_name::BuffName;
use crate::common::item_config_type::ItemConfig;

pub struct BuffElevateMoonelectro {
    pub value: f64
}

impl<A: Attribute> Buff<A> for BuffElevateMoonelectro {
    fn change_attribute(&self, attribute: &mut A) {
        attribute.set_value_by(AttributeName::ElevateMoonelectro, "BUFF: 月感电反应伤害擢升", self.value);
    }
}

impl BuffMeta for BuffElevateMoonelectro {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::ElevateMoonelectro,
        name_locale: crate::common::i18n::locale!(
            zh_cn: "月感电反应伤害擢升",
            en: "Moonelectro Reaction DMG Elevation",
        ),
        image: BuffImage::Misc("sword"),
        genre: BuffGenre::Common,
        description: Some(crate::common::i18n::locale!(
            zh_cn: "月感电反应伤害擢升为独立乘区，作用于抗性计算和暴击之后。",
            en: "Moonelectro Reaction DMG Elevation is an independent multiplier applied after resistance and critical calculation.",
        )),
        from: BuffFrom::Common,
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig::BUFFV1P
    ]);

    fn create<A: Attribute>(b: &BuffConfig) -> Box<dyn Buff<A>> {
        let value = match *b {
            BuffConfig::ElevateMoonelectro { p } => p / 100.0,
            _ => 0.0
        };

        Box::new(BuffElevateMoonelectro {
            value
        })
    }
}
