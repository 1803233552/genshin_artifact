use crate::attribute::{Attribute, AttributeName};
use crate::buffs::{Buff, BuffConfig};
use crate::buffs::buff::BuffMeta;
use crate::buffs::buff_meta::{BuffFrom, BuffGenre, BuffImage, BuffMetaData};
use crate::buffs::buff_name::BuffName;
use crate::character::CharacterName;
use crate::common::item_config_type::{ItemConfig, ItemConfigType};
use crate::common::i18n::locale;

pub struct BuffIfaTalent2 {
    pub rescue_essentials: f64,
}

impl<A: Attribute> Buff<A> for BuffIfaTalent2 {
    fn change_attribute(&self, attribute: &mut A) {
        if self.rescue_essentials > 0.0 {
            attribute.set_value_by(AttributeName::EnhanceSwirlBase, "BUFF: 伊法「救援要义」", self.rescue_essentials * 0.015);
            attribute.set_value_by(AttributeName::EnhanceElectroCharged, "BUFF: 伊法「救援要义」", self.rescue_essentials * 0.015);
            attribute.set_value_by(AttributeName::EnhanceMoonelectro, "BUFF: 伊法「救援要义」", self.rescue_essentials * 0.002);
            attribute.set_value_by(AttributeName::EnhanceStellarSwirl, "BUFF: 伊法「救援要义」", self.rescue_essentials * 0.002);
        }
    }
}

impl BuffMeta for BuffIfaTalent2 {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::IfaTalent2,
        name_locale: locale!(
            zh_cn: "伊法-「救援要义」",
            en: "Ifa-「Rescue Essentials」",
        ),
        image: BuffImage::Avatar(CharacterName::Ifa),
        genre: BuffGenre::Character,
        description: Some(locale!(
            zh_cn: "基于伊法持有的救援要义，每1点救援要义会使队伍中附近的角色触发的扩散反应与感电反应造成的伤害提升1.5%，月感电与星扩散反应造成的伤害提升0.2%。",
            en: "Each point of Rescue Essentials increases the Swirl and Electro-Charged DMG of nearby party members by 1.5%, and Lunar-Charged and Stellar Swirl DMG by 0.2%.",
        )),
        from: BuffFrom::Character(CharacterName::Ifa),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "rescue_essentials",
            title: locale!(zh_cn: "救援要义点数", en: "Rescue Essentials Points"),
            config: ItemConfigType::Float { min: 0.0, max: 200.0, default: 0.0 },
        },
    ]);

    fn create<A: Attribute>(b: &BuffConfig) -> Box<dyn Buff<A>> {
        let rescue_essentials = match *b {
            BuffConfig::IfaTalent2 { rescue_essentials } => rescue_essentials,
            _ => 0.0,
        };
        Box::new(BuffIfaTalent2 { rescue_essentials })
    }
}
