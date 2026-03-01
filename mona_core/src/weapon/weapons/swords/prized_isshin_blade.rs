use crate::attribute::{Attribute, AttributeName};
use crate::character::character_common_data::CharacterCommonData;
use crate::common::i18n::locale;
use crate::common::WeaponType;
use crate::weapon::weapon_common_data::WeaponCommonData;
use crate::weapon::weapon_effect::WeaponEffect;
use crate::weapon::weapon_static_data::WeaponStaticData;
use crate::weapon::weapon_trait::WeaponTrait;
use crate::weapon::{WeaponConfig, WeaponName};
use crate::weapon::weapon_base_atk::WeaponBaseATKFamily;
use crate::weapon::weapon_sub_stat::WeaponSubStatFamily;

pub struct PrizedIsshinBladeEffect;

impl<A: Attribute> WeaponEffect<A> for PrizedIsshinBladeEffect {
    fn apply(&self, _data: &WeaponCommonData, attribute: &mut A) {
        // 装备该武器的角色造成的伤害降低50%
        attribute.set_value_by(AttributeName::BonusBase, "「一心传」名刀被动", -0.5);
    }
}

pub struct PrizedIsshinBlade;

impl WeaponTrait for PrizedIsshinBlade {
    const META_DATA: WeaponStaticData = WeaponStaticData {
        name: WeaponName::PrizedIsshinBlade,
        internal_name: "Sword_Isshin_Prized",
        weapon_type: WeaponType::Sword,
        weapon_sub_stat: Some(WeaponSubStatFamily::ATK90),
        weapon_base: WeaponBaseATKFamily::ATK510,
        star: 4,
        #[cfg(not(target_family = "wasm"))]
        effect: Some(locale!(
            zh_cn: "普通攻击、重击或下落攻击命中敌人时，将释放祟灵，造成180%攻击力的范围伤害，并且恢复等同于攻击力100%的生命值。该效果每8秒至多触发一次；装备该武器的角色造成的伤害降低50%。",
            en: "When a Normal, Charged, or Plunging Attack hits an opponent, it will release a spirit, dealing AoE DMG equal to 180% of ATK and restoring HP equal to 100% of ATK. This effect can occur once every 8s. DMG dealt by the character equipping this weapon is decreased by 50%."
        )),
        #[cfg(not(target_family = "wasm"))]
        name_locale: locale!(
            zh_cn: "「一心传」名刀",
            en: "Prized Isshin Blade"
        )
    };

    fn get_effect<A: Attribute>(_character: &CharacterCommonData, _config: &WeaponConfig) -> Option<Box<dyn WeaponEffect<A>>> {
        Some(Box::new(PrizedIsshinBladeEffect))
    }
}
