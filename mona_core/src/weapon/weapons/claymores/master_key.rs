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

pub struct MasterKeyEffect {
    pub enable: bool,
    pub moon_state: u8,
}

impl<A: Attribute> WeaponEffect<A> for MasterKeyEffect {
    fn apply(&self, data: &WeaponCommonData, attribute: &mut A) {
        if !self.enable {
            return;
        }

        let refine = data.refine as f64;
        
        // 元素精通提升: 60 / 75 / 90 / 105 / 120
        let em_bonus = 15.0 * refine + 45.0;
        
        // 月兆·满辉：额外提升 60 / 75 / 90 / 105 / 120
        let total_em = if self.moon_state == 2 {
            em_bonus * 2.0
        } else {
            em_bonus
        };
        
        attribute.set_value_by(AttributeName::ElementalMastery, "万能钥匙被动", total_em);
    }
}

pub struct MasterKey;

impl WeaponTrait for MasterKey {
    const META_DATA: WeaponStaticData = WeaponStaticData {
        name: WeaponName::MasterKey,
        internal_name: "Claymore_Craftable_Natlan",
        weapon_type: WeaponType::Claymore,
        weapon_sub_stat: Some(WeaponSubStatFamily::Recharge133),
        weapon_base: WeaponBaseATKFamily::ATK454,
        star: 4,
        #[cfg(not(target_family = "wasm"))]
        effect: Some(locale!(
            zh_cn: "触发元素反应后的12秒内，元素精通提升<span style=\"color: #409EFF;\">60-75-90-105-120</span>点。月兆·满辉：该效果中的元素精通额外提升<span style=\"color: #409EFF;\">60-75-90-105-120</span>点。装备者处于队伍后台时，依然能触发上述效果。",
            en: "After triggering an Elemental Reaction, increases Elemental Mastery by <span style=\"color: #409EFF;\">60-75-90-105-120</span> for 12s. When Moon Phase is Full: Elemental Mastery is further increased by <span style=\"color: #409EFF;\">60-75-90-105-120</span>. This effect can be triggered even when the equipping character is off-field."
        )),
        #[cfg(not(target_family = "wasm"))]
        name_locale: locale!(
            zh_cn: "万能钥匙",
            en: "Master Key"
        ),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG_DATA: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "enable",
            title: locale!(
                zh_cn: "触发元素反应",
                en: "Triggered Reaction"
            ),
            config: ItemConfigType::Bool { default: false }
        },
        ItemConfig {
            name: "moon_state",
            title: locale!(
                zh_cn: "月兆状态",
                en: "Moon State"
            ),
            config: ItemConfigType::Int { min: 0, max: 2, default: 0 }
        }
    ]);

    fn get_effect<A: Attribute>(character: &CharacterCommonData, config: &WeaponConfig) -> Option<Box<dyn WeaponEffect<A>>> {
        match *config {
            WeaponConfig::MasterKey { enable, moon_state } => Some(Box::new(MasterKeyEffect {
                enable,
                moon_state
            })),
            _ => None
        }
    }
}
