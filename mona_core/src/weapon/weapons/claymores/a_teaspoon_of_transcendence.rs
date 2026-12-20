use crate::attribute::{Attribute, AttributeName, AttributeCommon};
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

pub struct ATeaspoonOfTranscendenceEffect {
    pub atk_active: bool,
    pub transcend_stacks: f64,
}

impl<A: Attribute> WeaponEffect<A> for ATeaspoonOfTranscendenceEffect {
    fn apply(&self, data: &WeaponCommonData, attribute: &mut A) {
        let refine = data.refine as f64;

        // 攻击力提升 28/35/42/49/56%
        if self.atk_active {
            let atk_bonus = 0.21 + 0.07 * refine;
            attribute.add_atk_percentage("「白女皇的升变」被动", atk_bonus);
        }

        // 「超越」：重击命中后，星超导和星扩散反应伤害提升 16/20/24/28/32%，至多3层
        if self.transcend_stacks > 0.0 {
            let per_stack = 0.12 + 0.04 * refine;
            let stacks = self.transcend_stacks.min(3.0);
            attribute.set_value_by(AttributeName::EnhanceStellarConduct, "「白女皇的升变」被动", per_stack * stacks);
            attribute.set_value_by(AttributeName::EnhanceStellarSwirl, "「白女皇的升变」被动", per_stack * stacks);
        }
    }
}

pub struct ATeaspoonOfTranscendence;

impl WeaponTrait for ATeaspoonOfTranscendence {
    const META_DATA: WeaponStaticData = WeaponStaticData {
        name: WeaponName::ATeaspoonOfTranscendence,
        internal_name: "Claymore_Transcendence",
        weapon_type: WeaponType::Claymore,
        weapon_sub_stat: Some(WeaponSubStatFamily::CriticalDamage96),
        weapon_base: WeaponBaseATKFamily::ATK674,
        star: 5,
        #[cfg(not(target_family = "wasm"))]
        effect: Some(locale!(
            zh_cn: "攻击力提升<span style=\"color: #409EFF;\">28%-35%-42%-49%-56%</span>。此外，装备者的重击每次命中敌人后，都会短暂达成「超越」：使装备者的星超导和星扩散反应伤害提升<span style=\"color: #409EFF;\">16%-20%-24%-28%-32%</span>，持续5秒。该效果至多叠加3层，每0.2秒至多叠加一层。",
            en: "ATK is increased by <span style=\"color: #409EFF;\">28%-35%-42%-49%-56%</span>. Additionally, after each of the equipping character's Charged Attacks hits an opponent, they briefly achieve \"Transcendence\": the equipping character's Stellar Conduct and Stellar Swirl reaction DMG is increased by <span style=\"color: #409EFF;\">16%-20%-24%-28%-32%</span> for 5s. This effect can stack up to 3 times, and can be triggered once every 0.2s."
        )),
        #[cfg(not(target_family = "wasm"))]
        name_locale: locale!(
            zh_cn: "超越之匙",
            en: "A Teaspoon of Transcendence"
        ),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG_DATA: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "atk_active",
            title: locale!(
                zh_cn: "攻击力提升",
                en: "ATK Bonus"
            ),
            config: ItemConfigType::Bool { default: true }
        },
        ItemConfig {
            name: "transcend_stacks",
            title: locale!(
                zh_cn: "「超越」层数（星超导/星扩散增伤）",
                en: "Transcendence Stacks (Stellar Conduct/Swirl DMG)"
            ),
            config: ItemConfigType::Float { min: 0.0, max: 3.0, default: 3.0 }
        }
    ]);

    fn get_effect<A: Attribute>(_character: &CharacterCommonData, config: &WeaponConfig) -> Option<Box<dyn WeaponEffect<A>>> {
        match *config {
            WeaponConfig::ATeaspoonOfTranscendence { atk_active, transcend_stacks } => Some(Box::new(ATeaspoonOfTranscendenceEffect {
                atk_active,
                transcend_stacks
            })),
            _ => None
        }
    }
}