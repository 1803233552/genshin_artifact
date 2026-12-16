use crate::attribute::{Attribute, AttributeCommon, AttributeName};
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

pub struct BeyondTheChrysalisEffect {
    loyal_wind_active: bool,
    abandoned_wind_active: bool,
}

impl<A: Attribute> WeaponEffect<A> for BeyondTheChrysalisEffect {
    fn apply(&self, data: &WeaponCommonData, attribute: &mut A) {
        let refine = data.refine.clamp(1, 5) as f64;
        if self.loyal_wind_active {
            attribute.set_value_by(
                AttributeName::CriticalDamageBase,
                "蝶变：忠忱之风",
                0.40 + 0.16 * refine,
            );
        }
        if self.abandoned_wind_active {
            attribute.set_value_by(
                AttributeName::EnhanceStellarSwirl,
                "蝶变：叛弃之风",
                0.27 + 0.09 * refine,
            );
        }
    }
}

pub struct BeyondTheChrysalis;

impl WeaponTrait for BeyondTheChrysalis {
    const META_DATA: WeaponStaticData = WeaponStaticData {
        name: WeaponName::BeyondTheChrysalis,
        internal_name: "Sword_BeyondTheChrysalis",
        weapon_type: WeaponType::Sword,
        weapon_sub_stat: Some(WeaponSubStatFamily::CriticalDamage96),
        weapon_base: WeaponBaseATKFamily::ATK674,
        star: 5,
        #[cfg(not(target_family = "wasm"))]
        effect: Some(locale!(
            zh_cn: "施放元素战技或元素爆发时，依次获得以下效果之一：忠忱之风使暴击伤害提升56%/72%/88%/104%/120%，持续10秒；叛弃之风使星扩散反应伤害提升36%/45%/54%/63%/72%，持续10秒；丰获之风为装备者恢复5/5.5/6/6.5/7点元素能量，每4秒至多触发一次。装备者退场时移除上述效果并重置顺序。",
            en: "After casting an Elemental Skill or Elemental Burst, gain one of the following effects in sequence: CRIT DMG increases by 56%/72%/88%/104%/120% for 10s; Stellar Swirl reaction DMG increases by 36%/45%/54%/63%/72% for 10s; or restore 5/5.5/6/6.5/7 Energy, once every 4s. These effects are removed and their order reset when the equipping character leaves the field."
        )),
        #[cfg(not(target_family = "wasm"))]
        name_locale: locale!(zh_cn: "蝶变", en: "Beyond the Chrysalis"),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG_DATA: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "loyal_wind_active",
            title: locale!(zh_cn: "忠忱之风", en: "Loyal Wind"),
            config: ItemConfigType::Bool { default: true },
        },
        ItemConfig {
            name: "abandoned_wind_active",
            title: locale!(zh_cn: "叛弃之风", en: "Abandoned Wind"),
            config: ItemConfigType::Bool { default: false },
        },
    ]);

    fn get_effect<A: Attribute>(
        _: &CharacterCommonData,
        config: &WeaponConfig,
    ) -> Option<Box<dyn WeaponEffect<A>>> {
        match *config {
            WeaponConfig::BeyondTheChrysalis {
                loyal_wind_active,
                abandoned_wind_active,
            } => {
                Some(Box::new(BeyondTheChrysalisEffect {
                    loyal_wind_active,
                    abandoned_wind_active,
                }))
            }
            _ => None,
        }
    }
}