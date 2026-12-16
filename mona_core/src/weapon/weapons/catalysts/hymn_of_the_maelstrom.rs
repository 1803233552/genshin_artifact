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
use crate::weapon::weapon_trait::WeaponTrait;
use crate::weapon::{WeaponConfig, WeaponName};

pub struct HymnOfTheMaelstromEffect {
    stacks: f64,
    enhanced: bool,
}

impl<A: Attribute> WeaponEffect<A> for HymnOfTheMaelstromEffect {
    fn apply(&self, data: &WeaponCommonData, attribute: &mut A) {
        let refine = data.refine.clamp(1, 5) as f64;
        let multiplier = if self.enhanced { 1.75 } else { 1.0 };
        let stacks = self.stacks.clamp(0.0, 3.0);

        attribute.set_value_by(
            AttributeName::HealingBonus,
            "漩流颂歌：沉眠的回旋曲",
            0.03 + 0.01 * refine,
        );
        attribute.add_hp_percentage(
            "漩流颂歌：告真的蜜酿",
            (0.03 + 0.01 * refine) * stacks * multiplier,
        );

        // 攻击力提升为百分比攻击力，需要按基础攻击力折算；每层「告真的蜜酿」同时提高
        // 每 1000 点生命值对应的攻击力倍率和效果上限。
        let per_1000 = (0.003 + 0.001 * refine) * stacks * multiplier;
        let cap = (0.06 + 0.02 * refine) * stacks * multiplier;
        if cap > 0.0 {
            attribute.add_edge2(
                AttributeName::HP,
                AttributeName::ATKBase,
                AttributeName::ATKPercentage,
                Box::new(move |hp, atk_base| {
                    ((hp - 40000.0).max(0.0) / 1000.0 * per_1000).min(cap) * atk_base
                }),
                Box::new(move |grad, hp, atk_base| {
                    let ratio = (hp - 40000.0).max(0.0) / 1000.0 * per_1000;
                    let grad_hp = if hp > 40000.0 && ratio < cap {
                        grad * per_1000 / 1000.0 * atk_base
                    } else {
                        0.0
                    };
                    let grad_atk_base = grad * ratio.min(cap);
                    (grad_hp, grad_atk_base)
                }),
                "漩流颂歌：队伍当前场角色攻击力",
            );
        }
    }
}

pub struct HymnOfTheMaelstrom;

impl WeaponTrait for HymnOfTheMaelstrom {
    const META_DATA: WeaponStaticData = WeaponStaticData {
        name: WeaponName::HymnOfTheMaelstrom,
        internal_name: "Catalyst_HymnOfTheMaelstrom",
        weapon_type: WeaponType::Catalyst,
        weapon_sub_stat: Some(WeaponSubStatFamily::HP144),
        weapon_base: WeaponBaseATKFamily::ATK542,
        star: 5,
        #[cfg(not(target_family = "wasm"))]
        effect: Some(locale!(
            zh_cn: "治疗加成提升4%/5%/6%/7%/8%。进行治疗时，装备者获得「告真的蜜酿」：生命值上限提升4%/5%/6%/7%/8%，持续10秒，至多叠加3层；并基于装备者生命值上限超过40000的部分，每1000点提升队伍中自己的当前场上角色攻击力0.4%/0.5%/0.6%/0.7%/0.8%，至多提升8%/10%/12%/14%/16%。队伍中附近的角色触发冻结或星扩散反应后的5秒内，生命值上限与攻击力提升效果额外提高75%。装备者处于队伍后台时依然能触发上述效果。",
            en: "Healing Bonus is increased by 4%/5%/6%/7%/8%. When the equipping character heals, they gain Nectar for 10s, increasing Max HP by 4%/5%/6%/7%/8%, up to 3 stacks. Based on the equipping character's Max HP above 40,000, every 1,000 points increases the current active party member's ATK by 0.4%/0.5%/0.6%/0.7%/0.8%, up to 8%/10%/12%/14%/16%. For 5s after a nearby party member triggers Freeze or Stellar Swirl, the Max HP and ATK increases are increased by 75%. These effects can trigger while the wielder is off-field."
        )),
        #[cfg(not(target_family = "wasm"))]
        name_locale: locale!(zh_cn: "漩流颂歌", en: "Hymn of the Maelstrom"),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG_DATA: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "stacks",
            title: locale!(zh_cn: "「告真的蜜酿」层数", en: "Nectar Stacks"),
            config: ItemConfigType::Float { min: 0.0, max: 3.0, default: 3.0 },
        },
        ItemConfig {
            name: "enhanced",
            title: locale!(zh_cn: "冻结/星扩散强化", en: "Freeze/Stellar Swirl Enhancement"),
            config: ItemConfigType::Bool { default: false },
        },
    ]);

    fn get_effect<A: Attribute>(
        _: &CharacterCommonData,
        config: &WeaponConfig,
    ) -> Option<Box<dyn WeaponEffect<A>>> {
        match *config {
            WeaponConfig::HymnOfTheMaelstrom { stacks, enhanced } => {
                Some(Box::new(HymnOfTheMaelstromEffect { stacks, enhanced }))
            }
            _ => None,
        }
    }
}