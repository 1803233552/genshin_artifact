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

pub struct WintersHeavyHeartEffect {
    cryo_count: usize,
    electro_count: usize,
    stellar_active: bool,
}

impl<A: Attribute> WeaponEffect<A> for WintersHeavyHeartEffect {
    fn apply(&self, data: &WeaponCommonData, attribute: &mut A) {
        let refine = data.refine.clamp(1, 5) as f64;
        let cryo_count = self.cryo_count.min(4) as f64;
        let electro_count = self.electro_count.min(4) as f64;

        if self.stellar_active {
            let count = (cryo_count + electro_count).min(4.0);
            attribute.set_value_by(
                AttributeName::ElementalMastery,
                "凝雪沉心：辉映·星烁",
                (15.0 + 5.0 * refine) * count,
            );
            attribute.set_value_by(
                AttributeName::EnhanceStellarGlimmerReaction,
                "凝雪沉心：辉映·星烁",
                (0.045 + 0.015 * refine) * count,
            );
        } else {
            attribute.set_value_by(
                AttributeName::ElementalMastery,
                "凝雪沉心：银染的血契",
                (18.0 + 6.0 * refine) * cryo_count,
            );
            attribute.add_atk_percentage(
                "凝雪沉心：银染的血契",
                (0.036 + 0.012 * refine) * electro_count,
            );
        }
    }
}

pub struct WintersHeavyHeart;

impl WeaponTrait for WintersHeavyHeart {
    const META_DATA: WeaponStaticData = WeaponStaticData {
        name: WeaponName::WintersHeavyHeart,
        internal_name: "Catalyst_WintersHeavyHeart",
        weapon_type: WeaponType::Catalyst,
        weapon_sub_stat: Some(WeaponSubStatFamily::CriticalDamage120),
        weapon_base: WeaponBaseATKFamily::ATK510,
        star: 4,
        #[cfg(not(target_family = "wasm"))]
        effect: Some(locale!(
            zh_cn: "队伍中每存在一位冰元素角色，元素精通提升24/30/36/42/48点；每存在一位雷元素角色，攻击力提升4.8%/6%/7.2%/8.4%/9.6%，至多计入4位角色。辉映·星烁：每存在一位冰或雷元素角色，元素精通提升20/25/30/35/40点，星烁反应伤害提升6%/7.5%/9%/10.5%/12%。",
            en: "For each Cryo character in the party, Elemental Mastery increases by 24/30/36/42/48. For each Electro character, ATK increases by 4.8%/6%/7.2%/8.4%/9.6%, counting up to 4 characters. Stellar Glimmer: For each Cryo or Electro character, Elemental Mastery increases by 20/25/30/35/40 and Stellar Glimmer DMG increases by 6%/7.5%/9%/10.5%/12%."
        )),
        #[cfg(not(target_family = "wasm"))]
        name_locale: locale!(zh_cn: "凝雪沉心", en: "Winter's Heavy Heart"),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG_DATA: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "cryo_count",
            title: locale!(zh_cn: "队伍冰元素角色数量", en: "Party Cryo Character Count"),
            config: ItemConfigType::Int { min: 0, max: 4, default: 2 },
        },
        ItemConfig {
            name: "electro_count",
            title: locale!(zh_cn: "队伍雷元素角色数量", en: "Party Electro Character Count"),
            config: ItemConfigType::Int { min: 0, max: 4, default: 0 },
        },
        ItemConfig {
            name: "stellar_active",
            title: locale!(zh_cn: "辉映·星烁", en: "Stellar Glimmer Mode"),
            config: ItemConfigType::Bool { default: true },
        },
    ]);

    fn get_effect<A: Attribute>(
        _: &CharacterCommonData,
        config: &WeaponConfig,
    ) -> Option<Box<dyn WeaponEffect<A>>> {
        match *config {
            WeaponConfig::WintersHeavyHeart {
                cryo_count,
                electro_count,
                stellar_active,
            } => Some(Box::new(WintersHeavyHeartEffect {
                cryo_count,
                electro_count,
                stellar_active,
            })),
            _ => None,
        }
    }
}