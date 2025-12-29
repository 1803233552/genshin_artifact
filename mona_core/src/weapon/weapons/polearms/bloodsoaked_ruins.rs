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

pub struct BloodsoakedRuinsEffect {
    pub after_burst_rate: f64,        // Q后月感电伤害提升生效比例
    pub elegy_active: bool,           // 荒落的挽歌激活
}

impl<A: Attribute> WeaponEffect<A> for BloodsoakedRuinsEffect {
    fn apply(&self, data: &WeaponCommonData, attribute: &mut A) {
        let refine = data.refine as f64;

        // 施放Q后3.5秒内月感电反应伤害提升: 36%/48%/60%/72%/84%
        if self.after_burst_rate > 0.0 {
            let moonelectro_bonus = (refine * 0.12 + 0.24) * self.after_burst_rate;
            attribute.set_value_by(
                AttributeName::EnhanceMoonelectro,
                "哀恸的赞礼",
                moonelectro_bonus
            );
        }

        // 触发月感电后获得"荒落的挽歌": 暴击伤害提升 28%/35%/42%/49%/56%
        if self.elegy_active {
            let cd_bonus = refine * 0.07 + 0.21;
            attribute.set_value_by(
                AttributeName::CriticalDamageBase,
                "荒落的挽歌",
                cd_bonus
            );
        }
    }
}

pub struct BloodsoakedRuins;

impl WeaponTrait for BloodsoakedRuins {
    const META_DATA: WeaponStaticData = WeaponStaticData {
        name: WeaponName::BloodsoakedRuins,
        internal_name: "Polearm_Bloodstained",
        weapon_type: WeaponType::Polearm,
        weapon_sub_stat: Some(WeaponSubStatFamily::CriticalRate48),
        weapon_base: WeaponBaseATKFamily::ATK674,
        star: 5,
        #[cfg(not(target_family = "wasm"))]
        effect: Some(crate::common::i18n::locale!(
            zh_cn: "施放元素爆发后的3.5秒内，装备者对敌人造成的月感电反应伤害提高<span style=\"color: #409EFF;\">36%-48%-60%-72%-84%</span>。此外，装备者触发月感电反应后，将获得「荒落的挽歌」：暴击伤害提高<span style=\"color: #409EFF;\">28%-35%-42%-49%-56%</span>，持续6秒；并为装备者恢复<span style=\"color: #409EFF;\">12-13-14-15-16</span>点元素能量，每14秒至多通过这种方式恢复一次元素能量。",
            en: "For 3.5s after the equipping character uses their Elemental Burst, the Moonelectro DMG they deal to opponents is increased by <span style=\"color: #409EFF;\">36%-48%-60%-72%-84%</span>. Additionally, after the equipping character triggers a Moonelectro reaction, they will gain the Elegy of Ruin effect: CRIT DMG is increased by <span style=\"color: #409EFF;\">28%-35%-42%-49%-56%</span> for 6s, and restore <span style=\"color: #409EFF;\">12-13-14-15-16</span> Energy for the equipping character. Energy can be restored once every 14s in this manner."
        )),
        #[cfg(not(target_family = "wasm"))]
        name_locale: crate::common::i18n::locale!(
            zh_cn: "血染荒城",
            en: "Bloodsoaked Ruins"
        )
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG_DATA: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "after_burst_rate",
            title: locale!(
                zh_cn: "元素爆发后月感电伤害提升比例",
                en: "Moonelectro DMG Bonus After Burst",
            ),
            config: ItemConfigType::Float { min: 0.0, max: 1.0, default: 0.0 },
        },
        ItemConfig {
            name: "elegy_active",
            title: locale!(
                zh_cn: "「荒落的挽歌」激活",
                en: "Elegy of Ruin Active"
            ),
            config: ItemConfigType::Bool { default: true },
        }
    ]);

    fn get_effect<A: Attribute>(character: &CharacterCommonData, config: &WeaponConfig) -> Option<Box<dyn WeaponEffect<A>>> {
        let (after_burst_rate, elegy_active) = match *config {
            WeaponConfig::BloodsoakedRuins { after_burst_rate, elegy_active } => (after_burst_rate, elegy_active),
            _ => (0.0, false)
        };

        Some(Box::new(BloodsoakedRuinsEffect {
            after_burst_rate,
            elegy_active,
        }))
    }
}
