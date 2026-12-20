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

pub struct JadeVistaEffect {
    same_count: usize,
    diff_count: usize,
}

impl<A: Attribute> WeaponEffect<A> for JadeVistaEffect {
    fn apply(&self, data: &WeaponCommonData, attribute: &mut A) {
        let refine = data.refine.min(5) as f64;
        let same = self.same_count.min(3);
        let diff = self.diff_count.min(3 - same);
        attribute.set_value_by(
            AttributeName::ElementalMastery,
            "悬黎千钧被动",
            (48.0 + 16.0 * refine) * same as f64,
        );
        attribute.add_atk_percentage("悬黎千钧被动", (0.09 + 0.03 * refine) * diff as f64);
    }
}

pub struct JadeVista;

impl WeaponTrait for JadeVista {
    const META_DATA: WeaponStaticData = WeaponStaticData {
        name: WeaponName::JadeVista,
        internal_name: "Bow_JadeVista",
        weapon_type: WeaponType::Bow,
        weapon_sub_stat: Some(WeaponSubStatFamily::CriticalRate60),
        weapon_base: WeaponBaseATKFamily::ATK510,
        star: 4,
        #[cfg(not(target_family = "wasm"))]
        effect: Some(locale!(
            zh_cn: "依据队伍成员元素类型获得至多3层效果。同元素角色优先计数：每名与装备者元素类型相同的角色使元素精通提升64/80/96/112/128点；每名元素类型不同的角色使攻击力提升12%/15%/18%/21%/24%。",
            en: "Gain up to 3 stacks based on party members' Elemental Types, prioritizing matching Elements. Each character sharing the wielder's Elemental Type increases Elemental Mastery by 64/80/96/112/128, while each character of a different Elemental Type increases ATK by 12%/15%/18%/21%/24%."
        )),
        #[cfg(not(target_family = "wasm"))]
        name_locale: locale!(zh_cn: "悬黎千钧", en: "Jade Vista"),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG_DATA: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "same_count",
            title: locale!(zh_cn: "同元素角色数", en: "Same-Element Count"),
            config: ItemConfigType::Int {
                min: 0,
                max: 3,
                default: 1,
            },
        },
        ItemConfig {
            name: "diff_count",
            title: locale!(zh_cn: "异元素角色数", en: "Different-Element Count"),
            config: ItemConfigType::Int {
                min: 0,
                max: 3,
                default: 2,
            },
        },
    ]);

    fn get_effect<A: Attribute>(
        _: &CharacterCommonData,
        config: &WeaponConfig,
    ) -> Option<Box<dyn WeaponEffect<A>>> {
        match *config {
            WeaponConfig::JadeVista {
                same_count,
                diff_count,
            } => Some(Box::new(JadeVistaEffect {
                same_count,
                diff_count,
            })),
            _ => None,
        }
    }
}
