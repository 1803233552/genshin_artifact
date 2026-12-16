use crate::attribute::{Attribute, AttributeName};
use crate::buffs::{Buff, BuffConfig};
use crate::buffs::buff::BuffMeta;
use crate::buffs::buff_meta::{BuffFrom, BuffGenre, BuffImage, BuffMetaData};
use crate::buffs::buff_name::BuffName;
use crate::common::i18n::locale;
use crate::common::item_config_type::{ItemConfig, ItemConfigType};
use crate::weapon::WeaponName;

pub struct BuffBreezeborneRefrain {
    pub refine: usize,
    pub active: bool,
}

impl<A: Attribute> Buff<A> for BuffBreezeborneRefrain {
    fn change_attribute(&self, attribute: &mut A) {
        if self.active {
            let refine = self.refine.clamp(1, 5) as f64;
            attribute.set_value_by(
                AttributeName::EnhanceStellarGlimmerReaction,
                "BUFF: 柔风游弦",
                0.18 + 0.06 * refine,
            );
        }
    }
}

impl BuffMeta for BuffBreezeborneRefrain {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::BreezeborneRefrain,
        name_locale: locale!(zh_cn: "柔风游弦·蛇信的死毒", en: "Breezeborne Refrain - Death Poison"),
        image: BuffImage::Weapon(WeaponName::BreezeborneRefrain),
        genre: BuffGenre::Weapon,
        description: Some(locale!(
            zh_cn: "「蛇信的死毒」：队伍中附近的所有角色造成的星烁反应伤害提升24%/30%/36%/42%/48%。",
            en: "Death Poison: Nearby party members' Stellar Glimmer DMG is increased by 24%/30%/36%/42%/48%."
        )),
        from: BuffFrom::Weapon(WeaponName::BreezeborneRefrain),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig::REFINE,
        ItemConfig {
            name: "active",
            title: locale!(zh_cn: "「蛇信的死毒」", en: "Death Poison"),
            config: ItemConfigType::Bool { default: true },
        },
    ]);

    fn create<A: Attribute>(config: &BuffConfig) -> Box<dyn Buff<A>> {
        let (refine, active) = match *config {
            BuffConfig::BreezeborneRefrain { refine, active } => (refine, active),
            _ => (1, true),
        };
        Box::new(BuffBreezeborneRefrain { refine, active })
    }
}