use crate::attribute::{Attribute, AttributeName};
use crate::buffs::{Buff, BuffConfig};
use crate::buffs::buff::BuffMeta;
use crate::buffs::buff_meta::{BuffFrom, BuffGenre, BuffImage, BuffMetaData};
use crate::buffs::buff_name::BuffName;
use crate::character::CharacterName;
use crate::common::i18n::locale;
use crate::common::item_config_type::{ItemConfig, ItemConfigType};

pub struct BuffZibaiTalent1 {
    pub def: f64,
}

impl<A: Attribute> Buff<A> for BuffZibaiTalent1 {
    fn change_attribute(&self, attribute: &mut A) {
        let value = (self.def / 100.0 * 0.007).min(0.14);
        attribute.set_value_by(AttributeName::EnhanceMoonCrystallizeBase, "兹白-「月兆祝赐·浮明若流」", value);
    }
}

impl BuffMeta for BuffZibaiTalent1 {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::ZibaiTalent1,
        name_locale: locale!(
            zh_cn: "兹白-「月兆祝赐·浮明若流」",
            en: "Zibai-「Lunar Benediction: Floating Brilliance」"
        ),
        image: BuffImage::Avatar(CharacterName::Zibai),
        genre: BuffGenre::Character,
        description: Some(locale!(
            zh_cn: "每100点防御力都将提升0.7%月结晶反应的基础伤害，至多通过这种方式提升14%伤害。",
            en: "Every 100 points of DEF will increase the base DMG of Moon Crystallization reactions by 0.7%. A maximum increase of 14% DMG can be gained this way."
        )),
        from: BuffFrom::Character(CharacterName::Zibai),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "def",
            title: locale!(zh_cn: "兹白的防御力", en: "Zibai's DEF"),
            config: ItemConfigType::Float { default: 2000.0, min: 0.0, max: 2000.0 }
        }
    ]);

    fn create<A: Attribute>(b: &BuffConfig) -> Box<dyn Buff<A>> {
        let def = match *b {
            BuffConfig::ZibaiTalent1 { def } => def,
            _ => 0.0
        };
        Box::new(BuffZibaiTalent1 { def })
    }
}

pub struct BuffZibaiC2;

impl<A: Attribute> Buff<A> for BuffZibaiC2 {
    fn change_attribute(&self, attribute: &mut A) {
        attribute.set_value_by(AttributeName::EnhanceMoonCrystallize, "兹白-「化于生而死于尸」", 0.3);
    }
}

impl BuffMeta for BuffZibaiC2 {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::ZibaiC2,
        name_locale: locale!(
            zh_cn: "兹白-「化于生而死于尸」",
            en: "Zibai-「Born from the Living and Dying as a Corpse」"
        ),
        image: BuffImage::Avatar(CharacterName::Zibai),
        genre: BuffGenre::Character,
        description: Some(locale!(
            zh_cn: "处于「月转时隙」模式下时，提升队伍中角色月结晶反应伤害30%。",
            en: "When in the Lunar Cycle state, increases the Moon Crystallization Reaction DMG of party members by 30%."
        )),
        from: BuffFrom::Character(CharacterName::Zibai),
    };

    fn create<A: Attribute>(_b: &BuffConfig) -> Box<dyn Buff<A>> {
        Box::new(BuffZibaiC2)
    }
}
