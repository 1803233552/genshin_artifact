use crate::attribute::{Attribute, AttributeName};
use crate::buffs::{Buff, BuffConfig};
use crate::buffs::buff::BuffMeta;
use crate::buffs::buff_meta::{BuffFrom, BuffGenre, BuffImage, BuffMetaData};
use crate::buffs::buff_name::BuffName;
use crate::character::CharacterName;
use crate::common::i18n::locale;
use crate::common::item_config_type::{ItemConfig, ItemConfigType};

pub struct BuffEmilieC2 {
    pub rate: f64,
}

impl<A: Attribute> Buff<A> for BuffEmilieC2 {
    fn change_attribute(&self, attribute: &mut A) {
        attribute.set_value_by(AttributeName::ResMinusDendro, "艾梅莉埃-「湖光顶调」", 0.3 * self.rate);
    }
}

impl BuffMeta for BuffEmilieC2 {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::EmilieC2,
        name_locale: locale!(
            zh_cn: "艾梅莉埃-「湖光顶调」",
            en: "Emilie-Top Note of Lake Light"
        ),
        image: BuffImage::Avatar(CharacterName::Emilie),
        genre: BuffGenre::Character,
        description: Some(locale!(
            zh_cn: "撷萃调香、香氛演绎或突破天赋「余薰」的清露香氛（需解锁该突破天赋）命中敌人时，该敌人的草元素抗性降低30%，持续10秒。",
            en: "When Fragrance Extraction, Aromatic Explication, or the Cleardew Cologne from the Passive Talent \"Lingering Fragrance\" (must be unlocked) hits an opponent, that opponent's Dendro RES is decreased by 30% for 10s."
        )),
        from: BuffFrom::Character(CharacterName::Emilie),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "rate",
            title: locale!(
                zh_cn: "比例",
                en: "Rate"
            ),
            config: ItemConfigType::Float { min: 0.0, max: 1.0, default: 1.0 }
        }
    ]);

    fn create<A: Attribute>(b: &BuffConfig) -> Box<dyn Buff<A>> {
        let rate = match *b {
            BuffConfig::EmilieC2 { rate } => rate,
            _ => 0.0
        };
        Box::new(BuffEmilieC2 {
            rate
        })
    }
}
