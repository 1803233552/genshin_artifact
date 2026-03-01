use crate::attribute::{Attribute, AttributeName};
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

pub struct EbonyBowEffect {
    pub rate: f64,
}

impl<A: Attribute> WeaponEffect<A> for EbonyBowEffect {
    fn apply(&self, data: &WeaponCommonData, attribute: &mut A) {
        let refine = data.refine as f64;
        let bonus = 0.30 + 0.10 * refine;
        attribute.set_value_by(AttributeName::BonusBase, "黑檀弓被动", bonus * self.rate);
    }
}

pub struct EbonyBow;

impl WeaponTrait for EbonyBow {
    const META_DATA: WeaponStaticData = WeaponStaticData {
        name: WeaponName::EbonyBow,
        internal_name: "Bow_Ebony",
        weapon_type: WeaponType::Bow,
        weapon_sub_stat: Some(WeaponSubStatFamily::ATK77),
        weapon_base: WeaponBaseATKFamily::ATK401,
        star: 3,
        #[cfg(not(target_family = "wasm"))]
        effect: Some(locale!(
            zh_cn: "对遗迹机关类敌人：造成的伤害提高<span style=\"color: #409EFF;\">40%-50%-60%-70%-80%</span>。",
            en: "Increases DMG against Ruin Machines by <span style=\"color: #409EFF;\">40%-50%-60%-70%-80%</span>."
        )),
        #[cfg(not(target_family = "wasm"))]
        name_locale: locale!(
            zh_cn: "黑檀弓",
            en: "Ebony Bow"
        )
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG_DATA: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig::RATE01
    ]);

    fn get_effect<A: Attribute>(_character: &CharacterCommonData, config: &WeaponConfig) -> Option<Box<dyn WeaponEffect<A>>> {
        match *config {
            WeaponConfig::EbonyBow { rate } => Some(Box::new(EbonyBowEffect {
                rate
            })),
            _ => None
        }
    }
}
