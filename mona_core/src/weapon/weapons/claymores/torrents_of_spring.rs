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

pub struct TorrentsOfSpringEffect {
    active: bool,
    enhanced: bool,
}

impl<A: Attribute> WeaponEffect<A> for TorrentsOfSpringEffect {
    fn apply(&self, data: &WeaponCommonData, attribute: &mut A) {
        let refine = data.refine.clamp(1, 5) as f64;
        let atk_bonus = 0.16 + 0.04 * (refine - 1.0);
        let conduct_bonus = 0.20 + 0.05 * (refine - 1.0);

        // 装备者攻击力提升 16%/20%/24%/28%/32%。
        attribute.add_atk_percentage("春潮：破浪的雷响（基础）", atk_bonus);

        if self.active {
            // 获得「侍者的律准」：当前场上角色星超导反应伤害提升。
            attribute.set_value_by(
                AttributeName::EnhanceStellarConduct,
                "春潮：破浪的雷响（侍者的律准）",
                conduct_bonus,
            );
        }
        if self.enhanced {
            // 强化：装备者攻击力进一步提升，且星超导反应伤害进一步提升。
            attribute.add_atk_percentage("春潮：破浪的雷响（强化）", atk_bonus);
            attribute.set_value_by(
                AttributeName::EnhanceStellarConduct,
                "春潮：破浪的雷响（强化）",
                if self.active { conduct_bonus * 2.0 } else { conduct_bonus },
            );
        }
    }
}

pub struct TorrentsOfSpring;

impl WeaponTrait for TorrentsOfSpring {
    const META_DATA: WeaponStaticData = WeaponStaticData {
        name: WeaponName::TorrentsOfSpring,
        internal_name: "Claymore_TorrentsOfSpring",
        weapon_type: WeaponType::Claymore,
        weapon_sub_stat: Some(WeaponSubStatFamily::ATK36),
        weapon_base: WeaponBaseATKFamily::ATK741,
        star: 5,
        #[cfg(not(target_family = "wasm"))]
        effect: Some(locale!(
            zh_cn: "装备者的攻击力提升16%/20%/24%/28%/32%。装备者元素类型为雷元素的攻击命中敌人时，将获得「侍者的律准」，持续15秒：队伍中当前场上角色造成的星超导反应伤害提升20%/25%/30%/35%/40%。效果持续期间，装备者触发星超导反应或视为造成星超导反应伤害的攻击命中敌人时，上述效果将获得强化：装备者的攻击力进一步提升16%/20%/24%/28%/32%，且队伍中当前场上角色造成的星超导反应伤害进一步提升20%/25%/30%/35%/40%。装备者处于队伍后台时，依然能触发上述效果。",
            en: "The equipping character's ATK is increased by 16%/20%/24%/28%/32%. When their Electro attacks hit opponents, they gain Attendant's Measure for 15s: the Stellar-Conduct reaction DMG dealt by the active party member is increased by 20%/25%/30%/35%/40%. While this effect is active, hits from the equipping character's attacks that trigger Stellar-Conduct or are considered to deal Stellar-Conduct reaction DMG enhance the effect, granting the equipping character an additional 16%/20%/24%/28%/32% ATK and the active party member an additional 20%/25%/30%/35%/40% Stellar-Conduct reaction DMG bonus. These effects can be triggered even when the equipping character is off-field."
        )),
        #[cfg(not(target_family = "wasm"))]
        name_locale: locale!(zh_cn: "春潮", en: "Torrents of Spring"),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG_DATA: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "active",
            title: locale!(zh_cn: "「侍者的律准」生效", en: "Attendant's Measure Active"),
            config: ItemConfigType::Bool { default: true },
        },
        ItemConfig {
            name: "enhanced",
            title: locale!(zh_cn: "「侍者的律准」强化生效", en: "Attendant's Measure Enhanced"),
            config: ItemConfigType::Bool { default: true },
        },
    ]);

    fn get_effect<A: Attribute>(
        _: &CharacterCommonData,
        config: &WeaponConfig,
    ) -> Option<Box<dyn WeaponEffect<A>>> {
        match *config {
            WeaponConfig::TorrentsOfSpring { active, enhanced } => {
                Some(Box::new(TorrentsOfSpringEffect { active, enhanced }))
            }
            _ => None,
        }
    }
}
