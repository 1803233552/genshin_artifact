use crate::attribute::{Attribute, AttributeName};
use crate::buffs::{Buff, BuffConfig};
use crate::buffs::buff::BuffMeta;
use crate::buffs::buff_meta::{BuffFrom, BuffGenre, BuffImage, BuffMetaData};
use crate::buffs::buff_name::BuffName;
use crate::common::item_config_type::ItemConfig;
use crate::enemies::Enemy;

pub struct BuffIndependentDamageMultiplier {
    pub value: f64,
}

impl<A: Attribute> Buff<A> for BuffIndependentDamageMultiplier {
    fn change_attribute(&self, attribute: &mut A) {
        attribute.set_value_by(AttributeName::IndependentDamageMultiplier, "BUFF: 造成原本伤害%", self.value);
    }
}

impl BuffMeta for BuffIndependentDamageMultiplier {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::IndependentDamageMultiplier,
        name_locale: crate::common::i18n::locale!(
            zh_cn: "造成原本伤害%",
            en: "Damage Multiplier %",
        ),
        image: BuffImage::Misc("sword"),
        genre: BuffGenre::Common,
        description: Some(crate::common::i18n::locale!(
            zh_cn: "造成原本xx%的伤害。例如输入150表示造成原本150%的伤害（即对 属性×倍率 部分乘算 1.5）。",
            en: "Deal xx% of original DMG. e.g. 150 means deal 150% of original DMG (multiplies Stat × Ratio by 1.5).",
        )),
        from: BuffFrom::Common,
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig::BUFFV1P
    ]);

    fn create<A: Attribute>(b: &BuffConfig) -> Box<dyn Buff<A>> {
        let value = match *b {
            BuffConfig::IndependentDamageMultiplier { p } => (p - 100.0) / 100.0,
            _ => 0.0
        };

        Box::new(BuffIndependentDamageMultiplier {
            value
        })
    }
}
