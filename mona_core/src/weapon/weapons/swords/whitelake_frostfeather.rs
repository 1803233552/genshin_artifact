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

pub struct WhitelakeFrostfeatherEffect {
    stack: f64,
}

impl<A: Attribute> WeaponEffect<A> for WhitelakeFrostfeatherEffect {
    fn apply(&self, data: &WeaponCommonData, attribute: &mut A) {
        let refine = data.refine.min(5) as f64;
        let stack = self.stack.clamp(0.0, 3.0);
        attribute.add_atk_percentage("白湖冬羽被动", (0.06 + 0.02 * refine) * stack);
        if (stack - 3.0).abs() < f64::EPSILON {
            let critical_damage = 0.35 + 0.15 * refine;
            attribute.set_value_by(
                AttributeName::CriticalDamageStellarConduct,
                "白湖冬羽被动",
                critical_damage,
            );
            attribute.set_value_by(
                AttributeName::CriticalDamageStellarSwirl,
                "白湖冬羽被动",
                critical_damage,
            );
        }
    }
}

pub struct WhitelakeFrostfeather;

impl WeaponTrait for WhitelakeFrostfeather {
    const META_DATA: WeaponStaticData = WeaponStaticData {
        name: WeaponName::WhitelakeFrostfeather,
        internal_name: "Sword_WhitelakeFrostfeather",
        weapon_type: WeaponType::Sword,
        weapon_sub_stat: Some(WeaponSubStatFamily::CriticalRate48),
        weapon_base: WeaponBaseATKFamily::ATK674,
        star: 5,
        #[cfg(not(target_family = "wasm"))]
        effect: Some(locale!(
            zh_cn: "元素战技命中敌人后获得8秒效果，每层使攻击力提升8%/10%/12%/14%/16%，至多3层且每层独立计时。3层时，星烁反应暴击伤害提升50%/65%/80%/95%/110%；触发星烁反应或造成星烁反应伤害时恢复4/4.5/5/5.5/6点元素能量，每3.5秒至多触发一次，处于队伍后台也能触发。",
            en: "After an Elemental Skill hits an opponent, gain an 8s effect that increases ATK by 8%/10%/12%/14%/16% per stack, up to 3 independently timed stacks. At 3 stacks, Stellar Glimmer reaction CRIT DMG increases by 50%/65%/80%/95%/110%. Triggering or dealing Stellar Glimmer reaction DMG restores 4/4.5/5/5.5/6 Energy once every 3.5s, even while off-field."
        )),
        #[cfg(not(target_family = "wasm"))]
        name_locale: locale!(zh_cn: "白湖冬羽", en: "Whitelake Frostfeather"),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG_DATA: Option<&'static [ItemConfig]> = Some(&[ItemConfig {
        name: "stack",
        title: locale!(zh_cn: "效果层数", en: "Effect Stacks"),
        config: ItemConfigType::Float {
            min: 0.0,
            max: 3.0,
            default: 3.0,
        },
    }]);

    fn get_effect<A: Attribute>(
        _: &CharacterCommonData,
        config: &WeaponConfig,
    ) -> Option<Box<dyn WeaponEffect<A>>> {
        match *config {
            WeaponConfig::WhitelakeFrostfeather { stack } => {
                Some(Box::new(WhitelakeFrostfeatherEffect { stack }))
            }
            _ => None,
        }
    }
}
