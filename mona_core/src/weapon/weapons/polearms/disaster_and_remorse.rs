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

pub struct DisasterAndRemorseEffect {
    pub rate_wushe: f64,
    pub rate_wuyu: f64,
    pub is_secret_arts: bool,
}

impl<A: Attribute> WeaponEffect<A> for DisasterAndRemorseEffect {
    fn apply(&self, data: &WeaponCommonData, attribute: &mut A) {
        let refine = data.refine as f64;
        // R1=40%, R2=50%, R3=60%, R4=70%, R5=80%
        let base_bonus = 0.30 + 0.10 * refine;
        let multiplier = if self.is_secret_arts { 1.75 } else { 1.0 };
        let bonus = base_bonus * multiplier;

        if self.rate_wushe > 0.0 {
            let v = bonus * self.rate_wushe;
            attribute.set_value_by(AttributeName::BonusNormalAttack, "灾悔被动「无赦」", v);
            attribute.set_value_by(AttributeName::BonusChargedAttack, "灾悔被动「无赦」", v);
        }
        if self.rate_wuyu > 0.0 {
            let v = bonus * self.rate_wuyu;
            attribute.set_value_by(AttributeName::BonusElementalSkill, "灾悔被动「无愈」", v);
            attribute.set_value_by(AttributeName::BonusElementalBurst, "灾悔被动「无愈」", v);
        }
    }
}

pub struct DisasterAndRemorse;

impl WeaponTrait for DisasterAndRemorse {
    const META_DATA: WeaponStaticData = WeaponStaticData {
        name: WeaponName::DisasterAndRemorse,
        internal_name: "DisasterAndRemorse",
        weapon_type: WeaponType::Polearm,
        weapon_sub_stat: Some(WeaponSubStatFamily::CriticalRate48),
        weapon_base: WeaponBaseATKFamily::ATK674,
        star: 5,
        #[cfg(not(target_family = "wasm"))]
        effect: Some(locale!(
            zh_cn: "装备者施放元素战技后，获得持续17秒的「纷争之途」，和分别持续3秒的「无赦」与「无愈」效果，每18秒至多触发一次。无赦：装备者的普通攻击与重击伤害提升<span style=\"color: #409EFF;\">40%-50%-60%-70%-80%</span>。无愈：装备者的元素战技与元素爆发伤害提升<span style=\"color: #409EFF;\">40%-50%-60%-70%-80%</span>。「纷争之途」期间，对应攻击命中可分别延长1秒「无愈」/「无赦」（每0.1秒至多一次）。「纷争之途」结束或装备者退场时上述效果解除。魔导·秘仪：上述所有伤害提升效果提升75%。",
            en: "After the wielder casts an Elemental Skill, gain 'Path of Strife' for 17s, and 'No Pardon' & 'No Recovery' for 3s each, triggerable once every 18s. No Pardon: Wielder's Normal Attack and Charged Attack DMG +<span style=\"color: #409EFF;\">40%-50%-60%-70%-80%</span>. No Recovery: Wielder's Elemental Skill and Burst DMG +<span style=\"color: #409EFF;\">40%-50%-60%-70%-80%</span>. While 'Path of Strife' is active, NA/CA hits extend No Recovery by 1s and Skill/Burst hits extend No Pardon by 1s (each at most once per 0.1s). When 'Path of Strife' ends or the wielder leaves the field, both effects end. Arcane Mystery: All the above DMG bonuses are increased by 75%.",
        )),
        #[cfg(not(target_family = "wasm"))]
        name_locale: locale!(
            zh_cn: "灾悔",
            en: "Disaster and Remorse",
        ),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG_DATA: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "rate_wushe",
            title: locale!(zh_cn: "「无赦」效果应用比例", en: "No Pardon Apply Ratio"),
            config: ItemConfigType::Float { min: 0.0, max: 1.0, default: 1.0 },
        },
        ItemConfig {
            name: "rate_wuyu",
            title: locale!(zh_cn: "「无愈」效果应用比例", en: "No Recovery Apply Ratio"),
            config: ItemConfigType::Float { min: 0.0, max: 1.0, default: 1.0 },
        },
        ItemConfig {
            name: "is_secret_arts",
            title: locale!(zh_cn: "魔导·秘仪状态", en: "Arcane Mystery"),
            config: ItemConfigType::Bool { default: true },
        },
    ]);

    fn get_effect<A: Attribute>(_character: &CharacterCommonData, config: &WeaponConfig) -> Option<Box<dyn WeaponEffect<A>>> {
        let (rate_wushe, rate_wuyu, is_secret_arts) = match *config {
            WeaponConfig::DisasterAndRemorse { rate_wushe, rate_wuyu, is_secret_arts } => (rate_wushe, rate_wuyu, is_secret_arts),
            _ => (1.0, 1.0, true),
        };
        Some(Box::new(DisasterAndRemorseEffect { rate_wushe, rate_wuyu, is_secret_arts }))
    }
}
