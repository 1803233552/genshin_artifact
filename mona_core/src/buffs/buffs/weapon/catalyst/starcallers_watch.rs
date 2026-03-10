use crate::attribute::{Attribute, AttributeName};
use crate::buffs::{Buff, BuffConfig};
use crate::buffs::buff::BuffMeta;
use crate::buffs::buff_meta::{BuffFrom, BuffGenre, BuffImage, BuffMetaData};
use crate::buffs::buff_name::BuffName;
use crate::common::i18n::locale;
use crate::common::item_config_type::{ItemConfig, ItemConfigType};
use crate::weapon::WeaponName;

pub struct BuffStarcallersWatch {
    pub refine: usize,
    pub rate: f64,
}

impl<A: Attribute> Buff<A> for BuffStarcallersWatch {
    fn change_attribute(&self, attribute: &mut A) {
        let refine = self.refine as f64;
        let bonus = 0.07 * refine + 0.21;
        attribute.set_value_by(AttributeName::BonusBase, "buff「祭星者之望」", bonus * self.rate);
    }
}

impl BuffMeta for BuffStarcallersWatch {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::StarcallersWatch,
        name_locale: locale!(
            zh_cn: "祭星者之望-「照夜之镜」",
            en: "Starcaller’s Watch - Mirror of Night",
        ),
        image: BuffImage::Weapon(WeaponName::StarcallersWatch),
        genre: BuffGenre::Weapon,
        description: Some(locale!(
            zh_cn: "装备者创造护盾后的15秒内，获得「照夜之镜」效果：队伍中自己的当前场上角色对附近的敌人造成的伤害提升28%-35%-42%-49%-56%。",
            en: "Gain the \"Mirror of Night\" effect within 15s after the equipping character creates a shield: The current active party member deals 28%-35%-42%-49%-56% increased DMG to nearby opponents.",
        )),
        from: BuffFrom::Weapon(WeaponName::StarcallersWatch),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig::REFINE,
        ItemConfig {
            name: "rate",
            title: locale!(
                zh_cn: "效果比例",
                en: "Effect Rate"
            ),
            config: ItemConfigType::Float { min: 0.0, max: 1.0, default: 1.0 }
        }
    ]);

    fn create<A: Attribute>(b: &BuffConfig) -> Box<dyn Buff<A>> {
        let (refine, rate) = match *b {
            BuffConfig::StarcallersWatch { refine, rate } => (refine, rate),
            _ => (1, 1.0)
        };
        
        Box::new(BuffStarcallersWatch {
            refine,
            rate,
        })
    }
}
