use crate::attribute::{Attribute, AttributeName, AttributeCommon};
use crate::character::character_common_data::CharacterCommonData;
use crate::common::item_config_type::{ItemConfig, ItemConfigType};
use crate::common::WeaponType;
use crate::weapon::weapon_base_atk::WeaponBaseATKFamily;
use crate::weapon::weapon_common_data::WeaponCommonData;
use crate::weapon::weapon_effect::WeaponEffect;
use crate::weapon::weapon_static_data::WeaponStaticData;
use crate::weapon::weapon_sub_stat::WeaponSubStatFamily;
use crate::weapon::{WeaponConfig, WeaponName};
use crate::weapon::weapon_trait::WeaponTrait;

pub struct GestOfTheMightyWolfEffect {
    stack: f64,
    ritual_active: bool,
}

impl GestOfTheMightyWolfEffect {
    pub fn new(config: &WeaponConfig) -> GestOfTheMightyWolfEffect {
        match *config {
            WeaponConfig::GestOfTheMightyWolf { stack, ritual_active } => GestOfTheMightyWolfEffect {
                stack,
                ritual_active,
            },
            _ => GestOfTheMightyWolfEffect {
                stack: 0.0,
                ritual_active: false,
            }
        }
    }
}

impl<T: Attribute> WeaponEffect<T> for GestOfTheMightyWolfEffect {
    fn apply(&self, data: &WeaponCommonData, attribute: &mut T) {
        let refine = data.refine as f64;
        let bonus_per_stack = 0.055 + refine * 0.02;
        let key = "狼的武功歌被动";

        attribute.set_value_by(AttributeName::BonusBase, key, bonus_per_stack * self.stack);
        if self.ritual_active {
            attribute.set_value_by(AttributeName::CriticalDamageBase, key, bonus_per_stack * self.stack);
        }
    }
}

pub struct GestOfTheMightyWolf;

impl WeaponTrait for GestOfTheMightyWolf {
    const META_DATA: WeaponStaticData = WeaponStaticData {
        name: WeaponName::GestOfTheMightyWolf,
        internal_name: "Claymore_Ravenwood",
        weapon_type: WeaponType::Claymore,
        weapon_sub_stat: Some(WeaponSubStatFamily::CriticalRate72),
        weapon_base: WeaponBaseATKFamily::ATK608,
        star: 5,
        #[cfg(not(target_family = "wasm"))]
        effect: Some(crate::common::i18n::locale!(
            zh_cn: "攻击速度提升10%。普通攻击命中敌人/施放元素战技/开始重击时，装备者将分别获得1/2/2层「四风诗系」：造成的伤害提升<span style=\"color: #409EFF;\">7.5%-9.5%-11.5%-13.5%-15.5%</span>，该效果持续4秒，至多叠加4次，每0.01秒至多触发一次。此外，队伍拥有「魔导·秘仪」效果时，每层「四风诗系」还会使装备者的暴击伤害提高<span style=\"color: #409EFF;\">7.5%-9.5%-11.5%-13.5%-15.5%</span>。",
            en: "ATK Speed increased by 10%. On Normal Attack hit/Elemental Skill/start of Charged Attack, obtain 1/2/2 stacks of \"Four Winds Poetry\": Increases DMG by <span style=\"color: #409EFF;\">7.5%-9.5%-11.5%-13.5%-15.5%</span> for 4s, max 4 stacks. If the party has \"Magic Ritual\" effect, each stack also increases CRIT DMG by <span style=\"color: #409EFF;\">7.5%-9.5%-11.5%-13.5%-15.5%</span>."
        )),
        #[cfg(not(target_family = "wasm"))]
        name_locale: crate::common::i18n::locale!(
            zh_cn: "狼的武功歌",
            en: "Gest of the Mighty Wolf"
        )
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG_DATA: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "stack",
            title: crate::common::i18n::locale!(zh_cn: "「四风诗系」层数", en: "Four Winds Poetry Stacks"),
            config: ItemConfigType::Float { min: 0.0, max: 4.0, default: 4.0 }
        },
        ItemConfig {
            name: "ritual_active",
            title: crate::common::i18n::locale!(zh_cn: "「魔导·秘仪」激活", en: "Magic Ritual Active"),
            config: ItemConfigType::Bool { default: true }
        }
    ]);

    fn get_effect<A: Attribute>(_character: &CharacterCommonData, config: &WeaponConfig) -> Option<Box<dyn WeaponEffect<A>>> {
        Some(Box::new(GestOfTheMightyWolfEffect::new(config)))
    }
}
