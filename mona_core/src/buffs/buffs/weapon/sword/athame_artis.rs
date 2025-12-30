use crate::attribute::{Attribute, AttributeCommon};
use crate::buffs::{Buff, BuffConfig};
use crate::buffs::buff::BuffMeta;
use crate::buffs::buff_meta::{BuffFrom, BuffGenre, BuffImage, BuffMetaData};
use crate::buffs::buff_name::BuffName;
use crate::common::i18n::locale;
use crate::common::item_config_type::ItemConfig;
use crate::weapon::WeaponName;

pub struct BuffAthameArtis {
    pub refine: usize,
    pub magus: bool,
}

impl<A: Attribute> Buff<A> for BuffAthameArtis {
    fn change_attribute(&self, attribute: &mut A) {
        let base = 0.12 + 0.04 * self.refine as f64; // 16%-32% for refine 1..5
        let mut v = base;
        if self.magus {
            v *= 1.0 + 0.75;
        }

        attribute.add_atk_percentage("BUFF: 黑蚀·白昼之刃", v);
    }
}

impl BuffMeta for BuffAthameArtis {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::AthameArtis,
        name_locale: locale!(
            zh_cn: "黑蚀-白昼之刃",
            en: "Athame Artis - Dayblade"
        ),
        image: BuffImage::Weapon(WeaponName::AthameArtis),
        genre: BuffGenre::Weapon,
        description: Some(locale!(
            zh_cn: "元素爆发命中敌人时，使除装备者以外队伍中附近的当前场上角色攻击力提升<span style=\"color: #409EFF;\">16%-20%-24%-28%-32%</span>，持续3秒。若队伍拥有「魔导·秘仪」效果，则该效果额外提升75%。装备者处于队伍后台时仍能触发。",
            en: "When an Elemental Burst hits an opponent, nearby active party members (except the wielder) gain ATK: <span style=\"color: #409EFF;\">16%-20%-24%-28%-32%</span> for 3s. If the party has the \"Magus: Secret\" effect, this effect is increased by 75%. This can trigger while the wielder is off-field."
        )),
        from: BuffFrom::Weapon(WeaponName::AthameArtis),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig::REFINE,
        ItemConfig {
            name: "magus",
            title: locale!(
                zh_cn: "魔导·秘仪 开启",
                en: "Magus: Secret Enabled"
            ),
            config: crate::common::item_config_type::ItemConfigType::Bool { default: false }
        }
    ]);

    fn create<A: Attribute>(b: &BuffConfig) -> Box<dyn Buff<A>> {
        let (refine, magus) = match *b {
            BuffConfig::AthameArtis { refine, magus } => (refine, magus),
            _ => (1, false)
        };

        Box::new(BuffAthameArtis { refine, magus })
    }
}
