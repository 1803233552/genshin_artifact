use crate::attribute::{Attribute, AttributeName, AttributeCommon};
use crate::character::character_common_data::CharacterCommonData;
use crate::common::i18n::locale;
use crate::common::item_config_type::ItemConfig;
use crate::common::WeaponType;
use crate::weapon::weapon_base_atk::WeaponBaseATKFamily;
use crate::weapon::weapon_common_data::WeaponCommonData;
use crate::weapon::weapon_effect::WeaponEffect;
use crate::weapon::weapon_static_data::WeaponStaticData;
use crate::weapon::weapon_sub_stat::WeaponSubStatFamily;
use crate::weapon::{WeaponConfig, WeaponName};
use crate::weapon::weapon_trait::WeaponTrait;

pub struct AngelosHeptadesEffect {
    pub shield_rate: f64,
}

impl AngelosHeptadesEffect {
    pub fn new(config: &WeaponConfig) -> AngelosHeptadesEffect {
        match *config {
            WeaponConfig::AngelosHeptades { shield_rate } => AngelosHeptadesEffect { shield_rate },
            _ => AngelosHeptadesEffect { shield_rate: 1.0 },
        }
    }
}

impl<T: Attribute> WeaponEffect<T> for AngelosHeptadesEffect {
    fn apply(&self, data: &WeaponCommonData, attribute: &mut T) {
        let refine = data.refine as f64;
        // 装备者攻击力提升 12/15/18/21/24%
        let atk_bonus = 0.09 + 0.03 * refine;
        attribute.add_atk_percentage("尘光七谕被动", atk_bonus);

        // 护盾创造后「先导之光」: 每1000点攻击力 (0.07+0.03·refine)%, 上限 (0.18+0.08·refine)
        if self.shield_rate > 0.0 {
            let per_1000 = 0.07 + 0.03 * refine;
            let cap = 0.18 + 0.08 * refine;
            let rate = self.shield_rate;
            attribute.add_edge1(
                AttributeName::ATK,
                AttributeName::BonusBase,
                Box::new(move |atk, _| (atk / 1000.0 * per_1000).min(cap) * rate),
                Box::new(move |grad, x1, _x2| {
                    let computed = x1 / 1000.0 * per_1000;
                    if computed < cap {
                        (grad * per_1000 / 1000.0 * rate, 0.0)
                    } else {
                        (0.0, 0.0)
                    }
                }),
                "尘光七谕被动「先导之光」",
            );
        }
    }
}

pub struct AngelosHeptades;

impl WeaponTrait for AngelosHeptades {
    const META_DATA: WeaponStaticData = WeaponStaticData {
        name: WeaponName::AngelosHeptades,
        internal_name: "AngelosHeptades",
        weapon_type: WeaponType::Catalyst,
        weapon_sub_stat: Some(WeaponSubStatFamily::ATK36),
        weapon_base: WeaponBaseATKFamily::ATK741,
        star: 5,
        #[cfg(not(target_family = "wasm"))]
        effect: Some(locale!(
            zh_cn: "攻击力提升<span style=\"color: #409EFF;\">12%-15%-18%-21%-24%</span>。装备者创造护盾后的20秒内，获得「先导之光」效果：依据装备者的攻击力，每1000点攻击力都会使队伍中自己的当前场上角色造成的伤害提升<span style=\"color: #409EFF;\">10%-13%-16%-19%-22%</span>，至多提升<span style=\"color: #409EFF;\">26%-34%-42%-50%-58%</span>。此外，装备者创造护盾时，还会获得「指引者的餍足」效果，使装备者恢复14/15/16/17/18点元素能量，该效果每14秒至多触发一次。装备者处于队伍后台时，依然能触发上述效果。魔导·秘仪：队伍中自己的魔导角色位于队伍后台时，也能获得「先导之光」中50%的伤害提升效果。",
            en: "ATK +<span style=\"color: #409EFF;\">12%-15%-18%-21%-24%</span>. Within 20s after the wielder creates a shield, gain 'Vanguard's Light': based on the wielder's ATK, each 1000 ATK increases the on-field party member's DMG by <span style=\"color: #409EFF;\">10%-13%-16%-19%-22%</span>, up to a max of <span style=\"color: #409EFF;\">26%-34%-42%-50%-58%</span>. When creating a shield, also gain 'Guide's Satiation', restoring 14/15/16/17/18 Energy at most once per 14s. Triggers off-field too. Arcane Mystery: When the wielder is an off-field Arcane character, on-field party members still gain 50% of 'Vanguard's Light' DMG bonus."
        )),
        #[cfg(not(target_family = "wasm"))]
        name_locale: locale!(
            zh_cn: "尘光七谕",
            en: "Angelos' Heptades"
        ),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG_DATA: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "shield_rate",
            title: locale!(zh_cn: "「先导之光」触发比例", en: "Vanguard's Light Apply Ratio"),
            config: crate::common::item_config_type::ItemConfigType::Float { min: 0.0, max: 1.0, default: 1.0 },
        },
    ]);

    fn get_effect<A: Attribute>(_character: &CharacterCommonData, config: &WeaponConfig) -> Option<Box<dyn WeaponEffect<A>>> {
        Some(Box::new(AngelosHeptadesEffect::new(config)))
    }
}
