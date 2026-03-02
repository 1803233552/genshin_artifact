use crate::attribute::{Attribute, AttributeName};
use crate::buffs::{Buff, BuffConfig};
use crate::buffs::buff::BuffMeta;
use crate::buffs::buff_meta::{BuffFrom, BuffGenre, BuffImage, BuffMetaData};
use crate::buffs::buff_name::BuffName;
use crate::common::item_config_type::ItemConfig;
use crate::enemies::Enemy;

pub struct BuffMoonReactionDamageMultiplier {
    pub value: f64,
}

impl<A: Attribute> Buff<A> for BuffMoonReactionDamageMultiplier {
    fn change_attribute(&self, attribute: &mut A) {
        attribute.set_value_by(AttributeName::MoonReactionDamageMultiplier, "BUFF: 月曜反应-造成原本伤害%", self.value);
    }
}

impl BuffMeta for BuffMoonReactionDamageMultiplier {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::MoonReactionDamageMultiplier,
        name_locale: crate::common::i18n::locale!(
            zh_cn: "月曜反应-造成原本伤害%",
            en: "Moon Reaction - Damage Multiplier %",
        ),
        image: BuffImage::Misc("sword"),
        genre: BuffGenre::Common,
        description: Some(crate::common::i18n::locale!(
            zh_cn: "月曜反应造成原本xx%的伤害。例如输入150表示造成原本150%的伤害。作用于月感电、月结晶、直伤月感电、直伤月结晶、直伤月绽放。",
            en: "Moon Reaction deals xx% of original DMG. e.g. 150 means deal 150% of original DMG. Applies to Moonelectro, Moon Crystallize, Direct Moonelectro, Direct Moon Crystallize, Direct Moonbloom.",
        )),
        from: BuffFrom::Common,
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig::BUFFV1P
    ]);

    fn create<A: Attribute>(b: &BuffConfig) -> Box<dyn Buff<A>> {
        let value = match *b {
            BuffConfig::MoonReactionDamageMultiplier { p } => (p - 100.0) / 100.0,
            _ => 0.0
        };

        Box::new(BuffMoonReactionDamageMultiplier {
            value
        })
    }
}
