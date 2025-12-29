use crate::attribute::{Attribute, AttributeName};
use crate::buffs::{Buff, BuffConfig};
use crate::buffs::buff::BuffMeta;
use crate::buffs::buff_meta::{BuffFrom, BuffGenre, BuffImage, BuffMetaData};
use crate::buffs::buff_name::BuffName;
use crate::character::CharacterName;
use crate::common::item_config_type::{ItemConfig, ItemConfigType};

pub struct BuffNeferTalent1 {
    pub em: f64,
}

impl<A: Attribute> Buff<A> for BuffNeferTalent1 {
    fn change_attribute(&self, attribute: &mut A) {
        // 每点元素精通提升0.0175%月绽放基础伤害，至多14%
        let bonus = (self.em * 0.000175).min(0.14);
        attribute.set_value_by(AttributeName::EnhanceMoonbloomBase, "月兆祝赐·廊下暮影", bonus);
    }
}

impl BuffMeta for BuffNeferTalent1 {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::NeferTalent1,
        name_locale: crate::common::i18n::locale!(
            zh_cn: "奈芙尔-「月兆祝赐·廊下暮影」",
            en: "Nefer-「Moonsign Benediction: Twilight Corridor」",
        ),
        image: BuffImage::Avatar(CharacterName::Nefer),
        genre: BuffGenre::Character,
        description: Some(crate::common::i18n::locale!(
            zh_cn: "奈芙尔天赋1：月兆祝赐·廊下暮影\n\n队伍中的角色触发绽放反应时，将转为触发月绽放反应，且基于奈芙尔的元素精通，提升队伍中角色造成的月绽放反应的基础伤害：每点元素精通都将提升0.0175%月绽放反应的基础伤害，至多通过这种方式提升14%伤害。",
            en: "Nefer Talent 1: Moonsign Benediction: Twilight Corridor\n\nWhen party members trigger Bloom reactions, they will instead trigger Moonbloom reactions. Based on Nefer's Elemental Mastery, increases the base DMG of Moonbloom reactions dealt by party members: each point of EM increases Moonbloom base DMG by 0.0175%, up to a maximum of 14%.",
        )),
        from: BuffFrom::Character(CharacterName::Nefer),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "em",
            title: crate::common::i18n::locale!(
                zh_cn: "奈芙尔元素精通",
                en: "Nefer's Elemental Mastery",
            ),
            config: ItemConfigType::Float { min: 0.0, max: 2000.0, default: 800.0 },
        }
    ]);

    fn create<A: Attribute>(b: &BuffConfig) -> Box<dyn Buff<A>> {
        let em = match *b {
            BuffConfig::NeferTalent1 { em } => em,
            _ => 800.0
        };

        Box::new(BuffNeferTalent1 { em })
    }
}
