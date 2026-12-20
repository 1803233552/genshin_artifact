use crate::attribute::{Attribute, AttributeCommon};
use crate::character::character_common_data::CharacterCommonData;
use crate::common::i18n::locale;
use crate::common::item_config_type::{ItemConfig, ItemConfigType};
use crate::common::WeaponType;
use crate::weapon::weapon_base_atk::WeaponBaseATKFamily;
use crate::weapon::weapon_common_data::WeaponCommonData;
use crate::weapon::weapon_effect::WeaponEffect;
use crate::weapon::weapon_static_data::WeaponStaticData;
use crate::weapon::weapon_sub_stat::WeaponSubStatFamily;
use crate::weapon::weapon_trait::WeaponTrait;
use crate::weapon::{WeaponConfig, WeaponName};

pub struct HereticsMoltenBladeEffect {
    movement_rate: f64,
}

impl<A: Attribute> WeaponEffect<A> for HereticsMoltenBladeEffect {
    fn apply(&self, data: &WeaponCommonData, attribute: &mut A) {
        let min_bonus = 0.135 + 0.045 * data.refine.min(5) as f64;
        let bonus = min_bonus * (1.0 + self.movement_rate.clamp(0.0, 1.0));
        attribute.add_atk_percentage("熔猎异端之刃被动", bonus);
    }
}

pub struct HereticsMoltenBlade;

impl WeaponTrait for HereticsMoltenBlade {
    const META_DATA: WeaponStaticData = WeaponStaticData {
        name: WeaponName::HereticsMoltenBlade,
        internal_name: "Sword_HereticsMoltenBlade",
        weapon_type: WeaponType::Sword,
        weapon_sub_stat: Some(WeaponSubStatFamily::CriticalRate60),
        weapon_base: WeaponBaseATKFamily::ATK510,
        star: 4,
        #[cfg(not(target_family = "wasm"))]
        effect: Some(locale!(
            zh_cn: "施放元素战技后的14秒内，根据装备者的移动距离，攻击力提升18%/22.5%/27%/31.5%/36%，最高提升至36%/45%/54%/63%/72%。",
            en: "For 14s after using an Elemental Skill, ATK is increased by 18%/22.5%/27%/31.5%/36% based on distance traveled, up to 36%/45%/54%/63%/72%."
        )),
        #[cfg(not(target_family = "wasm"))]
        name_locale: locale!(zh_cn: "熔猎异端之刃", en: "Heretic’s Molten Blade"),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG_DATA: Option<&'static [ItemConfig]> = Some(&[ItemConfig {
        name: "movement_rate",
        title: locale!(zh_cn: "效果比例", en: "Effect Rate"),
        config: ItemConfigType::Float {
            min: 0.0,
            max: 1.0,
            default: 1.0,
        },
    }]);

    fn get_effect<A: Attribute>(
        _: &CharacterCommonData,
        config: &WeaponConfig,
    ) -> Option<Box<dyn WeaponEffect<A>>> {
        match *config {
            WeaponConfig::HereticsMoltenBlade { movement_rate } => {
                Some(Box::new(HereticsMoltenBladeEffect { movement_rate }))
            }
            _ => None,
        }
    }
}
