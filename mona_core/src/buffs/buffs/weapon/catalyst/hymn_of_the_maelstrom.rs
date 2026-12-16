use crate::attribute::{Attribute, AttributeCommon, AttributeName};
use crate::buffs::{Buff, BuffConfig};
use crate::buffs::buff::BuffMeta;
use crate::buffs::buff_meta::{BuffFrom, BuffGenre, BuffImage, BuffMetaData};
use crate::buffs::buff_name::BuffName;
use crate::common::i18n::locale;
use crate::common::item_config_type::{ItemConfig, ItemConfigType};
use crate::weapon::WeaponName;

pub struct BuffHymnOfTheMaelstrom {
    pub refine: usize,
    pub hp: f64,
    pub stacks: f64,
    pub enhanced: bool,
}

impl<A: Attribute> Buff<A> for BuffHymnOfTheMaelstrom {
    fn change_attribute(&self, attribute: &mut A) {
        let refine = self.refine.clamp(1, 5) as f64;
        let stacks = self.stacks.clamp(0.0, 3.0);
        let multiplier = if self.enhanced { 1.75 } else { 1.0 };
        // 每层「告真的蜜酿」使每 1000 点超过 40000 的生命值对应的攻击力倍率和上限都增加，
        // 冻结/星扩散强化时整体提高 75%。
        let per_1000 = (0.003 + 0.001 * refine) * stacks * multiplier;
        let cap = (0.06 + 0.02 * refine) * stacks * multiplier;
        let bonus = ((self.hp - 40000.0).max(0.0) / 1000.0 * per_1000).min(cap);
        attribute.add_atk_percentage("BUFF: 漩流颂歌", bonus);
    }
}

impl BuffMeta for BuffHymnOfTheMaelstrom {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::HymnOfTheMaelstrom,
        name_locale: locale!(zh_cn: "漩流颂歌·告真的蜜酿", en: "Hymn of the Maelstrom - Nectar"),
        image: BuffImage::Weapon(WeaponName::HymnOfTheMaelstrom),
        genre: BuffGenre::Weapon,
        description: Some(locale!(
            zh_cn: "基于装备者生命值上限超过40000的部分，使当前场角色获得攻击力提升，至多提升8%/10%/12%/14%/16%；冻结或星扩散强化时提高75%。",
            en: "Increases the current active character's ATK based on the wielder's Max HP above 40,000, up to 8%/10%/12%/14%/16%; increased by 75% after Freeze or Stellar Swirl."
        )),
        from: BuffFrom::Weapon(WeaponName::HymnOfTheMaelstrom),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig::REFINE,
        ItemConfig {
            name: "hp",
            title: locale!(zh_cn: "装备者生命值", en: "Wielder's HP"),
            config: ItemConfigType::Float { min: 0.0, max: 60000.0, default: 60000.0 },
        },
        ItemConfig {
            name: "stacks",
            title: locale!(zh_cn: "「告真的蜜酿」层数", en: "Nectar Stacks"),
            config: ItemConfigType::Float { min: 0.0, max: 3.0, default: 3.0 },
        },
        ItemConfig {
            name: "enhanced",
            title: locale!(zh_cn: "冻结/星扩散强化", en: "Freeze/Stellar Swirl Enhancement"),
            config: ItemConfigType::Bool { default: true },
        },
    ]);

    fn create<A: Attribute>(config: &BuffConfig) -> Box<dyn Buff<A>> {
        let (refine, hp, stacks, enhanced) = match *config {
            BuffConfig::HymnOfTheMaelstrom { refine, hp, stacks, enhanced } => (refine, hp, stacks, enhanced),
            _ => (1, 50000.0, 3.0, false),
        };
        Box::new(BuffHymnOfTheMaelstrom { refine, hp, stacks, enhanced })
    }
}