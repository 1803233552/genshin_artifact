use crate::attribute::{Attribute, AttributeCommon, AttributeName};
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

pub struct LightbearingMoonshardEffect {
    pub extra_active: bool,
}

impl<A: Attribute> WeaponEffect<A> for LightbearingMoonshardEffect {
    fn apply(&self, data: &WeaponCommonData, attribute: &mut A) {
        let refine = data.refine as f64;
        let def_bonus = 0.15 + 0.05 * refine;
        attribute.add_def_percentage("朏魄含光被动", def_bonus);

        if self.extra_active {
            let moon_bonus = 0.48 + 0.16 * refine;
            attribute.set_value_by(AttributeName::EnhanceMoonCrystallize, "朏魄含光被动", moon_bonus);
        }
    }
}

pub struct LightbearingMoonshard;

impl WeaponTrait for LightbearingMoonshard {
    const META_DATA: WeaponStaticData = WeaponStaticData {
        name: WeaponName::LightbearingMoonshard,
        internal_name: "Sword_Moonshard",
        weapon_type: WeaponType::Sword,
        weapon_sub_stat: Some(WeaponSubStatFamily::CriticalDamage192),
        weapon_base: WeaponBaseATKFamily::ATK542,
        star: 5,
        #[cfg(not(target_family = "wasm"))]
        effect: Some(locale!(
            zh_cn: "防御力提高<span style=\"color: #409EFF;\">20%-25%-30%-35%-40%</span>。装备者施放元素战技后的5秒内，月结晶反应伤害提升<span style=\"color: #409EFF;\">64%-80%-96%-112%-128%</span>。",
            en: "DEF increased by <span style=\"color: #409EFF;\">20%-25%-30%-35%-40%</span>. Within 5s after the character uses an Elemental Skill, Moon Crystallization Reaction DMG is increased by <span style=\"color: #409EFF;\">64%-80%-96%-112%-128%</span>."
        )),
        #[cfg(not(target_family = "wasm"))]
        name_locale: locale!(
            zh_cn: "朏魄含光",
            en: "Lightbearing Moonshard"
        ),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG_DATA: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "extra_active",
            title: locale!(
                zh_cn: "施放战技后5秒内",
                en: "Within 5s after Elemental Skill",
            ),
            config: ItemConfigType::Bool { default: true }
        },
    ]);

    fn get_effect<A: Attribute>(_character: &CharacterCommonData, config: &WeaponConfig) -> Option<Box<dyn WeaponEffect<A>>> {
        match config {
            WeaponConfig::LightbearingMoonshard { extra_active } => Some(Box::new(LightbearingMoonshardEffect {
                extra_active: *extra_active
            })),
            _ => None
        }
    }
}
