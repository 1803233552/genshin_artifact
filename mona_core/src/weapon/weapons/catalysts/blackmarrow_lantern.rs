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

pub struct BlackmarrowLanternEffect {
    pub moon_state: u8,
}

impl<A: Attribute> WeaponEffect<A> for BlackmarrowLanternEffect {
    fn apply(&self, data: &WeaponCommonData, attribute: &mut A) {
        let refine = data.refine as f64;
        
        // 绽放反应伤害提升: 48% / 60% / 72% / 84% / 96%
        let bloom_bonus = 0.12 * refine + 0.36;
        attribute.set_value_by(AttributeName::EnhanceBloom, "乌髓孑灯被动", bloom_bonus);
        
        // 月绽放反应伤害提升: 12% / 15% / 18% / 21% / 24%
        let moonbloom_bonus = 0.03 * refine + 0.09;
        attribute.set_value_by(AttributeName::EnhanceMoonbloom, "乌髓孑灯被动", moonbloom_bonus);
        
        // 月兆·满辉：月绿放反应伤害额外提升 12% / 15% / 18% / 21% / 24%
        if self.moon_state == 2 {
            let total_moonbloom = moonbloom_bonus;
            attribute.set_value_by(AttributeName::EnhanceMoonbloom, "乌髓孑灯被动", total_moonbloom);
        }
    }
}

pub struct BlackmarrowLantern;

impl WeaponTrait for BlackmarrowLantern {
    const META_DATA: WeaponStaticData = WeaponStaticData {
        name: WeaponName::BlackmarrowLantern,
        internal_name: "Catalyst_Craftable_Natlan",
        weapon_type: WeaponType::Catalyst,
        weapon_sub_stat: Some(WeaponSubStatFamily::EM48),
        weapon_base: WeaponBaseATKFamily::ATK454,
        star: 4,
        #[cfg(not(target_family = "wasm"))]
        effect: Some(locale!(
            zh_cn: "绽放反应造成的伤害提升<span style=\"color: #409EFF;\">48%-60%-72%-84%-96%</span>，月绽放反应伤害提升<span style=\"color: #409EFF;\">12%-15%-18%-21%-24%</span>。月兆·满辉：月绽放反应伤害额外提升<span style=\"color: #409EFF;\">12%-15%-18%-21%-24%</span>。",
            en: "Bloom Reaction DMG increased by <span style=\"color: #409EFF;\">48%-60%-72%-84%-96%</span>. Moonbloom Reaction DMG increased by <span style=\"color: #409EFF;\">12%-15%-18%-21%-24%</span>. When Moon Phase is Full: Moonbloom Reaction DMG further increased by <span style=\"color: #409EFF;\">12%-15%-18%-21%-24%</span>."
        )),
        #[cfg(not(target_family = "wasm"))]
        name_locale: locale!(
            zh_cn: "乌髓孑灯",
            en: "Blackmarrow Lantern"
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
            WeaponConfig::BlackmarrowLantern { moon_state } => Some(Box::new(BlackmarrowLanternEffect {
                moon_state
            })),
            _ => None
        }
    }
}
