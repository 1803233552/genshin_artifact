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

pub struct SilverdawnEffect {
    active: bool,
}

impl<A: Attribute> WeaponEffect<A> for SilverdawnEffect {
    fn apply(&self, data: &WeaponCommonData, attribute: &mut A) {
        if !self.active {
            return;
        }
        let refine = data.refine.clamp(1, 5) as f64;
        let bonus = 0.40 + 0.12 * (refine - 1.0);
        attribute.add_atk_percentage("银昼：致白星的序礼", bonus);
        attribute.set_value_by(AttributeName::CriticalDamageStellarConduct, "银昼：致白星的序礼", bonus);
        attribute.set_value_by(AttributeName::CriticalDamageStellarSwirl, "银昼：致白星的序礼", bonus);
    }
}

pub struct Silverdawn;

impl WeaponTrait for Silverdawn {
    const META_DATA: WeaponStaticData = WeaponStaticData {
        name: WeaponName::Silverdawn,
        internal_name: "Bow_Silverdawn",
        weapon_type: WeaponType::Bow,
        weapon_sub_stat: Some(WeaponSubStatFamily::CriticalDamage96),
        weapon_base: WeaponBaseATKFamily::ATK674,
        star: 5,
        #[cfg(not(target_family = "wasm"))]
        effect: Some(locale!(
            zh_cn: "装备者施放元素战技或元素爆发时，获得「白冕的遗礼」：攻击力提升40%/52%/64%/76%/88%，星烁反应的暴击伤害提升40%/52%/64%/76%/88%，持续6秒。持续期间，装备者触发星烁反应或造成星烁反应伤害时，会使该效果的持续时间延长3秒，每次效果持续期间至多触发8次，每0.1秒至多触发一次；此外，装备者触发星烁反应或造成星烁反应伤害时，还会为装备者恢复10/10.5/11/11.5/12点元素能量，每18秒至多触发一次。装备者处于队伍后台时，依然能触发上述效果。",
            en: "The equipping character gains White Crown's Bequest for 6s after using an Elemental Skill or Elemental Burst, increasing their ATK by 40%/52%/64%/76%/88% and Stellar Glimmer reaction CRIT DMG by 40%/52%/64%/76%/88%. Its duration is extended by 3s when the equipping character triggers a Stellar Glimmer reaction or deals Stellar Glimmer reaction DMG while White Crown's Bequest is active. This extension can occur once every 0.1s, up to 8 times per instance of White Crown's Bequest. Additionally, the equipping character regenerates 10/10.5/11/11.5/12 Elemental Energy when they trigger a Stellar Glimmer reaction or deal Stellar Glimmer reaction DMG, up to once every 18s. These effects can be triggered even when the equipping character is off-field."
        )),
        #[cfg(not(target_family = "wasm"))]
        name_locale: locale!(zh_cn: "银昼", en: "Silverdawn"),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG_DATA: Option<&'static [ItemConfig]> = Some(&[ItemConfig {
        name: "active",
        title: locale!(zh_cn: "「白冕的遗礼」生效", en: "White Crown's Bequest Active"),
        config: ItemConfigType::Bool { default: true },
    }]);

    fn get_effect<A: Attribute>(
        _: &CharacterCommonData,
        config: &WeaponConfig,
    ) -> Option<Box<dyn WeaponEffect<A>>> {
        match *config {
            WeaponConfig::Silverdawn { active } => Some(Box::new(SilverdawnEffect { active })),
            _ => None,
        }
    }
}
