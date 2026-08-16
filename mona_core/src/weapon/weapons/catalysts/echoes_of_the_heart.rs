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

pub struct EchoesOfTheHeartEffect {
    reaction_active: bool,
    stellar_active: bool,
}

impl<A: Attribute> WeaponEffect<A> for EchoesOfTheHeartEffect {
    fn apply(&self, data: &WeaponCommonData, attribute: &mut A) {
        let refine = data.refine.min(5) as f64;
        if self.reaction_active {
            attribute.set_value_by(
                AttributeName::ElementalMastery,
                "寸心余响被动",
                45.0 + 15.0 * refine,
            );
        }
        if self.stellar_active {
            attribute.set_value_by(
                AttributeName::EnhanceStellarGlimmerReaction,
                "寸心余响被动",
                0.12 + 0.04 * refine,
            );
        }
    }
}

pub struct EchoesOfTheHeart;

impl WeaponTrait for EchoesOfTheHeart {
    const META_DATA: WeaponStaticData = WeaponStaticData {
        name: WeaponName::EchoesOfTheHeart,
        internal_name: "Catalyst_EchoesOfTheHeart",
        weapon_type: WeaponType::Catalyst,
        weapon_sub_stat: Some(WeaponSubStatFamily::ATK60),
        weapon_base: WeaponBaseATKFamily::ATK565,
        star: 4,
        #[cfg(not(target_family = "wasm"))]
        effect: Some(locale!(
            zh_cn: "触发元素反应后，元素精通提升60/75/90/105/120点；触发星烁反应后，星烁反应造成的伤害提升16%/20%/24%/28%/32%。",
            en: "After triggering an Elemental Reaction, Elemental Mastery is increased by 60/75/90/105/120. After triggering a Stellar Glimmer reaction, Stellar Glimmer reaction DMG is increased by 16%/20%/24%/28%/32%."
        )),
        #[cfg(not(target_family = "wasm"))]
        name_locale: locale!(zh_cn: "寸心余响", en: "Echoes of the Heart"),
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
            WeaponConfig::EchoesOfTheHeart {
                reaction_active,
                stellar_active,
            } => Some(Box::new(EchoesOfTheHeartEffect {
                reaction_active,
                stellar_active,
            })),
            _ => None,
        }
    }
}
