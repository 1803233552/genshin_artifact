use crate::attribute::{Attribute, AttributeName};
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

pub struct CovenantOfFrostAndSnowEffect {
    active: bool,
}

impl<A: Attribute> WeaponEffect<A> for CovenantOfFrostAndSnowEffect {
    fn apply(&self, data: &WeaponCommonData, attribute: &mut A) {
        if self.active {
            attribute.set_value_by(
                AttributeName::ElementalMastery,
                "霜雪誓约被动",
                90.0 + 30.0 * data.refine.min(5) as f64,
            );
        }
    }
}

pub struct CovenantOfFrostAndSnow;

impl WeaponTrait for CovenantOfFrostAndSnow {
    const META_DATA: WeaponStaticData = WeaponStaticData {
        name: WeaponName::CovenantOfFrostAndSnow,
        internal_name: "Bow_CovenantFrostSnow",
        weapon_type: WeaponType::Bow,
        weapon_sub_stat: Some(WeaponSubStatFamily::DEF113),
        weapon_base: WeaponBaseATKFamily::ATK510,
        star: 4,
        #[cfg(not(target_family = "wasm"))]
        effect: Some(locale!(
            zh_cn: "触发效果后，元素精通提升120/150/180/210/240点。",
            en: "After triggering the effect, Elemental Mastery is increased by 120/150/180/210/240."
        )),
        #[cfg(not(target_family = "wasm"))]
        name_locale: locale!(zh_cn: "霜雪誓约", en: "Covenant of Frost and Snow"),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG_DATA: Option<&'static [ItemConfig]> = Some(&[ItemConfig {
        name: "active",
        title: locale!(zh_cn: "效果已触发", en: "Effect Active"),
        config: ItemConfigType::Bool { default: true },
    }]);

    fn get_effect<A: Attribute>(
        _: &CharacterCommonData,
        config: &WeaponConfig,
    ) -> Option<Box<dyn WeaponEffect<A>>> {
        match *config {
            WeaponConfig::CovenantOfFrostAndSnow { active } => {
                Some(Box::new(CovenantOfFrostAndSnowEffect { active }))
            }
            _ => None,
        }
    }
}
