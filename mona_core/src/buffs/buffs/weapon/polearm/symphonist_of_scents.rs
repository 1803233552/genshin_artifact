use crate::attribute::{Attribute, AttributeCommon};
use crate::buffs::{Buff, BuffConfig};
use crate::buffs::buff::BuffMeta;
use crate::buffs::buff_meta::{BuffFrom, BuffGenre, BuffImage, BuffMetaData};
use crate::buffs::buff_name::BuffName;
use crate::common::i18n::locale;
use crate::common::item_config_type::{ItemConfig, ItemConfigType};
use crate::weapon::WeaponName;

pub struct BuffSymphonistOfScents {
    pub rate: f64,
}

impl<A: Attribute> Buff<A> for BuffSymphonistOfScents {
    fn change_attribute(&self, attribute: &mut A) {
        attribute.add_atk_percentage("BUFF: 香韵奏者-「甘美回奏」", 0.32 * self.rate);
    }
}

impl BuffMeta for BuffSymphonistOfScents {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::SymphonistOfScents,
        name_locale: locale!(
            zh_cn: "香韵奏者-「甘美回奏」",
            en: "Fragrant Aria - Melodious Refrain",
        ),
        image: BuffImage::Weapon(WeaponName::SymphonistOfScents),
        genre: BuffGenre::Weapon,
        description: Some(locale!(
            zh_cn: "进行治疗后，装备者与受到治疗的角色会获得「甘美回奏」的效果，攻击力提升32%，持续3秒。装备者处于队伍后台时，依然能触发上述效果。",
            en: "After performing healing, the equipping character and the healed character gain the Melodious Refrain effect: ATK +32% for 3s. This effect can be triggered even when the equipper is off-field.",
        )),
        from: BuffFrom::Weapon(WeaponName::SymphonistOfScents)
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "rate",
            title: locale!(zh_cn: "效果覆盖率", en: "Buff Uptime Ratio"),
            config: ItemConfigType::Float { min: 0.0, max: 1.0, default: 1.0 },
        },
    ]);

    fn create<A: Attribute>(config: &BuffConfig) -> Box<dyn Buff<A>> {
        if let BuffConfig::SymphonistOfScents { rate } = *config {
            Box::new(BuffSymphonistOfScents { rate })
        } else {
            unreachable!()
        }
    }
}
