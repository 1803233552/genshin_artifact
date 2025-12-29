use crate::attribute::{Attribute, AttributeName};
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

pub struct ReliquaryOfTruthEffect {
    pub false_secret_active: bool,    // 伪言之秘激活
    pub true_moon_active: bool,       // 真识之月激活
}

impl<A: Attribute> WeaponEffect<A> for ReliquaryOfTruthEffect {
    fn apply(&self, data: &WeaponCommonData, attribute: &mut A) {
        let refine = data.refine as f64;

        // 基础暴击率: 8%/10%/12%/14%/16%
        let base_crit_rate = refine * 0.02 + 0.06;
        attribute.set_value_by(AttributeName::CriticalBase, "伪言的真意", base_crit_rate);

        // 伪言之秘: 元素精通 80/100/120/140/160
        if self.false_secret_active {
            let em_bonus = refine * 20.0 + 60.0;
            let multiplier = if self.true_moon_active { 1.5 } else { 1.0 };
            attribute.set_value_by(
                AttributeName::ElementalMastery,
                "伪言之秘",
                em_bonus * multiplier
            );
        }

        // 真识之月: 暴击伤害 24%/30%/36%/42%/48%
        if self.true_moon_active {
            let cd_bonus = refine * 0.06 + 0.18;
            let multiplier = if self.false_secret_active { 1.5 } else { 1.0 };
            attribute.set_value_by(
                AttributeName::CriticalDamageBase,
                "真识之月",
                cd_bonus * multiplier
            );
        }
    }
}

pub struct ReliquaryOfTruth;

impl WeaponTrait for ReliquaryOfTruth {
    const META_DATA: WeaponStaticData = WeaponStaticData {
        name: WeaponName::ReliquaryOfTruth,
        internal_name: "Catalyst_Tulaytullah",
        weapon_type: WeaponType::Catalyst,
        weapon_sub_stat: Some(WeaponSubStatFamily::CriticalDamage192),
        weapon_base: WeaponBaseATKFamily::ATK542,
        star: 5,
        #[cfg(not(target_family = "wasm"))]
        effect: Some(crate::common::i18n::locale!(
            zh_cn: "暴击率提升<span style=\"color: #409EFF;\">8%-10%-12%-14%-16%</span>。施放元素战技时，装备者获得「伪言之秘」效果：元素精通提升<span style=\"color: #409EFF;\">80-100-120-140-160</span>点，持续12秒。装备者对敌人造成月绽放反应伤害时，装备者获得「真识之月」效果：暴击伤害提升<span style=\"color: #409EFF;\">24%-30%-36%-42%-48%</span>，持续4秒。「伪言之秘」效果与「真识之月」效果同时存在时，这些效果分别提升50%。",
            en: "CRIT Rate is increased by <span style=\"color: #409EFF;\">8%-10%-12%-14%-16%</span>. When the equipping character uses their Elemental Skill, they will gain the False Secret effect: Elemental Mastery is increased by <span style=\"color: #409EFF;\">80-100-120-140-160</span> for 12s. When the equipping character deals Lunar-Bloom DMG to opponents, they will gain the True Realization effect: CRIT DMG is increased by <span style=\"color: #409EFF;\">24%-30%-36%-42%-48%</span> for 4s. When the False Secret and True Realization effects are both active, both effects are increased by 50%."
        )),
        #[cfg(not(target_family = "wasm"))]
        name_locale: crate::common::i18n::locale!(
            zh_cn: "真语秘匣",
            en: "Reliquary of Truth"
        )
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG_DATA: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "false_secret_active",
            title: locale!(
                zh_cn: "「伪言之秘」激活",
                en: "False Secret Active",
            ),
            config: ItemConfigType::Bool { default: true },
        },
        ItemConfig {
            name: "true_moon_active",
            title: locale!(
                zh_cn: "「真识之月」激活",
                en: "True Realization Active"
            ),
            config: ItemConfigType::Bool { default: true },
        }
    ]);

    fn get_effect<A: Attribute>(character: &CharacterCommonData, config: &WeaponConfig) -> Option<Box<dyn WeaponEffect<A>>> {
        let (false_secret_active, true_moon_active) = match *config {
            WeaponConfig::ReliquaryOfTruth { false_secret_active, true_moon_active } => (false_secret_active, true_moon_active),
            _ => (false, false)
        };

        Some(Box::new(ReliquaryOfTruthEffect {
            false_secret_active,
            true_moon_active,
        }))
    }
}
