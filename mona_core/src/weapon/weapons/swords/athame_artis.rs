use crate::attribute::{Attribute, AttributeCommon, AttributeName};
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

pub struct AthameArtisEffect {
    pub rate: f64,
    pub magus: bool,
}

impl<A: Attribute> WeaponEffect<A> for AthameArtisEffect {
    fn apply(&self, data: &WeaponCommonData, attribute: &mut A) {
        let refine = data.refine as f64;

        // 元素爆发造成的暴击伤害提升 16%-32% (refine: 1..5 -> 0.12 + 0.04*refine)
        // 将数值写入到元素爆发专属的暴击伤害属性，这样只会在元素爆发的伤害计算中被使用。
        let burst_crit_dmg = 0.12 + 0.04 * refine;
        attribute.set_value_by(AttributeName::CriticalDamageElementalBurst, "黑蚀被动", burst_crit_dmg);

        // 白昼之刃：装备者攻击力提升 20%-40% (0.15 + 0.05*refine)
        // 装备者的提升按 config 中传入的 rate (0..1) 比例应用；当 magus 开启时额外提升75%
        let mut self_atk = (0.15 + 0.05 * refine) * self.rate;
        if self.magus {
            self_atk *= 1.0 + 0.75;
        }

        attribute.add_atk_percentage("黑蚀·白昼之刃", self_atk);
    }
}

pub struct AthameArtis;

impl WeaponTrait for AthameArtis {
    const META_DATA: WeaponStaticData = WeaponStaticData {
        name: WeaponName::AthameArtis,
        internal_name: "AthameArtis",
        weapon_type: WeaponType::Sword,
        weapon_sub_stat: Some(WeaponSubStatFamily::CriticalRate72),
        weapon_base: WeaponBaseATKFamily::ATK608,
        star: 5,
        #[cfg(not(target_family = "wasm"))]
        effect: Some(locale!(
            zh_cn: "元素爆发造成的暴击伤害提升<span style=\"color: #409EFF;\">16%-20%-24%-28%-32%</span>；元素爆发命中敌人时，将获得「白昼之刃」效果：攻击力提升<span style=\"color: #409EFF;\">20%-25%-30%-35%-40%</span>，除装备者以外，队伍中附近的当前场上角色攻击力提升<span style=\"color: #409EFF;\">16%-20%-24%-28%-32%</span>，持续3秒。此外，队伍拥有「魔导·秘仪」效果时，「白昼之刃」的效果额外提升75%。装备者处于队伍后台时，依然能触发上述效果。",
            en: "Increases CRIT DMG caused by Elemental Burst by <span style=\"color: #409EFF;\">16%-20%-24%-28%-32%</span>. When an Elemental Burst hits an opponent, the wielder gains the “Dayblade” effect: ATK is increased by <span style=\"color: #409EFF;\">20%-25%-30%-35%-40%</span>, and nearby active party members (except the wielder) gain ATK by <span style=\"color: #409EFF;\">16%-20%-24%-28%-32%</span> for 3s. If the party has the \"Magus: Secret\" effect, the \"Dayblade\" effect is increased by 75%. This effect can trigger while the wielder is off-field."
        )),
        #[cfg(not(target_family = "wasm"))]
        name_locale: locale!(
            zh_cn: "黑蚀",
            en: "Athame Artis"
        ),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG_DATA: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig::RATE01,
        ItemConfig {
            name: "magus",
            title: locale!(zh_cn: "魔导·秘仪 开启", en: "Magus: Secret Enabled"),
            config: ItemConfigType::Bool { default: false }
        }
    ]);

    fn get_effect<A: Attribute>(_character: &CharacterCommonData, config: &WeaponConfig) -> Option<Box<dyn WeaponEffect<A>>> {
        let (rate, magus) = match *config {
            WeaponConfig::AthameArtis { rate, magus } => (rate, magus),
            _ => (0.0, false)
        };

        Some(Box::new(AthameArtisEffect {
            rate,
            magus,
        }))
    }
}
