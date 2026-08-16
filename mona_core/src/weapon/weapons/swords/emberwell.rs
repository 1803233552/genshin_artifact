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

pub struct EmberwellEffect {
    reaction_active: bool,
    stellar_active: bool,
}

impl<A: Attribute> WeaponEffect<A> for EmberwellEffect {
    fn apply(&self, data: &WeaponCommonData, attribute: &mut A) {
        let bonus = 0.12 + 0.04 * data.refine.min(5) as f64;
        if self.reaction_active {
            attribute.add_atk_percentage("引火之源被动", bonus);
        }
        if self.stellar_active {
            attribute.set_value_by(
                AttributeName::EnhanceStellarGlimmerReaction,
                "引火之源被动",
                bonus,
            );
        }
    }
}

pub struct Emberwell;

impl WeaponTrait for Emberwell {
    const META_DATA: WeaponStaticData = WeaponStaticData {
        name: WeaponName::Emberwell,
        internal_name: "Sword_Emberwell",
        weapon_type: WeaponType::Sword,
        weapon_sub_stat: Some(WeaponSubStatFamily::EM36),
        weapon_base: WeaponBaseATKFamily::ATK510,
        star: 4,
        #[cfg(not(target_family = "wasm"))]
        effect: Some(locale!(
            zh_cn: "触发元素反应后，攻击力提升16%/20%/24%/28%/32%；触发星烁反应后，星烁反应造成的伤害提升16%/20%/24%/28%/32%。",
            en: "After triggering an Elemental Reaction, ATK is increased by 16%/20%/24%/28%/32%. After triggering a Stellar Glimmer reaction, Stellar Glimmer reaction DMG is increased by 16%/20%/24%/28%/32%."
        )),
        #[cfg(not(target_family = "wasm"))]
        name_locale: locale!(zh_cn: "引火之源", en: "Emberwell"),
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
            WeaponConfig::Emberwell {
                reaction_active,
                stellar_active,
            } => Some(Box::new(EmberwellEffect {
                reaction_active,
                stellar_active,
            })),
            _ => None,
        }
    }
}
