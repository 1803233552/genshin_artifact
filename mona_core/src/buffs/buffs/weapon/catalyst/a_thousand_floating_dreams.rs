use crate::attribute::{Attribute, AttributeName};
use crate::buffs::{Buff, BuffConfig};
use crate::buffs::buff::BuffMeta;
use crate::buffs::buff_meta::{BuffFrom, BuffGenre, BuffImage, BuffMetaData};
use crate::buffs::buff_name::BuffName;
use crate::common::i18n::locale;
use crate::common::item_config_type::ItemConfig;
use crate::weapon::WeaponName;

pub struct BuffAThousandFloatingDreams {
    pub refine: usize,
}

impl<A: Attribute> Buff<A> for BuffAThousandFloatingDreams {
    fn change_attribute(&self, attribute: &mut A) {
        let refine = self.refine as f64;
        let extra_em = refine * 2.0 + 38.0;

        attribute.set_value_by(AttributeName::ElementalMastery, "BUFF: 千夜浮梦", extra_em);
    }
}

impl BuffMeta for BuffAThousandFloatingDreams {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::AThousandFloatingDreams,
        name_locale: locale!(
            zh_cn: "千夜浮梦-「万夜协同」",
            en: "A Thousand Floating Dreams - Thousand Nights' Dawnsong",
        ),
        image: BuffImage::Weapon(WeaponName::AThousandFloatingDreams),
        genre: BuffGenre::Weapon,
        description: Some(locale!(
            zh_cn: "队伍中装备者以外的附近角色的元素精通提升40/42/44/46/48点，多件同名武器产生的此效果可以叠加。",
            en: "Nearby party members other than the equipping character gain 40/42/44/46/48 Elemental Mastery. Multiple such effects from multiple such weapons can stack.",
        )),
        from: BuffFrom::Weapon(WeaponName::AThousandFloatingDreams),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[ItemConfig::REFINE]);

    fn create<A: Attribute>(b: &BuffConfig) -> Box<dyn Buff<A>> {
        let refine = match *b {
            BuffConfig::AThousandFloatingDreams { refine } => refine,
            _ => 1
        };

        Box::new(BuffAThousandFloatingDreams {
            refine,
        })
    }
}