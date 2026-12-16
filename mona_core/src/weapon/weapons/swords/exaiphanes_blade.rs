use crate::attribute::{Attribute, AttributeCommon, AttributeName};
use crate::character::character_common_data::CharacterCommonData;
use crate::character::CharacterName;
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

pub struct ExaiphanesBladeEffect {
    active: bool,
    resonated_elements: usize,
}

impl<A: Attribute> WeaponEffect<A> for ExaiphanesBladeEffect {
    fn apply(&self, data: &WeaponCommonData, attribute: &mut A) {
        let refine = data.refine.clamp(1, 5);
        if refine >= 2 {
            attribute.set_value_by(
                AttributeName::CriticalDamageBase,
                "星锋剑被动：元素共鸣",
                0.06 * self.resonated_elements.min(7) as f64,
            );
        }
        if self.active {
            let bonus = match refine {
                1 => 0.16,
                2 => 0.20,
                3 => 0.24,
                4 => 0.32,
                _ => 0.40,
            };
            attribute.add_atk_percentage("星锋剑被动", bonus);
        }
    }
}

pub struct ExaiphanesBlade;

impl WeaponTrait for ExaiphanesBlade {
    const META_DATA: WeaponStaticData = WeaponStaticData {
        name: WeaponName::ExaiphanesBlade,
        internal_name: "Sword_ExaiphanesBlade",
        weapon_type: WeaponType::Sword,
        weapon_sub_stat: Some(WeaponSubStatFamily::CriticalRate72),
        weapon_base: WeaponBaseATKFamily::ATK608,
        star: 5,
        #[cfg(not(target_family = "wasm"))]
        effect: Some(locale!(
            zh_cn: "仅旅行者与奇偶装备时生效：精炼2阶起，每与一种元素完成共鸣，暴击伤害提升6%。命中敌人后8秒内，攻击力提升16%/20%/24%/32%/40%，并恢复3/3/5/5/5点元素能量；每5秒至多触发一次，处于队伍后台也能触发。",
            en: "Only effective when equipped by the Traveler or Manekina: From Refinement Rank 2 onward, CRIT DMG increases by 6% for every Element resonated with. After hitting an opponent, ATK increases by 16%/20%/24%/32%/40% for 8s and 3/3/5/5/5 Elemental Energy is restored. This can trigger once every 5s, even while off-field."
        )),
        #[cfg(not(target_family = "wasm"))]
        name_locale: locale!(zh_cn: "星锋剑", en: "Exaiphanes Blade"),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG_DATA: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "active",
            title: locale!(zh_cn: "命中后效果", en: "Post-Hit Effect"),
            config: ItemConfigType::Bool { default: true },
        },
        ItemConfig {
            name: "resonated_elements",
            title: locale!(zh_cn: "已共鸣元素数量", en: "Resonated Element Count"),
            config: ItemConfigType::Int {
                min: 0,
                max: 7,
                default: 7,
            },
        },
    ]);

    fn get_effect<A: Attribute>(
        character: &CharacterCommonData,
        config: &WeaponConfig,
    ) -> Option<Box<dyn WeaponEffect<A>>> {
        let is_traveler = matches!(
            character.name,
            CharacterName::AetherAnemo
                | CharacterName::AetherCryo
                | CharacterName::AetherDendro
                | CharacterName::AetherElectro
                | CharacterName::AetherGeo
                | CharacterName::AetherHydro
                | CharacterName::AetherPyro
                | CharacterName::ManekinaAnemo
                | CharacterName::ManekinaCryo
                | CharacterName::ManekinaDendro
                | CharacterName::ManekinaElectro
                | CharacterName::ManekinaGeo
                | CharacterName::ManekinaHydro
                | CharacterName::ManekinaPyro
        );
        if !is_traveler {
            return None;
        }
        match *config {
            WeaponConfig::ExaiphanesBlade {
                active,
                resonated_elements,
            } => Some(Box::new(ExaiphanesBladeEffect {
                active,
                resonated_elements,
            })),
            _ => None,
        }
    }
}
