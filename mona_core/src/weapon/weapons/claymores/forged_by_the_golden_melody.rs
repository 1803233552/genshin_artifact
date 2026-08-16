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

pub struct ForgedByTheGoldenMelodyEffect {
    state: usize,
    counterpoint_active: bool,
}

impl<A: Attribute> WeaponEffect<A> for ForgedByTheGoldenMelodyEffect {
    fn apply(&self, data: &WeaponCommonData, attribute: &mut A) {
        let refine = data.refine.min(5) as f64;
        let multiplier = if self.counterpoint_active { 2.0 } else { 1.0 };
        match self.state {
            0 => {
                attribute.add_atk_percentage("金律铸影被动", (0.135 + 0.045 * refine) * multiplier)
            }
            1 => attribute.set_value_by(
                AttributeName::ElementalMastery,
                "金律铸影被动",
                (90.0 + 30.0 * refine) * multiplier,
            ),
            2 => attribute.set_value_by(
                AttributeName::EnhanceStellarGlimmerReaction,
                "金律铸影被动",
                (0.21 + 0.07 * refine) * multiplier,
            ),
            _ => {}
        }
    }
}

pub struct ForgedByTheGoldenMelody;

impl WeaponTrait for ForgedByTheGoldenMelody {
    const META_DATA: WeaponStaticData = WeaponStaticData {
        name: WeaponName::ForgedByTheGoldenMelody,
        internal_name: "Claymore_GoldenMelody",
        weapon_type: WeaponType::Claymore,
        weapon_sub_stat: Some(WeaponSubStatFamily::CriticalRate60),
        weapon_base: WeaponBaseATKFamily::ATK510,
        star: 4,
        #[cfg(not(target_family = "wasm"))]
        effect: Some(locale!(
            zh_cn: "每10秒依次轮换攻击力乐章、元素精通乐章与星烁反应乐章：分别使攻击力提升18%/22.5%/27%/31.5%/36%、元素精通提升120/150/180/210/240点，或星烁反应伤害提升28%/35%/42%/49%/56%。触发星烁反应后奏响与当前乐章相同的「复调」，再次获得同一乐章的加成。",
            en: "Every 10s, cycles through the ATK, Elemental Mastery, and Stellar Glimmer movements, respectively increasing ATK by 18%/22.5%/27%/31.5%/36%, Elemental Mastery by 120/150/180/210/240, or Stellar Glimmer reaction DMG by 28%/35%/42%/49%/56%. Triggering a Stellar Glimmer reaction plays a Counterpoint matching the current movement, granting the same bonus again."
        )),
        #[cfg(not(target_family = "wasm"))]
        name_locale: locale!(zh_cn: "金律铸影", en: "Forged by the Golden Melody"),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG_DATA: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "state",
            title: locale!(zh_cn: "当前乐章", en: "Current Movement"),
            config: ItemConfigType::Option {
                options: "攻击力乐章,元素精通乐章,星烁反应乐章",
                default: 0,
            },
        },
        ItemConfig {
            name: "counterpoint_active",
            title: locale!(zh_cn: "复调已触发", en: "Counterpoint Active"),
            config: ItemConfigType::Bool { default: true },
        },
    ]);

    fn get_effect<A: Attribute>(
        _: &CharacterCommonData,
        config: &WeaponConfig,
    ) -> Option<Box<dyn WeaponEffect<A>>> {
        match *config {
            WeaponConfig::ForgedByTheGoldenMelody {
                state,
                counterpoint_active,
            } if state <= 2 => Some(Box::new(ForgedByTheGoldenMelodyEffect {
                state,
                counterpoint_active,
            })),
            _ => None,
        }
    }
}
