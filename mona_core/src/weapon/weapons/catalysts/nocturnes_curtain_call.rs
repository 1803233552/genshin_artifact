use crate::attribute::{Attribute, AttributeCommon, AttributeName};
use crate::character::character_common_data::CharacterCommonData;
use crate::common::i18n::locale;
use crate::common::item_config_type::{ItemConfig, ItemConfigType};
use crate::common::WeaponType;
use crate::weapon::weapon_common_data::WeaponCommonData;
use crate::weapon::weapon_effect::WeaponEffect;
use crate::weapon::weapon_static_data::WeaponStaticData;
use crate::weapon::weapon_trait::WeaponTrait;
use crate::weapon::{WeaponConfig, WeaponName};
use crate::weapon::weapon_base_atk::WeaponBaseATKFamily;
use crate::weapon::weapon_sub_stat::WeaponSubStatFamily;

pub struct NocturnesCurtainCallEffect {
    pub sacred_wine_uptime: f64,
}

impl<A: Attribute> WeaponEffect<A> for NocturnesCurtainCallEffect {
    fn apply(&self, data: &WeaponCommonData, attribute: &mut A) {
        let refine = data.refine as f64;

        // 生命值上限提高10/12/14/16/18%
        attribute.add_hp_percentage("帷间夜曲被动", 0.08 + 0.02 * refine);

        if self.sacred_wine_uptime > 0.0 {
            // 「丰饶海的神酒」效果：生命值上限进一步提高14/16/18/20/22%
            attribute.add_hp_percentage("帷间夜曲(丰饶海的神酒)", (0.12 + 0.02 * refine) * self.sacred_wine_uptime);
            // 月曜反应伤害的暴击伤害提升60/80/100/120/140%
            attribute.set_value_by(AttributeName::CriticalDamageMoonReaction, "帷间夜曲(丰饶海的神酒)", (0.4 + 0.2 * refine) * self.sacred_wine_uptime);
        }
    }
}

pub struct NocturnesCurtainCall;

impl WeaponTrait for NocturnesCurtainCall {
    const META_DATA: WeaponStaticData = WeaponStaticData {
        name: WeaponName::NocturnesCurtainCall,
        internal_name: "Catalyst_Nocturne",
        weapon_type: WeaponType::Catalyst,
        weapon_sub_stat: Some(WeaponSubStatFamily::CriticalDamage192),
        weapon_base: WeaponBaseATKFamily::ATK542,
        star: 5,
        #[cfg(not(target_family = "wasm"))]
        effect: Some(locale!(
            zh_cn: "生命值上限提高<span style=\"color: #409EFF;\">10%-12%-14%-16%-18%</span>。装备者触发月曜反应或对敌人造成月曜反应伤害时，将为装备者恢复<span style=\"color: #409EFF;\">14-15-16-17-18</span>点元素能量，并获得持续12秒的「丰饶海的神酒」效果：生命值上限进一步提高<span style=\"color: #409EFF;\">14%-16%-18%-20%-22%</span>，月曜反应伤害的暴击伤害提升<span style=\"color: #409EFF;\">60%-80%-100%-120%-140%</span>。恢复元素能量效果每18秒至多触发一次，装备者处于队伍后台时，依然能触发上述效果。",
            en: "Max HP increases by <span style=\"color: #409EFF;\">10%-12%-14%-16%-18%</span>. When triggering Lunar reactions or inflicting Lunar Reaction DMG on opponents, the equipping character will recover <span style=\"color: #409EFF;\">14-15-16-17-18</span> Energy, and receive the Bountiful Sea’s Sacred Wine effect for 12s: Max HP increases by an additional <span style=\"color: #409EFF;\">14%-16%-18%-20%-22%</span>, CRIT DMG from Lunar Reaction DMG increases by <span style=\"color: #409EFF;\">60%-80%-100%-120%-140%</span>. The Energy recovery effect can be triggered at most once every 18s, and can be triggered even when the equipping character is off-field."
        )),
        #[cfg(not(target_family = "wasm"))]
        name_locale: locale!(
            zh_cn: "帷间夜曲",
            en: "Nocturne’s Curtain Call"
        )
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG_DATA: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "sacred_wine_uptime",
            title: locale!(
                zh_cn: "「丰饶海的神酒」覆盖率",
                en: "Bountiful Sea’s Sacred Wine Uptime",
            ),
            config: ItemConfigType::Float { min: 0.0, max: 1.0, default: 1.0 }
        }
    ]);

    fn get_effect<A: Attribute>(character: &CharacterCommonData, config: &WeaponConfig) -> Option<Box<dyn WeaponEffect<A>>> {
        let sacred_wine_uptime = match *config {
            WeaponConfig::NocturnesCurtainCall { sacred_wine_uptime } => sacred_wine_uptime,
            _ => 1.0
        };
        Some(Box::new(NocturnesCurtainCallEffect {
            sacred_wine_uptime
        }))
    }
}
