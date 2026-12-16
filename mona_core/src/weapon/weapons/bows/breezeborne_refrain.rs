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

pub struct BreezeborneRefrainEffect {
    pure_hymn_stacks: f64,
    death_poison_active: bool,
}

impl<A: Attribute> WeaponEffect<A> for BreezeborneRefrainEffect {
    fn apply(&self, data: &WeaponCommonData, attribute: &mut A) {
        let refine = data.refine.clamp(1, 5) as f64;
        attribute.set_value_by(
            AttributeName::Recharge,
            "柔风游弦：蝰蛇的谣歌",
            0.15 + 0.05 * refine,
        );
        if self.death_poison_active {
            attribute.set_value_by(
                AttributeName::EnhanceStellarGlimmerReaction,
                "柔风游弦：蛇信的死毒",
                0.18 + 0.06 * refine,
            );
        } else {
            let _ = self.pure_hymn_stacks.clamp(0.0, 3.0);
        }
    }
}

pub struct BreezeborneRefrain;

impl WeaponTrait for BreezeborneRefrain {
    const META_DATA: WeaponStaticData = WeaponStaticData {
        name: WeaponName::BreezeborneRefrain,
        internal_name: "Bow_BreezeborneRefrain",
        weapon_type: WeaponType::Bow,
        weapon_sub_stat: Some(WeaponSubStatFamily::CriticalRate60),
        weapon_base: WeaponBaseATKFamily::ATK510,
        star: 4,
        #[cfg(not(target_family = "wasm"))]
        effect: Some(locale!(
            zh_cn: "元素充能效率提升20%/25%/30%/35%/40%。装备者的元素战技或元素爆发命中敌人时获得一层「纯净者的圣咏」，至多叠加3层，每0.03秒至多获得一层；叠加至3层时清除所有圣咏并获得「蛇信的死毒」，使队伍中附近所有角色造成的星烁反应伤害提升24%/30%/36%/42%/48%，持续12秒，期间无法再次获得圣咏。装备者处于队伍后台时依然能触发上述效果。",
            en: "Energy Recharge is increased by 20%/25%/30%/35%/40%. When the equipping character's Elemental Skill or Burst hits an opponent, they gain one stack of Pure Hymn, up to 3 stacks, once every 0.03s. At 3 stacks, all Pure Hymn stacks are cleared and Death Poison is gained, increasing nearby party members' Stellar Glimmer DMG by 24%/30%/36%/42%/48% for 12s; Pure Hymn cannot be gained during this time. These effects can trigger while the equipping character is off-field."
        )),
        #[cfg(not(target_family = "wasm"))]
        name_locale: locale!(zh_cn: "柔风游弦", en: "Breezeborne Refrain"),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG_DATA: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "pure_hymn_stacks",
            title: locale!(zh_cn: "「纯净者的圣咏」层数", en: "Pure Hymn Stacks"),
            config: ItemConfigType::Float { min: 0.0, max: 3.0, default: 3.0 },
        },
        ItemConfig {
            name: "death_poison_active",
            title: locale!(zh_cn: "「蛇信的死毒」", en: "Death Poison"),
            config: ItemConfigType::Bool { default: true },
        },
    ]);

    fn get_effect<A: Attribute>(
        _: &CharacterCommonData,
        config: &WeaponConfig,
    ) -> Option<Box<dyn WeaponEffect<A>>> {
        match *config {
            WeaponConfig::BreezeborneRefrain { pure_hymn_stacks, death_poison_active } => {
                Some(Box::new(BreezeborneRefrainEffect { pure_hymn_stacks, death_poison_active }))
            }
            _ => None,
        }
    }
}