use crate::attribute::{Attribute, AttributeName};
use crate::character::character_common_data::CharacterCommonData;
use crate::common::i18n::locale;
use crate::common::item_config_type::{ItemConfig, ItemConfigType};
use crate::common::WeaponType;
use crate::weapon::weapon_common_data::WeaponCommonData;
use crate::weapon::weapon_effect::WeaponEffect;
use crate::weapon::weapon_static_data::WeaponStaticData;
use crate::weapon::weapon_trait::WeaponTrait;
use crate::weapon::{WeaponConfig, WeaponName};
use crate::weapon::weapon_base_atk::WeaponBaseATKFamily;
use crate::weapon::weapon_sub_stat::WeaponSubStatFamily;

pub struct AmberBeadEffect {
    pub stack: f64,
}

impl<A: Attribute> WeaponEffect<A> for AmberBeadEffect {
    fn apply(&self, data: &WeaponCommonData, attribute: &mut A) {
        let refine = data.refine as f64;
        let bonus = (0.045 + 0.015 * refine) * self.stack;
        attribute.set_value_by(AttributeName::BonusElectro, "琥珀玥被动", bonus);
        attribute.set_value_by(AttributeName::BonusPyro, "琥珀玥被动", bonus);
        attribute.set_value_by(AttributeName::BonusHydro, "琥珀玥被动", bonus);
        attribute.set_value_by(AttributeName::BonusCryo, "琥珀玥被动", bonus);
        attribute.set_value_by(AttributeName::BonusAnemo, "琥珀玥被动", bonus);
        attribute.set_value_by(AttributeName::BonusGeo, "琥珀玥被动", bonus);
        attribute.set_value_by(AttributeName::BonusDendro, "琥珀玥被动", bonus);
    }
}

pub struct AmberBead;

impl WeaponTrait for AmberBead {
    const META_DATA: WeaponStaticData = WeaponStaticData {
        name: WeaponName::AmberBead,
        internal_name: "Catalyst_Amber",
        weapon_type: WeaponType::Catalyst,
        weapon_sub_stat: Some(WeaponSubStatFamily::EM31),
        weapon_base: WeaponBaseATKFamily::ATK401,
        star: 3,
        #[cfg(not(target_family = "wasm"))]
        effect: Some(locale!(
            zh_cn: "普通攻击命中后，获得<span style=\"color: #409EFF;\">6%-7.5%-9%-10.5%-12%</span>元素伤害加成。该效果持续6秒，最多可以叠加2层。",
            en: "Normal Attack hits increase Elemental DMG Bonus by <span style=\"color: #409EFF;\">6%-7.5%-9%-10.5%-12%</span> for 6s. Max 2 stacks."
        )),
        #[cfg(not(target_family = "wasm"))]
        name_locale: locale!(
            zh_cn: "琥珀玥",
            en: "Amber Bead"
        )
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG_DATA: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "stack",
            title: locale!(
                zh_cn: "叠加层数",
                en: "Stacks",
            ),
            config: ItemConfigType::Float { min: 0.0, max: 2.0, default: 0.0 }
        }
    ]);

    fn get_effect<A: Attribute>(_character: &CharacterCommonData, config: &WeaponConfig) -> Option<Box<dyn WeaponEffect<A>>> {
        match *config {
            WeaponConfig::AmberBead { stack } => Some(Box::new(AmberBeadEffect {
                stack
            })),
            _ => None
        }
    }
}
