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

pub struct FlameForgedInsightEffect {
    pub uptime: f64,
}

impl<A: Attribute> WeaponEffect<A> for FlameForgedInsightEffect {
    fn apply(&self, data: &WeaponCommonData, attribute: &mut A) {
        let refine = data.refine as f64;
        let em = 45.0 + 15.0 * refine;
        attribute.set_value_by(AttributeName::ElementalMastery, "拾慧铸熔被动", em * self.uptime);
    }
}

pub struct FlameForgedInsight;

impl WeaponTrait for FlameForgedInsight {
    const META_DATA: WeaponStaticData = WeaponStaticData {
        name: WeaponName::FlameForgedInsight,
        internal_name: "Claymore_Forged",
        weapon_type: WeaponType::Claymore,
        weapon_sub_stat: Some(WeaponSubStatFamily::EM36),
        weapon_base: WeaponBaseATKFamily::ATK510,
        star: 4,
        #[cfg(not(target_family = "wasm"))]
        effect: Some(locale!(
            zh_cn: "触发感电、月感电、绽放、月绽放、结晶或月结晶反应时，恢复<span style=\"color: #409EFF;\">12-15-18-21-24</span>点元素能量，并在接下来的15秒内使元素精通提升<span style=\"color: #409EFF;\">60-75-90-105-120</span>点。该效果每15秒至多触发一次。装备者处于队伍后台时，依然能触发上述效果。",
            en: "When triggering Electro-Charged, Moonelectro, Bloom, Moonbloom, Crystallize, or Moon Crystallize reactions, the equipping character will recover <span style=\"color: #409EFF;\">12-15-18-21-24</span> Energy, and their Elemental Mastery will be increased by <span style=\"color: #409EFF;\">60-75-90-105-120</span> for 15s. This effect can be triggered at most once every 15s, and can be triggered even when the character is off-field."
        )),
        #[cfg(not(target_family = "wasm"))]
        name_locale: locale!(
            zh_cn: "拾慧铸熔",
            en: "Flame-Forged Insight"
        )
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG_DATA: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "uptime",
            title: locale!(
                zh_cn: "被动覆盖率",
                en: "Passive Uptime",
            ),
            config: ItemConfigType::Float { min: 0.0, max: 1.0, default: 1.0 }
        }
    ]);

    fn get_effect<A: Attribute>(character: &CharacterCommonData, config: &WeaponConfig) -> Option<Box<dyn WeaponEffect<A>>> {
        let uptime = match *config {
            WeaponConfig::FlameForgedInsight { uptime } => uptime,
            _ => 1.0
        };
        Some(Box::new(FlameForgedInsightEffect {
            uptime
        }))
    }
}
