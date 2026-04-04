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

pub struct GoldenFrostboundOathEffect {
    pub rate: f64,
    pub rate2: f64,
}

impl<A: Attribute> WeaponEffect<A> for GoldenFrostboundOathEffect {
    fn apply(&self, data: &WeaponCommonData, attribute: &mut A) {
        let refine = data.refine as f64;

        // DEF% 始终生效: 16/20/24/28/32
        let def_bonus = 0.12 + 0.04 * refine;
        attribute.add_def_percentage("霜结的誓金枝被动", def_bonus);

        if self.rate > 0.0 {
            // 自身岩元素伤害提升: 40/50/60/70/80%
            let geo_bonus = (0.30 + 0.10 * refine) * self.rate;
            attribute.set_value_by(AttributeName::BonusGeo, "霜结的誓金枝被动", geo_bonus);

            // 自身月结晶反应伤害提升: 40/50/60/70/80%
            let mooncrystallize_bonus = (0.30 + 0.10 * refine) * self.rate;
            attribute.set_value_by(AttributeName::EnhanceMoonCrystallize, "霜结的誓金枝被动", mooncrystallize_bonus);
        }

        if self.rate2 > 0.0 {
            // 队伍岩元素伤害加成: 20/25/30/35/40%
            let team_geo_bonus = (0.15 + 0.05 * refine) * self.rate2;
            attribute.set_value_by(AttributeName::BonusGeo, "霜结的誓金枝被动(月笼)", team_geo_bonus);

            // 队伍月结晶反应伤害提升: 20/25/30/35/40%
            let team_mooncrystallize_bonus = (0.15 + 0.05 * refine) * self.rate2;
            attribute.set_value_by(AttributeName::EnhanceMoonCrystallize, "霜结的誓金枝被动(月笼)", team_mooncrystallize_bonus);
        }
    }
}

pub struct GoldenFrostboundOath;

impl WeaponTrait for GoldenFrostboundOath {
    const META_DATA: WeaponStaticData = WeaponStaticData {
        name: WeaponName::GoldenFrostboundOath,
        internal_name: "GoldenFrostboundOath",
        weapon_type: WeaponType::Bow,
        weapon_sub_stat: Some(WeaponSubStatFamily::CriticalDamage192),
        weapon_base: WeaponBaseATKFamily::ATK542,
        star: 5,
        #[cfg(not(target_family = "wasm"))]
        effect: Some(locale!(
            zh_cn: "防御力提升<span style=\"color: #409EFF;\">16%-20%-24%-28%-32%</span>。元素战技命中敌人或造成月结晶反应后，装备者获得岩元素伤害加成<span style=\"color: #409EFF;\">40%-50%-60%-70%-80%</span>，月结晶反应伤害提升<span style=\"color: #409EFF;\">40%-50%-60%-70%-80%</span>。附近存在月笼时，队伍中角色获得岩元素伤害加成<span style=\"color: #409EFF;\">20%-25%-30%-35%-40%</span>，月结晶反应伤害提升<span style=\"color: #409EFF;\">20%-25%-30%-35%-40%</span>。",
            en: "DEF increased by <span style=\"color: #409EFF;\">16%-20%-24%-28%-32%</span>. After hitting an enemy with an Elemental Skill or triggering Moon Crystallize, the wielder gains Geo DMG Bonus <span style=\"color: #409EFF;\">40%-50%-60%-70%-80%</span> and Moon Crystallize DMG increased by <span style=\"color: #409EFF;\">40%-50%-60%-70%-80%</span>. When near a Mooncage, party members gain Geo DMG Bonus <span style=\"color: #409EFF;\">20%-25%-30%-35%-40%</span> and Moon Crystallize DMG increased by <span style=\"color: #409EFF;\">20%-25%-30%-35%-40%</span>."
        )),
        #[cfg(not(target_family = "wasm"))]
        name_locale: locale!(
            zh_cn: "霜结的誓金枝",
            en: "Golden Frostbound Oath"
        ),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG_DATA: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "rate",
            title: locale!(zh_cn: "被动效果应用比例", en: "Passive Effect Rate"),
            config: ItemConfigType::Float { min: 0.0, max: 1.0, default: 1.0 }
        },
        ItemConfig {
            name: "rate2",
            title: locale!(zh_cn: "被动2效果应用比例（月笼队伍加成）", en: "Passive 2 Rate (Mooncage Team Buff)"),
            config: ItemConfigType::Float { min: 0.0, max: 1.0, default: 1.0 }
        }
    ]);

    fn get_effect<A: Attribute>(_character: &CharacterCommonData, config: &WeaponConfig) -> Option<Box<dyn WeaponEffect<A>>> {
        let (rate, rate2) = match *config {
            WeaponConfig::GoldenFrostboundOath { rate, rate2 } => (rate, rate2),
            _ => (0.0, 0.0)
        };
        Some(Box::new(GoldenFrostboundOathEffect { rate, rate2 }))
    }
}
