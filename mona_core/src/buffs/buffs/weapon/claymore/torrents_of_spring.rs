use crate::attribute::{Attribute, AttributeName};
use crate::buffs::{Buff, BuffConfig};
use crate::buffs::buff::BuffMeta;
use crate::buffs::buff_meta::{BuffFrom, BuffGenre, BuffImage, BuffMetaData};
use crate::buffs::buff_name::BuffName;
use crate::common::i18n::locale;
use crate::common::item_config_type::{ItemConfig, ItemConfigType};
use crate::weapon::WeaponName;

pub struct BuffTorrentsOfSpring {
    pub refine: usize,
    pub active: bool,
    pub enhanced: bool,
}

impl<A: Attribute> Buff<A> for BuffTorrentsOfSpring {
    fn change_attribute(&self, attribute: &mut A) {
        let refine = self.refine.clamp(1, 5) as f64;
        let bonus = 0.20 + 0.05 * (refine - 1.0);
        if self.active {
            attribute.set_value_by(AttributeName::EnhanceStellarConduct, "BUFF: 春潮-侍者的律准", bonus);
        }
        if self.enhanced {
            attribute.set_value_by(AttributeName::EnhanceStellarConduct, "BUFF: 春潮-加强的侍者的律准", bonus);
        }
    }
}

impl BuffMeta for BuffTorrentsOfSpring {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::TorrentsOfSpring,
        name_locale: locale!(zh_cn: "春潮·侍者的律准", en: "Torrents of Spring - Attendant's Measure"),
        image: BuffImage::Weapon(WeaponName::TorrentsOfSpring),
        genre: BuffGenre::Weapon,
        description: Some(locale!(
            zh_cn: "队伍中当前场上角色造成的星超导反应伤害提升20%/25%/30%/35%/40%；触发强化后额外提升20%/25%/30%/35%/40%。",
            en: "The active party member's Stellar-Conduct reaction DMG is increased by 20%/25%/30%/35%/40%; after enhancement, an additional 20%/25%/30%/35%/40% is granted."
        )),
        from: BuffFrom::Weapon(WeaponName::TorrentsOfSpring),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig::REFINE,
        ItemConfig {
            name: "active",
            title: locale!(zh_cn: "「侍者的律准」", en: "Attendant's Measure"),
            config: ItemConfigType::Bool { default: true },
        },
        ItemConfig {
            name: "enhanced",
            title: locale!(zh_cn: "强化效果", en: "Enhanced Effect"),
            config: ItemConfigType::Bool { default: true },
        },
    ]);

    fn create<A: Attribute>(config: &BuffConfig) -> Box<dyn Buff<A>> {
        let (refine, active, enhanced) = match *config {
            BuffConfig::TorrentsOfSpring { refine, active, enhanced } => (refine, active, enhanced),
            _ => (1, true, true),
        };
        Box::new(BuffTorrentsOfSpring { refine, active, enhanced })
    }
}
