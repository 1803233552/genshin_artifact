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

pub struct BladeOfAtonementEffect {
    reaction_active: bool,
    stellar_active: bool,
}

impl<A: Attribute> WeaponEffect<A> for BladeOfAtonementEffect {
    fn apply(&self, data: &WeaponCommonData, attribute: &mut A) {
        let refine = data.refine.min(5) as f64;
        if self.reaction_active {
            attribute.set_value_by(
                AttributeName::ElementalMastery,
                "救赎之斩被动",
                48.0 + 16.0 * refine,
            );
        }
        if self.stellar_active {
            attribute.add_atk_percentage("救赎之斩被动", 0.12 + 0.04 * refine);
        }
    }
}

pub struct BladeOfAtonement;

impl WeaponTrait for BladeOfAtonement {
    const META_DATA: WeaponStaticData = WeaponStaticData {
        name: WeaponName::BladeOfAtonement,
        internal_name: "Claymore_BladeOfAtonement",
        weapon_type: WeaponType::Claymore,
        weapon_sub_stat: Some(WeaponSubStatFamily::ATK60),
        weapon_base: WeaponBaseATKFamily::ATK565,
        star: 4,
        #[cfg(not(target_family = "wasm"))]
        effect: Some(locale!(
            zh_cn: "触发元素反应后，元素精通提升64/80/96/112/128点；触发星烁反应后，攻击力提升16%/20%/24%/28%/32%。",
            en: "After triggering an Elemental Reaction, Elemental Mastery is increased by 64/80/96/112/128. After triggering a Stellar Glimmer reaction, ATK is increased by 16%/20%/24%/28%/32%."
        )),
        #[cfg(not(target_family = "wasm"))]
        name_locale: locale!(zh_cn: "救赎之斩", en: "Blade of Atonement"),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG_DATA: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "reaction_active",
            title: locale!(zh_cn: "已触发元素反应", en: "Elemental Reaction Triggered"),
            config: ItemConfigType::Bool { default: true },
        },
        ItemConfig {
            name: "stellar_active",
            title: locale!(zh_cn: "已触发星烁反应", en: "Stellar Glimmer Triggered"),
            config: ItemConfigType::Bool { default: true },
        },
    ]);

    fn get_effect<A: Attribute>(
        _: &CharacterCommonData,
        config: &WeaponConfig,
    ) -> Option<Box<dyn WeaponEffect<A>>> {
        match *config {
            WeaponConfig::BladeOfAtonement {
                reaction_active,
                stellar_active,
            } => Some(Box::new(BladeOfAtonementEffect {
                reaction_active,
                stellar_active,
            })),
            _ => None,
        }
    }
}
