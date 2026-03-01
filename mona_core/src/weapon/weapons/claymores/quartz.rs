use crate::attribute::{Attribute, AttributeCommon};
use crate::character::character_common_data::CharacterCommonData;
use crate::common::i18n::locale;
use crate::common::item_config_type::ItemConfig;
use crate::common::WeaponType;
use crate::weapon::weapon_common_data::WeaponCommonData;
use crate::weapon::weapon_effect::WeaponEffect;
use crate::weapon::weapon_static_data::WeaponStaticData;
use crate::weapon::weapon_trait::WeaponTrait;
use crate::weapon::{WeaponConfig, WeaponName};
use crate::weapon::weapon_base_atk::WeaponBaseATKFamily;
use crate::weapon::weapon_sub_stat::WeaponSubStatFamily;

pub struct QuartzEffect {
    pub rate: f64,
}

impl<A: Attribute> WeaponEffect<A> for QuartzEffect {
    fn apply(&self, data: &WeaponCommonData, attribute: &mut A) {
        let refine = data.refine as f64;
        let bonus = 0.15 + 0.05 * refine;
        attribute.add_atk_percentage("石英大剑被动", bonus * self.rate);
    }
}

pub struct Quartz;

impl WeaponTrait for Quartz {
    const META_DATA: WeaponStaticData = WeaponStaticData {
        name: WeaponName::Quartz,
        internal_name: "Claymore_Quartz",
        weapon_type: WeaponType::Claymore,
        weapon_sub_stat: Some(WeaponSubStatFamily::EM31),
        weapon_base: WeaponBaseATKFamily::ATK401,
        star: 3,
        #[cfg(not(target_family = "wasm"))]
        effect: Some(locale!(
            zh_cn: "触发超载、融化、燃烧、蒸发、烈绽放或火元素扩散反应后的12秒内，攻击力提高<span style=\"color: #409EFF;\">20%-25%-30%-35%-40%</span>。",
            en: "Upon triggering Overloaded, Melt, Burning, Vaporize, Burgeon, or a Pyro Swirl reaction, ATK is increased by <span style=\"color: #409EFF;\">20%-25%-30%-35%-40%</span> for 12s."
        )),
        #[cfg(not(target_family = "wasm"))]
        name_locale: locale!(
            zh_cn: "石英大剑",
            en: "Quartz"
        )
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG_DATA: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig::RATE01
    ]);

    fn get_effect<A: Attribute>(_character: &CharacterCommonData, config: &WeaponConfig) -> Option<Box<dyn WeaponEffect<A>>> {
        match *config {
            WeaponConfig::Quartz { rate } => Some(Box::new(QuartzEffect {
                rate
            })),
            _ => None
        }
    }
}
