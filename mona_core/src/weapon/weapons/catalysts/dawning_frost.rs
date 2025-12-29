use crate::attribute::{Attribute, AttributeName};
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

pub struct DawningFrostEffect {
    pub rate_charged: f64,
    pub rate_skill: f64,
}

impl<A: Attribute> WeaponEffect<A> for DawningFrostEffect {
    fn apply(&self, data: &WeaponCommonData, attribute: &mut A) {
        let refine = data.refine as f64;
        let em_charged = (refine * 18.0 + 54.0) * self.rate_charged;
        let em_skill = (refine * 12.0 + 36.0) * self.rate_skill;
        
        attribute.set_value_by(AttributeName::ElementalMastery, "霜辰被动·重击", em_charged);
        attribute.set_value_by(AttributeName::ElementalMastery, "霜辰被动·战技", em_skill);
    }
}

pub struct DawningFrost;

impl WeaponTrait for DawningFrost {
    const META_DATA: WeaponStaticData = WeaponStaticData {
        name: WeaponName::DawningFrost,
        internal_name: "Catalyst_DawningFrost",
        weapon_type: WeaponType::Catalyst,
        weapon_sub_stat: Some(WeaponSubStatFamily::CriticalDamage120),
        weapon_base: WeaponBaseATKFamily::ATK510,
        star: 4,
        #[cfg(not(target_family = "wasm"))]
        effect: Some(crate::common::i18n::locale!(
            zh_cn: "重击命中敌人后的10秒内，元素精通提升<span style=\"color: #409EFF;\">72-90-108-126-144</span>点；元素战技命中敌人后的10秒内，元素精通提升<span style=\"color: #409EFF;\">48-60-72-84-96</span>点。",
            en: "For 10s after a Charged Attack hits an opponent, Elemental Mastery is increased by <span style=\"color: #409EFF;\">72-90-108-126-144</span>. For 10s after an Elemental Skill hits an opponent, Elemental Mastery is increased by <span style=\"color: #409EFF;\">48-60-72-84-96</span>."
        )),
        #[cfg(not(target_family = "wasm"))]
        name_locale: crate::common::i18n::locale!(
            zh_cn: "霜辰",
            en: "Dawning Frost"
        )
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG_DATA: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "rate_charged",
            title: crate::common::i18n::locale!(
                zh_cn: "重击触发比例",
                en: "Charged Attack Rate"
            ),
            config: ItemConfigType::Float { min: 0.0, max: 1.0, default: 0.0 }
        },
        ItemConfig {
            name: "rate_skill",
            title: crate::common::i18n::locale!(
                zh_cn: "战技触发比例",
                en: "Elemental Skill Rate"
            ),
            config: ItemConfigType::Float { min: 0.0, max: 1.0, default: 0.0 }
        }
    ]);

    fn get_effect<A: Attribute>(character: &CharacterCommonData, config: &WeaponConfig) -> Option<Box<dyn WeaponEffect<A>>> {
        let (rate_charged, rate_skill) = match *config {
            WeaponConfig::DawningFrost { rate_charged, rate_skill } => (rate_charged, rate_skill),
            _ => (0.0, 0.0)
        };

        Some(Box::new(DawningFrostEffect {
            rate_charged,
            rate_skill,
        }))
    }
}
