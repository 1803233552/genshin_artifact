use crate::attribute::{Attribute, AttributeCommon, AttributeName};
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

pub struct ClashOfKingsEffect {
    active: bool,
}

impl<A: Attribute> WeaponEffect<A> for ClashOfKingsEffect {
    fn apply(&self, data: &WeaponCommonData, attribute: &mut A) {
        if self.active {
            let refine = data.refine.min(5) as f64;
            attribute.add_atk_percentage("群王局戏被动", 0.15 + 0.05 * refine);
            attribute.set_value_by(
                AttributeName::ElementalMastery,
                "群王局戏被动",
                75.0 + 25.0 * refine,
            );
        }
    }
}

pub struct ClashOfKings;

impl WeaponTrait for ClashOfKings {
    const META_DATA: WeaponStaticData = WeaponStaticData {
        name: WeaponName::ClashOfKings,
        internal_name: "Catalyst_ClashOfKings",
        weapon_type: WeaponType::Catalyst,
        weapon_sub_stat: Some(WeaponSubStatFamily::CriticalRate60),
        weapon_base: WeaponBaseATKFamily::ATK510,
        star: 4,
        #[cfg(not(target_family = "wasm"))]
        effect: Some(locale!(
            zh_cn: "触发效果后，攻击力提升20%/25%/30%/35%/40%，元素精通提升100/125/150/175/200点；满足条件时可延长持续时间。",
            en: "After triggering the effect, ATK is increased by 20%/25%/30%/35%/40% and Elemental Mastery by 100/125/150/175/200. Meeting the specified condition can extend the duration."
        )),
        #[cfg(not(target_family = "wasm"))]
        name_locale: locale!(zh_cn: "群王局戏", en: "Clash of Kings"),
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
            WeaponConfig::ClashOfKings { active } => Some(Box::new(ClashOfKingsEffect { active })),
            _ => None,
        }
    }
}
