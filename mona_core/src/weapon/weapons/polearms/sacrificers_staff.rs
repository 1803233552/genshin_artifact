use crate::attribute::{Attribute, AttributeCommon, AttributeName};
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

pub struct SacrificersStaffEffect {
    pub stack: f64,
}

impl<A: Attribute> WeaponEffect<A> for SacrificersStaffEffect {
    fn apply(&self, data: &WeaponCommonData, attribute: &mut A) {
        let refine = data.refine as f64;
        let atk_bonus = (refine * 0.02 + 0.06) * self.stack;
        let recharge_bonus = (refine * 0.015 + 0.045) * self.stack;
        
        attribute.add_atk_percentage("圣祭者的辉杖被动", atk_bonus);
        attribute.set_value_by(AttributeName::Recharge, "圣祭者的辉杖被动", recharge_bonus);
    }
}

pub struct SacrificersStaff;

impl WeaponTrait for SacrificersStaff {
    const META_DATA: WeaponStaticData = WeaponStaticData {
        name: WeaponName::SacrificersStaff,
        internal_name: "Polearm_SacrificersStaff",
        weapon_type: WeaponType::Polearm,
        weapon_sub_stat: Some(WeaponSubStatFamily::CriticalRate20),
        weapon_base: WeaponBaseATKFamily::ATK620,
        star: 4,
        #[cfg(not(target_family = "wasm"))]
        effect: Some(crate::common::i18n::locale!(
            zh_cn: "元素战技命中敌人后的6秒内，攻击力提升<span style=\"color: #409EFF;\">8%-10%-12%-14%-16%</span>，元素充能效率提升<span style=\"color: #409EFF;\">6%-7.5%-9%-10.5%-12%</span>。该效果至多叠加3层，装备者处于队伍后台时依然能触发。",
            en: "For 6s after an Elemental Skill hits an opponent, ATK is increased by <span style=\"color: #409EFF;\">8%-10%-12%-14%-16%</span> and Energy Recharge is increased by <span style=\"color: #409EFF;\">6%-7.5%-9%-10.5%-12%</span>. Max 3 stacks. This effect can be triggered even when the equipping character is off-field."
        )),
        #[cfg(not(target_family = "wasm"))]
        name_locale: crate::common::i18n::locale!(
            zh_cn: "圣祭者的辉杖",
            en: "Sacrificer's Staff"
        )
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG_DATA: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "stack",
            title: crate::common::i18n::locale!(
                zh_cn: "被动层数",
                en: "Stack Count"
            ),
            config: ItemConfigType::Float { min: 0.0, max: 3.0, default: 0.0 }
        }
    ]);

    fn get_effect<A: Attribute>(character: &CharacterCommonData, config: &WeaponConfig) -> Option<Box<dyn WeaponEffect<A>>> {
        let stack = match *config {
            WeaponConfig::SacrificersStaff { stack } => stack,
            _ => 0.0
        };

        Some(Box::new(SacrificersStaffEffect {
            stack,
        }))
    }
}
