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

pub struct FrostbreathEffect {
    active: bool,
}

impl<A: Attribute> WeaponEffect<A> for FrostbreathEffect {
    fn apply(&self, data: &WeaponCommonData, attribute: &mut A) {
        if self.active {
            attribute.add_atk_percentage("寒息被动", 0.15 + 0.05 * data.refine.min(5) as f64);
        }
    }
}

pub struct Frostbreath;

impl WeaponTrait for Frostbreath {
    const META_DATA: WeaponStaticData = WeaponStaticData {
        name: WeaponName::Frostbreath,
        internal_name: "Pole_Frostbreath",
        weapon_type: WeaponType::Polearm,
        weapon_sub_stat: Some(WeaponSubStatFamily::Recharge100),
        weapon_base: WeaponBaseATKFamily::ATK510,
        star: 4,
        #[cfg(not(target_family = "wasm"))]
        effect: Some(locale!(
            zh_cn: "触发冰元素或水元素相关反应后15秒内，攻击力提升20%/25%/30%/35%/40%，并为队伍中其他角色恢复6/7.5/9/10.5/12点元素能量；每16秒至多触发一次。",
            en: "After triggering a Cryo- or Hydro-related reaction, ATK increases by 20%/25%/30%/35%/40% for 15s and other party members regain 6/7.5/9/10.5/12 Energy. This can trigger once every 16s."
        )),
        #[cfg(not(target_family = "wasm"))]
        name_locale: locale!(zh_cn: "寒息", en: "Frostbreath"),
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
            WeaponConfig::Frostbreath { active } => Some(Box::new(FrostbreathEffect { active })),
            _ => None,
        }
    }
}
