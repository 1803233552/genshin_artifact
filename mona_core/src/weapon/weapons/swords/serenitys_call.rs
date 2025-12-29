use crate::attribute::{Attribute, AttributeCommon};
use crate::character::character_common_data::CharacterCommonData;
use crate::common::item_config_type::{ItemConfig, ItemConfigType};
use crate::common::WeaponType;
use crate::weapon::weapon_common_data::WeaponCommonData;
use crate::weapon::weapon_effect::WeaponEffect;
use crate::weapon::weapon_static_data::WeaponStaticData;
use crate::weapon::weapon_trait::WeaponTrait;
use crate::weapon::{WeaponConfig, WeaponName};
use crate::weapon::weapon_base_atk::WeaponBaseATKFamily;
use crate::weapon::weapon_sub_stat::WeaponSubStatFamily;

pub struct SerenitysCallEffect {
    pub rate: f64,
    pub full_moon: bool,
}

impl<A: Attribute> WeaponEffect<A> for SerenitysCallEffect {
    fn apply(&self, data: &WeaponCommonData, attribute: &mut A) {
        let refine = data.refine as f64;
        let base_ratio = 0.04 * refine + 0.12;
        let total_ratio = if self.full_moon {
            base_ratio * 2.0
        } else {
            base_ratio
        };

        attribute.add_hp_percentage("谧音吹哨被动", total_ratio * self.rate);
    }
}

pub struct SerenitysCall;

impl WeaponTrait for SerenitysCall {
    const META_DATA: WeaponStaticData = WeaponStaticData {
        name: WeaponName::SerenitysCall,
        internal_name: "Sword_Silence",
        weapon_type: WeaponType::Sword,
        weapon_sub_stat: Some(WeaponSubStatFamily::Recharge133),
        weapon_base: WeaponBaseATKFamily::ATK454,
        star: 4,
        #[cfg(not(target_family = "wasm"))]
        effect: Some(crate::common::i18n::locale!(
            zh_cn: "触发元素反应后的12秒内，生命值上限提高<span style=\"color: #409EFF;\">16%-20%-24%-28%-32%</span>。月兆·满辉：该效果中的生命值上限额外提高<span style=\"color: #409EFF;\">16%-20%-24%-28%-32%</span>。装备者处于队伍后台时，依然能触发上述效果。",
            en: "After triggering an Elemental Reaction, Max HP is increased by <span style=\"color: #409EFF;\">16%-20%-24%-28%-32%</span> for 12s. Moonmark - Full Moon: Max HP is additionally increased by <span style=\"color: #409EFF;\">16%-20%-24%-28%-32%</span>. This effect can still be triggered when the equipping character is not on the field."
        )),
        #[cfg(not(target_family = "wasm"))]
        name_locale: crate::common::i18n::locale!(
            zh_cn: "谧音吹哨",
            en: "Serenity's Call"
        )
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG_DATA: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "rate",
            title: crate::common::i18n::locale!(
                zh_cn: "被动生效比例",
                en: "Effect Rate"
            ),
            config: ItemConfigType::Float { min: 0.0, max: 1.0, default: 1.0 }
        },
        ItemConfig {
            name: "full_moon",
            title: crate::common::i18n::locale!(
                zh_cn: "月兆·满辉",
                en: "Moonmark - Full Moon"
            ),
            config: ItemConfigType::Bool { default: false }
        }
    ]);

    fn get_effect<A: Attribute>(_character: &CharacterCommonData, config: &WeaponConfig) -> Option<Box<dyn WeaponEffect<A>>> {
        let (rate, full_moon) = match *config {
            WeaponConfig::SerenitysCall { rate, full_moon } => (rate, full_moon),
            _ => (0.0, false)
        };
        Some(Box::new(SerenitysCallEffect { rate, full_moon }))
    }
}
