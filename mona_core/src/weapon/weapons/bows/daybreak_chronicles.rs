use crate::attribute::{Attribute, AttributeName};
use crate::character::character_common_data::CharacterCommonData;
use crate::common::i18n::locale;
use crate::common::item_config_type::{ItemConfig, ItemConfigType};
use crate::common::WeaponType;
use crate::weapon::weapon_base_atk::WeaponBaseATKFamily;
use crate::weapon::weapon_common_data::WeaponCommonData;
use crate::weapon::weapon_effect::WeaponEffect;
use crate::weapon::weapon_static_data::WeaponStaticData;
use crate::weapon::weapon_sub_stat::WeaponSubStatFamily;
use crate::weapon::{WeaponConfig, WeaponName};
use crate::weapon::weapon_trait::WeaponTrait;

pub struct DaybreakChronicles;

impl WeaponTrait for DaybreakChronicles {
    const META_DATA: WeaponStaticData = WeaponStaticData {
        name: WeaponName::DaybreakChronicles,
        internal_name: "DaybreakChronicles",
        weapon_type: WeaponType::Bow,
        weapon_sub_stat: Some(WeaponSubStatFamily::CriticalDamage96),
        weapon_base: WeaponBaseATKFamily::ATK674,
        star: 5,
        #[cfg(not(target_family = "wasm"))]
            effect: Some(locale!(
                zh_cn: "装备者获得「渐起的晓风」：脱离战斗状态3秒后，普通攻击、元素战技和元素爆发造成的伤害提升<span style=\"color: #409EFF;\">60%-75%-90%-105%-120%</span>。在战斗状态下，上述伤害提升效果每秒降低<span style=\"color: #409EFF;\">10%-12.5%-15%-17.5%-20%</span>，直到降低至0；装备者的普通攻击、元素战技或元素爆发命中敌人时，对应类别的伤害提升效果提升<span style=\"color: #409EFF;\">10%-12.5%-15%-17.5%-20%</span>，直到提升至<span style=\"color: #409EFF;\">60%-75%-90%-105%-120%</span>，上述每种类别的攻击每0.1秒至多触发一次该效果。装备者处于队伍后台时，依然能触发上述效果。此外，队伍拥有「魔导·秘仪」效果时，装备者命中时改为使所有类别的伤害提升效果提升<span style=\"color: #409EFF;\">20%-25%-30%-35%-40%</span>。",
                en: "Grants the wielder the 'Dawning Zephyrs': after leaving combat for 3s, Normal Attack, Elemental Skill and Elemental Burst damage are increased by <span style=\"color: #409EFF;\">60%-75%-90%-105%-120%</span>. In combat, this damage bonus decreases by <span style=\"color: #409EFF;\">10%-12.5%-15%-17.5%-20%</span> per second until it reaches 0; when the wielder's Normal Attack, Elemental Skill or Elemental Burst hits an opponent, the corresponding category's damage bonus increases by <span style=\"color: #409EFF;\">10%-12.5%-15%-17.5%-20%</span> up to <span style=\"color: #409EFF;\">60%-75%-90%-105%-120%</span>. Each category's on-hit effect can be triggered at most once every 0.1s. This effect can trigger while the wielder is off-field. If the team has the 'Magus: Secret' effect, on-hit triggers instead increase all categories' damage bonus by <span style=\"color: #409EFF;\">20%-25%-30%-35%-40%</span>."
            )),
        #[cfg(not(target_family = "wasm"))]
        name_locale: locale!(
            zh_cn: "黎明破晓之史",
            en: "The Daybreak Chronicles"
        ),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG_DATA: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig::RATE01, // off_field_rate placeholder
        ItemConfig {
            name: "magus",
            title: locale!(zh_cn: "魔导·秘仪 开启", en: "Magus: Secret Enabled"),
            config: ItemConfigType::Bool { default: false }
        }
    ]);

    fn get_effect<A: Attribute>(_character: &CharacterCommonData, config: &WeaponConfig) -> Option<Box<dyn crate::weapon::weapon_effect::WeaponEffect<A>>> {
        let (rate, magus) = match *config {
            WeaponConfig::DaybreakChronicles { rate, magus } => (rate, magus),
            _ => (0.0, false)
        };

        Some(Box::new(DaybreakChroniclesEffect { rate, magus }))
    }
}

pub struct DaybreakChroniclesEffect {
    pub rate: f64,
    pub magus: bool,
}

impl<T: Attribute> WeaponEffect<T> for DaybreakChroniclesEffect {
    fn apply(&self, data: &WeaponCommonData, attribute: &mut T) {
        let refine = data.refine as f64;

        // 基础脱战加成：60% (R1) -> 75/90/105/120 (R2..R5)
        // 使用公式 base = 0.45 + 0.15 * refine 来表示上述数据（refine:1..5）
        let mut base = 0.45 + 0.15 * refine;

        // 将用户通过前端滑条设置的比例应用到基础值上
        base *= self.rate;

        // 简化处理：魔导效果按精炼级别为 20%/25%/30%/35%/40% (R1..R5)
        // 在未实现触发逻辑的情况下，将魔导视作对最终增伤的乘算因子（近似处理）
        if self.magus {
            let magus_mult = match refine as i32 {
                1 => 1.20,
                2 => 1.25,
                3 => 1.30,
                4 => 1.35,
                5 => 1.40,
                _ => 1.0
            };

            base *= magus_mult;
        }

        attribute.set_value_by(AttributeName::BonusNormalAttack, "黎明破晓之史被动", base);
        attribute.set_value_by(AttributeName::BonusElementalSkill, "黎明破晓之史被动", base);
        attribute.set_value_by(AttributeName::BonusElementalBurst, "黎明破晓之史被动", base);
    }
}
