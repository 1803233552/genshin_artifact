use crate::attribute::{Attribute, AttributeCommon};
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

pub struct BlazingLionfangEffect {
    active: bool,
}

impl<A: Attribute> WeaponEffect<A> for BlazingLionfangEffect {
    fn apply(&self, data: &WeaponCommonData, attribute: &mut A) {
        if !self.active {
            return;
        }
        let refine = data.refine.clamp(1, 5) as f64;
        attribute.add_atk_percentage("炎烈狮牙：共愿的盟誓之歌", 0.20 + 0.05 * (refine - 1.0));
    }
}

pub struct BlazingLionfang;

impl WeaponTrait for BlazingLionfang {
    const META_DATA: WeaponStaticData = WeaponStaticData {
        name: WeaponName::BlazingLionfang,
        internal_name: "Claymore_BlazingLionfang",
        weapon_type: WeaponType::Claymore,
        weapon_sub_stat: Some(WeaponSubStatFamily::Recharge100),
        weapon_base: WeaponBaseATKFamily::ATK510,
        star: 4,
        #[cfg(not(target_family = "wasm"))]
        effect: Some(locale!(
            zh_cn: "装备者处于队伍后台至少5秒后，获得「焕生星火」效果：攻击力提升20%/25%/30%/35%/40%；在战斗状态下，切换上场时会对附近的敌人造成相当于装备者攻击力280%/350%/420%/490%/560%的范围伤害，该效果每14秒至多触发一次。不处于队伍后台超过10秒后，「焕生星火」效果将会移除。",
            en: "After the equipping character has been off-field for at least 5s, they gain the Revitalizing Spark effect: ATK is increased by 20%/25%/30%/35%/40%. Switching them on-field while in combat will deal AoE DMG to nearby opponents equal to 280%/350%/420%/490%/560% of the equipping character's ATK, and this can be triggered once every 14s. The Revitalizing Spark effect will be canceled after the character has been on-field for more than 10s."
        )),
        #[cfg(not(target_family = "wasm"))]
        name_locale: locale!(zh_cn: "炎烈狮牙", en: "Blazing Lionfang"),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG_DATA: Option<&'static [ItemConfig]> = Some(&[ItemConfig {
        name: "active",
        title: locale!(zh_cn: "「焕生星火」生效（后台至少5秒）", en: "Revitalizing Spark Active (Off-field ≥ 5s)"),
        config: ItemConfigType::Bool { default: true },
    }]);

    fn get_effect<A: Attribute>(
        _: &CharacterCommonData,
        config: &WeaponConfig,
    ) -> Option<Box<dyn WeaponEffect<A>>> {
        match *config {
            WeaponConfig::BlazingLionfang { active } => Some(Box::new(BlazingLionfangEffect { active })),
            _ => None,
        }
    }
}
