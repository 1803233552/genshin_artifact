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

pub struct NewBoughEffect {
    stacks: f64,
    stellar_active: bool,
}

impl<A: Attribute> WeaponEffect<A> for NewBoughEffect {
    fn apply(&self, data: &WeaponCommonData, attribute: &mut A) {
        let refine = data.refine.clamp(1, 5) as f64;
        let stacks = self.stacks.clamp(0.0, 3.0);
        if self.stellar_active {
            attribute.add_atk_percentage("新枝：辉映·星烁", (0.045 + 0.015 * refine) * stacks);
            attribute.set_value_by(
                AttributeName::EnhanceStellarGlimmerReaction,
                "新枝：辉映·星烁",
                (0.06 + 0.02 * refine) * stacks,
            );
        } else {
            attribute.add_atk_percentage("新枝：蓊郁", (0.03 + 0.01 * refine) * stacks);
            attribute.set_value_by(
                AttributeName::ElementalMastery,
                "新枝：蓊郁",
                (15.0 + 5.0 * refine) * stacks,
            );
        }
    }
}

pub struct NewBough;

impl WeaponTrait for NewBough {
    const META_DATA: WeaponStaticData = WeaponStaticData {
        name: WeaponName::NewBough,
        internal_name: "Sword_NewBough",
        weapon_type: WeaponType::Sword,
        weapon_sub_stat: Some(WeaponSubStatFamily::CriticalDamage120),
        weapon_base: WeaponBaseATKFamily::ATK510,
        star: 4,
        #[cfg(not(target_family = "wasm"))]
        effect: Some(locale!(
            zh_cn: "施放元素战技后的12秒内，装备者攻击命中敌人时获得「蓊郁」：每层攻击力提升4%/5%/6%/7%/8%、元素精通提升20/25/30/35/40点，持续6秒，至多叠加3层，每1秒至多触发一次；装备者处于队伍后台时依然能触发。辉映·星烁：「蓊郁」效果改为每层攻击力提升6%/7.5%/9%/10.5%/12%，并使装备者造成的星烁反应伤害提升8%/10%/12%/14%/16%。",
            en: "For 12s after using an Elemental Skill, the equipping character's attacks hitting opponents grant Verdure: each stack increases ATK by 4%/5%/6%/7%/8% and Elemental Mastery by 20/25/30/35/40 for 6s, up to 3 stacks. This can trigger once every 1s, even when the equipping character is off-field. Stellar Glimmer: Each Verdure stack instead increases ATK by 6%/7.5%/9%/10.5%/12%, and the equipping character's Stellar Glimmer DMG is increased by 8%/10%/12%/14%/16%."
        )),
        #[cfg(not(target_family = "wasm"))]
        name_locale: locale!(zh_cn: "新枝", en: "New Bough"),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG_DATA: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "stacks",
            title: locale!(zh_cn: "「蓊郁」层数", en: "Verdure Stacks"),
            config: ItemConfigType::Float { min: 0.0, max: 3.0, default: 3.0 },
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
            WeaponConfig::NewBough { stacks, stellar_active } => {
                Some(Box::new(NewBoughEffect { stacks, stellar_active }))
            }
            _ => None,
        }
    }
}