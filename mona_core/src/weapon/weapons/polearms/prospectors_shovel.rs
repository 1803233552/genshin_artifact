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

pub struct ProspectorsShovelEffect {
    pub moon_state: u8,
}

impl<A: Attribute> WeaponEffect<A> for ProspectorsShovelEffect {
    fn apply(&self, data: &WeaponCommonData, attribute: &mut A) {
        let refine = data.refine as f64;
        
        // 感电反应伤害提升: 48% / 60% / 72% / 84% / 96%
        let electro_charged_bonus = 0.12 * refine + 0.36;
        attribute.set_value_by(AttributeName::EnhanceElectroCharged, "掘金之锹被动", electro_charged_bonus);
        
        // 月感电反应伤害提升: 12% / 15% / 18% / 21% / 24%
        let moon_electro_bonus = 0.03 * refine + 0.09;
        
        // 月兆·满辉：月感电反应伤害额外提升 12% / 15% / 18% / 21% / 24%
        let total_moon_electro = if self.moon_state == 2 {
            moon_electro_bonus * 2.0
        } else {
            moon_electro_bonus
        };
        
        attribute.set_value_by(AttributeName::EnhanceMoonelectro, "掘金之锹被动", total_moon_electro);
    }
}

pub struct ProspectorsShovel;

impl WeaponTrait for ProspectorsShovel {
    const META_DATA: WeaponStaticData = WeaponStaticData {
        name: WeaponName::ProspectorsShovel,
        internal_name: "Pole_Craftable_Natlan",
        weapon_type: WeaponType::Polearm,
        weapon_sub_stat: Some(WeaponSubStatFamily::ATK90),
        weapon_base: WeaponBaseATKFamily::ATK510,
        star: 4,
        #[cfg(not(target_family = "wasm"))]
        effect: Some(locale!(
            zh_cn: "感电反应造成的伤害提升<span style=\"color: #409EFF;\">48%-60%-72%-84%-96%</span>，月感电反应造成的伤害提升<span style=\"color: #409EFF;\">12%-15%-18%-21%-24%</span>。月兆·满辉：月感电反应造成的伤害额外提升<span style=\"color: #409EFF;\">12%-15%-18%-21%-24%</span>。",
            en: "Electro-Charged Reaction DMG increased by <span style=\"color: #409EFF;\">48%-60%-72%-84%-96%</span>. Moon Electro-Charged Reaction DMG increased by <span style=\"color: #409EFF;\">12%-15%-18%-21%-24%</span>. When Moon Phase is Full: Moon Electro-Charged Reaction DMG further increased by <span style=\"color: #409EFF;\">12%-15%-18%-21%-24%</span>."
        )),
        #[cfg(not(target_family = "wasm"))]
        name_locale: locale!(
            zh_cn: "掘金之锹",
            en: "Prospector's Shovel"
        ),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG_DATA: Option<&'static [ItemConfig]> = Some(&[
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
            WeaponConfig::ProspectorsShovel { moon_state } => Some(Box::new(ProspectorsShovelEffect {
                moon_state
            })),
            _ => None
        }
    }
}
