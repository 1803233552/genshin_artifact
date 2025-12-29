use crate::attribute::{Attribute, AttributeName};
use crate::character::character_common_data::CharacterCommonData;
use crate::common::item_config_type::{ItemConfig, ItemConfigType};
use crate::common::WeaponType;
use crate::weapon::weapon_common_data::WeaponCommonData;
use crate::weapon::weapon_effect::WeaponEffect;
use crate::weapon::weapon_static_data::WeaponStaticData;
use crate::weapon::weapon_trait::WeaponTrait;
use crate::weapon::{WeaponConfig, WeaponName};
use crate::weapon::weapon_base_atk::WeaponBaseATKFamily;
use crate::weapon::weapon_sub_stat::WeaponSubStatFamily;

pub struct MoonweaverDawnEffect {
    pub max_energy: f64,
}

impl<A: Attribute> WeaponEffect<A> for MoonweaverDawnEffect {
    fn apply(&self, data: &WeaponCommonData, attribute: &mut A) {
        let refine = data.refine as f64;
        let base_bonus = 0.05 * refine + 0.15;
        
        let extra_bonus = if self.max_energy <= 40.0 {
            0.07 * refine + 0.21
        } else if self.max_energy > 40.0 && self.max_energy <= 60.0 {
            0.04 * refine + 0.12
        } else {
            0.0
        };
        
        let total_bonus = base_bonus + extra_bonus;
        attribute.set_value_by(AttributeName::BonusElementalBurst, "织月者的曙色被动", total_bonus);
    }
}

pub struct MoonweaverDawn;

impl WeaponTrait for MoonweaverDawn {
    const META_DATA: WeaponStaticData = WeaponStaticData {
        name: WeaponName::MoonweaverDawn,
        internal_name: "Sword_Pale",
        weapon_type: WeaponType::Sword,
        weapon_sub_stat: Some(WeaponSubStatFamily::ATK60),
        weapon_base: WeaponBaseATKFamily::ATK565,
        star: 4,
        #[cfg(not(target_family = "wasm"))]
        effect: Some(crate::common::i18n::locale!(
            zh_cn: "元素爆发造成的伤害提高<span style=\"color: #409EFF;\">20%-25%-30%-35%-40%</span>；装备者的元素能量上限不超过60/40点时，元素爆发造成的伤害额外提高<span style=\"color: #409EFF;\">16%-20%-24%-28%-32%</span>/<span style=\"color: #409EFF;\">28%-35%-42%-49%-56%</span>。",
            en: "Elemental Burst DMG is increased by <span style=\"color: #409EFF;\">20%-25%-30%-35%-40%</span>. When the equipping character's max Energy is no more than 60/40, Elemental Burst DMG is additionally increased by <span style=\"color: #409EFF;\">16%-20%-24%-28%-32%</span>/<span style=\"color: #409EFF;\">28%-35%-42%-49%-56%</span>."
        )),
        #[cfg(not(target_family = "wasm"))]
        name_locale: crate::common::i18n::locale!(
            zh_cn: "织月者的曙色",
            en: "Moonweaver's Dawn"
        )
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG_DATA: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "max_energy",
            title: crate::common::i18n::locale!(
                zh_cn: "角色元素能量上限",
                en: "Max Energy"
            ),
            config: ItemConfigType::Float { min: 0.0, max: 90.0, default: 60.0 }
        }
    ]);

    fn get_effect<A: Attribute>(_character: &CharacterCommonData, config: &WeaponConfig) -> Option<Box<dyn WeaponEffect<A>>> {
        let max_energy = match *config {
            WeaponConfig::MoonweaverDawn { max_energy } => max_energy,
            _ => 60.0
        };
        Some(Box::new(MoonweaverDawnEffect { max_energy }))
    }
}
