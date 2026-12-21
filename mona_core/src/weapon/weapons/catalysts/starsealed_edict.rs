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

pub struct StarsealedEdictEffect {
    stacks: f64,
    active: bool,
    radiance: bool,
}

impl<A: Attribute> WeaponEffect<A> for StarsealedEdictEffect {
    fn apply(&self, data: &WeaponCommonData, attribute: &mut A) {
        let refine = data.refine.clamp(1, 5) as f64;
        attribute.set_value_by(
            AttributeName::CriticalDamageBase,
            "秘星典谕：辰星的流迹（暴击伤害）",
            0.24 + 0.06 * (refine - 1.0),
        );
        if !self.active {
            return;
        }
        let base_em = 48.0 + 12.0 * (refine - 1.0);
        let per_stack = 24.0 + 6.0 * (refine - 1.0);
        let stacks = self.stacks.clamp(0.0, 3.0);
        attribute.set_value_by(
            AttributeName::ElementalMastery,
            "秘星典谕：晶质调合",
            base_em + per_stack * stacks,
        );
        if self.radiance && stacks > 0.0 {
            attribute.set_value_by(
                AttributeName::CriticalDamageStellarConduct,
                "秘星典谕：辉映·星超导",
                (0.12 + 0.03 * (refine - 1.0)) * stacks,
            );
        }
    }
}

pub struct StarsealedEdict;

impl WeaponTrait for StarsealedEdict {
    const META_DATA: WeaponStaticData = WeaponStaticData {
        name: WeaponName::StarsealedEdict,
        internal_name: "Catalyst_StarsealedEdict",
        weapon_type: WeaponType::Catalyst,
        weapon_sub_stat: Some(WeaponSubStatFamily::CriticalDamage192),
        weapon_base: WeaponBaseATKFamily::ATK542,
        star: 5,
        #[cfg(not(target_family = "wasm"))]
        effect: Some(locale!(
            zh_cn: "暴击伤害提升24%/30%/36%/42%/48%。施放元素战技时，装备者获得「晶质调合」效果：元素精通提升48/60/72/84/96点，持续20秒；持续期间，队伍中附近的角色触发元素反应时，装备者还会获得一层「炬中法度」，使元素精通进一步提升24/30/36/42/48点，该效果至多叠加3层，持续至「晶质调合」效果结束或再次施放元素战技。辉映·星超导：每层「炬中法度」还会使装备者造成的星超导反应伤害的暴击伤害提升12%/15%/18%/21%/24%。装备者处于队伍后台时，依然能触发上述效果。",
            en: "Increases CRIT DMG by 24%/30%/36%/42%/48%. The equipping character gains the Crystal Compounding effect when they use their Elemental Skill, increasing Elemental Mastery by 48/60/72/84/96 for 20s. During this time, the equipping character gains a Law of Combustion stack when a nearby party member triggers an Elemental Reaction. Each stack increases Elemental Mastery by an additional 24/30/36/42/48. Max 3 stacks. These stacks last until Crystal Compounding ends or the equipping character uses their Elemental Skill again. Radiance: Stellar-Conduct: Each Law of Combustion stack also increases the equipping character's Stellar-Conduct CRIT DMG by 12%/15%/18%/21%/24%. These effects can be triggered even when the equipping character is off-field."
        )),
        #[cfg(not(target_family = "wasm"))]
        name_locale: locale!(zh_cn: "秘星典谕", en: "Starsealed Edict"),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG_DATA: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "active",
            title: locale!(zh_cn: "「晶质调合」生效", en: "Crystal Compounding Active"),
            config: ItemConfigType::Bool { default: true },
        },
        ItemConfig {
            name: "stacks",
            title: locale!(zh_cn: "「炬中法度」层数（0-3）", en: "Law of Combustion Stacks (0-3)"),
            config: ItemConfigType::Float { min: 0.0, max: 3.0, default: 3.0 },
        },
        ItemConfig {
            name: "radiance",
            title: locale!(zh_cn: "辉映·星超导状态", en: "Radiance: Stellar-Conduct"),
            config: ItemConfigType::Bool { default: false },
        },
    ]);

    fn get_effect<A: Attribute>(
        _: &CharacterCommonData,
        config: &WeaponConfig,
    ) -> Option<Box<dyn WeaponEffect<A>>> {
        match *config {
            WeaponConfig::StarsealedEdict { stacks, active, radiance } => {
                Some(Box::new(StarsealedEdictEffect { stacks, active, radiance }))
            }
            _ => None,
        }
    }
}
