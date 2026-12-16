use crate::attribute::{Attribute, AttributeName};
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

pub struct SilverLightEffect {
    stacks: f64,
}

impl<A: Attribute> WeaponEffect<A> for SilverLightEffect {
    fn apply(&self, data: &WeaponCommonData, attribute: &mut A) {
        let refine = data.refine.clamp(1, 5) as f64;
        let stacks = self.stacks.clamp(0.0, 2.0);
        attribute.set_value_by(
            AttributeName::ElementalMastery,
            "银釭：翦霞照水",
            (39.0 + 13.0 * refine) * stacks,
        );
    }
}

pub struct SilverLight;

impl WeaponTrait for SilverLight {
    const META_DATA: WeaponStaticData = WeaponStaticData {
        name: WeaponName::SilverLight,
        internal_name: "Sword_SilverLight",
        weapon_type: WeaponType::Sword,
        weapon_sub_stat: Some(WeaponSubStatFamily::ATK90),
        weapon_base: WeaponBaseATKFamily::ATK510,
        star: 4,
        #[cfg(not(target_family = "wasm"))]
        effect: Some(locale!(
            zh_cn: "施放元素战技后的12秒内，元素精通提升52/65/78/91/104点，至多叠加2层，每层持续时间独立计算。",
            en: "Within 12s after casting an Elemental Skill, Elemental Mastery is increased by 52/65/78/91/104, stacking up to 2 times with independently calculated durations."
        )),
        #[cfg(not(target_family = "wasm"))]
        name_locale: locale!(zh_cn: "银釭", en: "Silver Light"),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG_DATA: Option<&'static [ItemConfig]> = Some(&[ItemConfig {
        name: "stacks",
        title: locale!(zh_cn: "效果层数", en: "Effect Stacks"),
        config: ItemConfigType::Float {
            min: 0.0,
            max: 2.0,
            default: 2.0,
        },
    }]);

    fn get_effect<A: Attribute>(
        _: &CharacterCommonData,
        config: &WeaponConfig,
    ) -> Option<Box<dyn WeaponEffect<A>>> {
        match *config {
            WeaponConfig::SilverLight { stacks } => {
                Some(Box::new(SilverLightEffect { stacks }))
            }
            _ => None,
        }
    }
}