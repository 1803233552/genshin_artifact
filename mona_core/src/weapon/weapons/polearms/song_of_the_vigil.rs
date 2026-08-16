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

pub struct SongOfTheVigilEffect {
    stellar_active: bool,
}

impl<A: Attribute> WeaponEffect<A> for SongOfTheVigilEffect {
    fn apply(&self, data: &WeaponCommonData, attribute: &mut A) {
        if self.stellar_active {
            attribute.add_atk_percentage("戍望谣歌被动", 0.15 + 0.05 * data.refine.min(5) as f64);
        }
    }
}

pub struct SongOfTheVigil;

impl WeaponTrait for SongOfTheVigil {
    const META_DATA: WeaponStaticData = WeaponStaticData {
        name: WeaponName::SongOfTheVigil,
        internal_name: "Pole_SongOfTheVigil",
        weapon_type: WeaponType::Polearm,
        weapon_sub_stat: Some(WeaponSubStatFamily::EM24),
        weapon_base: WeaponBaseATKFamily::ATK565,
        star: 4,
        #[cfg(not(target_family = "wasm"))]
        effect: Some(locale!(
            zh_cn: "触发元素反应时，为装备者恢复4/5/6/7/8点元素能量，每9秒至多触发一次；触发星烁反应后12秒内，攻击力提升20%/25%/30%/35%/40%。上述效果处于队伍后台也能触发。",
            en: "Triggering an Elemental Reaction restores 4/5/6/7/8 Energy to the wielder once every 9s. Triggering a Stellar Glimmer reaction increases ATK by 20%/25%/30%/35%/40% for 12s. Both effects can trigger while off-field."
        )),
        #[cfg(not(target_family = "wasm"))]
        name_locale: locale!(zh_cn: "戍望谣歌", en: "Song of the Vigil"),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG_DATA: Option<&'static [ItemConfig]> = Some(&[ItemConfig {
        name: "stellar_active",
        title: locale!(zh_cn: "已触发星烁反应", en: "Stellar Glimmer Triggered"),
        config: ItemConfigType::Bool { default: true },
    }]);

    fn get_effect<A: Attribute>(
        _: &CharacterCommonData,
        config: &WeaponConfig,
    ) -> Option<Box<dyn WeaponEffect<A>>> {
        match *config {
            WeaponConfig::SongOfTheVigil { stellar_active } => {
                Some(Box::new(SongOfTheVigilEffect { stellar_active }))
            }
            _ => None,
        }
    }
}
