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

pub struct EtherlightSpindleluteEffect {
    pub rate: f64,
}

impl<A: Attribute> WeaponEffect<A> for EtherlightSpindleluteEffect {
    fn apply(&self, data: &WeaponCommonData, attribute: &mut A) {
        let refine = data.refine as f64;
        let em_bonus = refine * 25.0 + 75.0;
        attribute.set_value_by(AttributeName::ElementalMastery, "天光的纺琴被动等效", em_bonus * self.rate);
    }
}

pub struct EtherlightSpindlelute;

impl WeaponTrait for EtherlightSpindlelute {
    const META_DATA: WeaponStaticData = WeaponStaticData {
        name: WeaponName::EtherlightSpindlelute,
        internal_name: "Catalyst_Natlan_Aether",
        weapon_type: WeaponType::Catalyst,
        weapon_sub_stat: Some(WeaponSubStatFamily::Recharge100),
        weapon_base: WeaponBaseATKFamily::ATK510,
        star: 4,
        #[cfg(not(target_family = "wasm"))]
        effect: Some(locale!(
            zh_cn: "施放元素战技后的20秒内，装备者的元素精通提升<span style=\"color: #409EFF;\">100-125-150-175-200</span>点。",
            en: "For 20s after using an Elemental Skill, the equipping character's Elemental Mastery is increased by <span style=\"color: #409EFF;\">100-125-150-175-200</span>."
        )),
        #[cfg(not(target_family = "wasm"))]
        name_locale: locale!(
            zh_cn: "天光的纺琴",
            en: "Etherlight Spindlelute"
        )
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG_DATA: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "rate",
            title: locale!(
                zh_cn: "被动生效比例",
                en: "Effect Ratio"
            ),
            config: ItemConfigType::Float { min: 0.0, max: 1.0, default: 1.0 }
        }
    ]);

    fn get_effect<A: Attribute>(_character: &CharacterCommonData, config: &WeaponConfig) -> Option<Box<dyn WeaponEffect<A>>> {
        let rate = match *config {
            WeaponConfig::EtherlightSpindlelute { rate } => rate,
            _ => 0.0
        };

        Some(Box::new(EtherlightSpindleluteEffect {
            rate
        }))
    }
}
