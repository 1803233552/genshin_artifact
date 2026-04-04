use crate::attribute::{Attribute, AttributeName};
use crate::buffs::{Buff, BuffConfig};
use crate::buffs::buff::BuffMeta;
use crate::buffs::buff_meta::{BuffFrom, BuffGenre, BuffImage, BuffMetaData};
use crate::buffs::buff_name::BuffName;
use crate::common::i18n::locale;
use crate::common::item_config_type::{ItemConfig, ItemConfigType};
use crate::weapon::WeaponName;

pub struct BuffFracturedHalo {
    pub refine: usize,
    pub rate: f64,
}

impl<A: Attribute> Buff<A> for BuffFracturedHalo {
    fn change_attribute(&self, attribute: &mut A) {
        let refine = self.refine as f64;
        let bonus = (refine * 0.1 + 0.3) * self.rate;
        attribute.set_value_by(AttributeName::EnhanceMoonelectro, "BUFF: 支离轮光-「流电圣敕」", bonus);
    }
}

impl BuffMeta for BuffFracturedHalo {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::FracturedHalo,
        name_locale: locale!(
            zh_cn: "支离轮光-「流电圣敕」",
            en: "Broken Wheel Light - Galvanic Sacred Decree",
        ),
        image: BuffImage::Weapon(WeaponName::FracturedHalo),
        genre: BuffGenre::Weapon,
        description: Some(locale!(
            zh_cn: "持续期间内，若装备者创造了护盾，则接下来的20秒内，还会获得「流电圣敕」效果：队伍中附近所有角色触发的月感电反应造成的伤害提升40%/50%/60%/70%/80%。",
            en: "During its duration, if the equipper creates a shield, they gain Galvanic Sacred Decree for 20s: Nearby team members' Moon-Electro reaction DMG +40%/50%/60%/70%/80%.",
        )),
        from: BuffFrom::Weapon(WeaponName::FracturedHalo)
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig::REFINE,
        ItemConfig {
            name: "rate",
            title: locale!(zh_cn: "效果覆盖率", en: "Buff Uptime Ratio"),
            config: ItemConfigType::Float { min: 0.0, max: 1.0, default: 1.0 },
        },
    ]);

    fn create<A: Attribute>(config: &BuffConfig) -> Box<dyn Buff<A>> {
        if let BuffConfig::FracturedHalo { refine, rate } = *config {
            Box::new(BuffFracturedHalo { refine, rate })
        } else {
            unreachable!()
        }
    }
}
