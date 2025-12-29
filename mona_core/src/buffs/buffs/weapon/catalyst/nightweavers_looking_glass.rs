use crate::attribute::{Attribute, AttributeName};
use crate::buffs::{Buff, BuffConfig};
use crate::buffs::buff::BuffMeta;
use crate::buffs::buff_meta::{BuffFrom, BuffGenre, BuffImage, BuffMetaData};
use crate::buffs::buff_name::BuffName;
use crate::common::i18n::locale;
use crate::common::item_config_type::{ItemConfig, ItemConfigType};
use crate::weapon::WeaponName;

pub struct BuffNightweaversLookingGlass {
    pub refine: f64,
    pub northernmost_runo_active: bool,  // 终北圣言激活
    pub crescent_verse_active: bool,     // 朔月诗篇激活
}

impl<A: Attribute> Buff<A> for BuffNightweaversLookingGlass {
    fn change_attribute(&self, attribute: &mut A) {
        // 「终北圣言」效果与「朔月诗篇」效果同时存在时，为队友提供反应伤害提升
        // 注意：给装备者的元素精通加成不在 buff 中实现，由武器被动直接提供
        if self.northernmost_runo_active && self.crescent_verse_active {
            // 绽放反应伤害提升: 120%/150%/180%/210%/240%
            let bloom_bonus = self.refine * 0.30 + 0.90;
            attribute.set_value_by(AttributeName::EnhanceBloom, "千年的祷咏歌", bloom_bonus);
            
            // 超绽放、烈绽放反应伤害提升: 80%/100%/120%/140%/160%
            let hyperbloom_burgeon_bonus = self.refine * 0.20 + 0.60;
            attribute.set_value_by(AttributeName::EnhanceHyperbloom, "千年的祷咏歌", hyperbloom_burgeon_bonus);
            attribute.set_value_by(AttributeName::EnhanceBurgeon, "千年的祷咏歌", hyperbloom_burgeon_bonus);
            
            // 月绽放反应伤害提升: 40%/50%/60%/70%/80%
            let moonbloom_bonus = self.refine * 0.10 + 0.30;
            attribute.set_value_by(AttributeName::EnhanceMoonbloom, "千年的祷咏歌", moonbloom_bonus);
        }
    }
}

impl BuffMeta for BuffNightweaversLookingGlass {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::NightweaversLookingGlass,
        name_locale: locale!(
            zh_cn: "纺夜天镜-千年的祷咏歌",
            en: "Nightweaver's Looking Glass - Millennial Ode",
        ),
        image: BuffImage::Weapon(WeaponName::NightweaversLookingGlass),
        genre: BuffGenre::Weapon,
        description: Some(locale!(
            zh_cn: "「终北圣言」效果与「朔月诗篇」效果同时存在时，队伍中附近的所有角色触发的绽放反应造成的伤害提升120%/150%/180%/210%/240%，超绽放、烈绽放反应造成的伤害提升80%/100%/120%/140%/160%，月绽放反应伤害提升40%/50%/60%/70%/80%，该效果无法叠加。装备者处于队伍后台时也能触发效果。",
            en: "When the Northernmost Runo and Crescent Verse effects are both active, all nearby party members' Bloom reaction DMG is increased by 120%/150%/180%/210%/240%, Hyperbloom and Burgeon reaction DMG is increased by 80%/100%/120%/140%/160%, and Lunar-Bloom reaction DMG is increased by 40%/50%/60%/70%/80%. This effect cannot stack. This effect will still trigger even if the character equipping this weapon is not on the field.",
        )),
        from: BuffFrom::Weapon(WeaponName::NightweaversLookingGlass),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig::REFINE,
        ItemConfig {
            name: "northernmost_runo_active",
            title: locale!(
                zh_cn: "「终北圣言」激活",
                en: "Northernmost Runo Active",
            ),
            config: ItemConfigType::Bool { default: true },
        },
        ItemConfig {
            name: "crescent_verse_active",
            title: locale!(
                zh_cn: "「朔月诗篇」激活",
                en: "Crescent Verse Active"
            ),
            config: ItemConfigType::Bool { default: true },
        }
    ]);

    fn create<A: Attribute>(b: &BuffConfig) -> Box<dyn Buff<A>> {
        let (refine, northernmost_runo_active, crescent_verse_active) = match *b {
            BuffConfig::NightweaversLookingGlass { refine, northernmost_runo_active, crescent_verse_active } => 
                (refine as f64, northernmost_runo_active, crescent_verse_active),
            _ => (1.0, false, false)
        };

        Box::new(BuffNightweaversLookingGlass {
            refine,
            northernmost_runo_active,
            crescent_verse_active,
        })
    }
}
