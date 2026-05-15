use crate::attribute::{Attribute, AttributeCommon, AttributeName};
use crate::buffs::{Buff, BuffConfig};
use crate::buffs::buff::BuffMeta;
use crate::buffs::buff_meta::{BuffFrom, BuffGenre, BuffImage, BuffMetaData};
use crate::buffs::buff_name::BuffName;
use crate::character::CharacterName;
use crate::common::i18n::locale;
use crate::common::item_config_type::{ItemConfig, ItemConfigType};

// 天赋1：栖地考察 - 每100点防御力提升0.7%月结晶反应基础伤害，至多14%
pub struct BuffLinneaTalent1 {
    pub def: f64,
}

impl<A: Attribute> Buff<A> for BuffLinneaTalent1 {
    fn change_attribute(&self, attribute: &mut A) {
        let value = (self.def / 100.0 * 0.007).min(0.14);
        attribute.set_value_by(AttributeName::EnhanceMoonCrystallizeBase, "莉奈娅-「栖地考察」", value);
    }
}

impl BuffMeta for BuffLinneaTalent1 {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::LinneaTalent1,
        name_locale: locale!(
            zh_cn: "莉奈娅-「栖地考察」",
            en: "Linnea-「Campsite Survey」"
        ),
        image: BuffImage::Avatar(CharacterName::Linnea),
        genre: BuffGenre::Character,
        description: Some(locale!(
            zh_cn: "每100点防御力都将提升0.7%月结晶反应的基础伤害，至多通过这种方式提升14%伤害。",
            en: "Every 100 points of DEF will increase the base DMG of Moon Crystallization reactions by 0.7%. A maximum increase of 14% DMG can be gained this way."
        )),
        from: BuffFrom::Character(CharacterName::Linnea),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "def",
            title: locale!(zh_cn: "莉奈娅的防御力", en: "Linnea's DEF"),
            config: ItemConfigType::Float { default: 2000.0, min: 0.0, max: 2000.0 }
        }
    ]);

    fn create<A: Attribute>(b: &BuffConfig) -> Box<dyn Buff<A>> {
        let def = match *b {
            BuffConfig::LinneaTalent1 { def } => def,
            _ => 0.0
        };
        Box::new(BuffLinneaTalent1 { def })
    }
}

// 天赋2：野外观察手记 - 降低岩元素抗性15%/30%
pub struct BuffLinneaTalent2 {
    pub mode: usize,
}

impl<A: Attribute> Buff<A> for BuffLinneaTalent2 {
    fn change_attribute(&self, attribute: &mut A) {
        let res_minus = match self.mode {
            1 => 0.15,
            2 => 0.30,
            _ => 0.0,
        };
        attribute.set_value_by(AttributeName::ResMinusGeo, "莉奈娅-「野外观察手记」", res_minus);
    }
}

impl BuffMeta for BuffLinneaTalent2 {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::LinneaTalent2,
        name_locale: locale!(
            zh_cn: "莉奈娅-「野外观察手记」",
            en: "Linnea-「Field Observation Notes」"
        ),
        image: BuffImage::Avatar(CharacterName::Linnea),
        genre: BuffGenre::Character,
        description: Some(locale!(
            zh_cn: "露米在场上时降低岩元素抗性15%；月兆·满辉且在场时降低30%。",
            en: "While Lumi is on the field, decreases Geo RES by 15%; decreases by 30% when Full Moon is active and Lumi is on the field."
        )),
        from: BuffFrom::Character(CharacterName::Linnea),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "mode",
            title: locale!(zh_cn: "模式", en: "Mode"),
            config: ItemConfigType::Option { options: "关闭,露米在场上,月兆·满辉且在场", default: 2 }
        }
    ]);

    fn create<A: Attribute>(b: &BuffConfig) -> Box<dyn Buff<A>> {
        let mode = match *b {
            BuffConfig::LinneaTalent2 { mode } => mode,
            _ => 0
        };
        Box::new(BuffLinneaTalent2 { mode })
    }
}

// 天赋3：万类博物图鉴 - 防御力的5%转化为元素精通
pub struct BuffLinneaTalent3 {
    pub def: f64,
}

impl<A: Attribute> Buff<A> for BuffLinneaTalent3 {
    fn change_attribute(&self, attribute: &mut A) {
        attribute.set_value_by(AttributeName::ElementalMastery, "莉奈娅-「万类博物图鉴」", self.def * 0.05);
    }
}

impl BuffMeta for BuffLinneaTalent3 {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::LinneaTalent3,
        name_locale: locale!(
            zh_cn: "莉奈娅-「万类博物图鉴」",
            en: "Linnea-「Compendium of All Things」"
        ),
        image: BuffImage::Avatar(CharacterName::Linnea),
        genre: BuffGenre::Character,
        description: Some(locale!(
            zh_cn: "莉奈娅防御力的5%转化为元素精通。",
            en: "5% of Linnea's DEF is converted to Elemental Mastery."
        )),
        from: BuffFrom::Character(CharacterName::Linnea),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "def",
            title: locale!(zh_cn: "莉奈娅的防御力", en: "Linnea's DEF"),
            config: ItemConfigType::Float { default: 2000.0, min: 0.0, max: 10000.0 }
        }
    ]);

    fn create<A: Attribute>(b: &BuffConfig) -> Box<dyn Buff<A>> {
        let def = match *b {
            BuffConfig::LinneaTalent3 { def } => def,
            _ => 0.0
        };
        Box::new(BuffLinneaTalent3 { def })
    }
}

// 一命：历览编录 - 防御力的75%作为月结晶额外固定伤害，六命时增强至225%
pub struct BuffLinneaC1 {
    pub def: f64,
    pub c6: bool,
}

impl<A: Attribute> Buff<A> for BuffLinneaC1 {
    fn change_attribute(&self, attribute: &mut A) {
        let c6_multiplier = if self.c6 { 1.5 * 2.0 } else { 1.0 };
        let value = self.def * 0.75 * c6_multiplier;
        attribute.set_value_by(AttributeName::MoonCrystallizeExtraFixedDmg, "莉奈娅-「历览编录」", value);
    }
}

impl BuffMeta for BuffLinneaC1 {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::LinneaC1,
        name_locale: locale!(
            zh_cn: "莉奈娅-「历览编录」",
            en: "Linnea-「Comprehensive Chronicle」"
        ),
        image: BuffImage::Avatar(CharacterName::Linnea),
        genre: BuffGenre::Character,
        description: Some(locale!(
            zh_cn: "队伍中角色造成月结晶反应伤害时，将获得基于莉奈娅防御力75%的额外固定伤害。六命时倍率增强为225%。",
            en: "When party members deal Moon Crystallize DMG, extra fixed DMG equal to 75% of Linnea's DEF is added. C6 enhances this to 225%."
        )),
        from: BuffFrom::Character(CharacterName::Linnea),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "def",
            title: locale!(zh_cn: "莉奈娅的防御力", en: "Linnea's DEF"),
            config: ItemConfigType::Float { default: 2000.0, min: 0.0, max: 10000.0 }
        },
        ItemConfig {
            name: "c6",
            title: locale!(zh_cn: "六命「黄金猎犬之梦」", en: "C6: Golden Retriever's Dream"),
            config: ItemConfigType::Bool { default: false }
        }
    ]);

    fn create<A: Attribute>(b: &BuffConfig) -> Box<dyn Buff<A>> {
        let (def, c6) = match *b {
            BuffConfig::LinneaC1 { def, c6 } => (def, c6),
            _ => (0.0, false)
        };
        Box::new(BuffLinneaC1 { def, c6 })
    }
}

// 二命：喜或悲的谕告 - 水/岩元素角色暴击伤害+40%
pub struct BuffLinneaC2 {
    pub is_hydro_or_geo: bool,
}

impl<A: Attribute> Buff<A> for BuffLinneaC2 {
    fn change_attribute(&self, attribute: &mut A) {
        if self.is_hydro_or_geo {
            attribute.set_value_by(AttributeName::CriticalDamageBase, "莉奈娅-「喜或悲的谕告」", 0.4);
        }
    }
}

impl BuffMeta for BuffLinneaC2 {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::LinneaC2,
        name_locale: locale!(
            zh_cn: "莉奈娅-「喜或悲的谕告」",
            en: "Linnea-「Decree of Joy or Sorrow」"
        ),
        image: BuffImage::Avatar(CharacterName::Linnea),
        genre: BuffGenre::Character,
        description: Some(locale!(
            zh_cn: "触发月笼谐奏后8秒内，队伍中所有元素类型为水元素与岩元素的角色暴击伤害提升40%。",
            en: "Hydro/Geo party members gain +40% CRIT DMG. (Implementation grants +40% general CRIT DMG to selected character, covering all damage types they deal)"
        )),
        from: BuffFrom::Character(CharacterName::Linnea),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "is_hydro_or_geo",
            title: locale!(zh_cn: "角色为水/岩元素", en: "Affected character is Hydro/Geo"),
            config: ItemConfigType::Bool { default: true }
        }
    ]);

    fn create<A: Attribute>(b: &BuffConfig) -> Box<dyn Buff<A>> {
        let is_hydro_or_geo = match *b {
            BuffConfig::LinneaC2 { is_hydro_or_geo } => is_hydro_or_geo,
            _ => false
        };
        Box::new(BuffLinneaC2 { is_hydro_or_geo })
    }
}

// 四命：专家的直感觉 - 防御力提升25%/50%
pub struct BuffLinneaC4 {
    pub mode: usize,
}

impl<A: Attribute> Buff<A> for BuffLinneaC4 {
    fn change_attribute(&self, attribute: &mut A) {
        let def_bonus = match self.mode {
            1 => 0.25,
            2 => 0.50,
            _ => 0.0,
        };
        if def_bonus > 0.0 {
            attribute.add_def_percentage("莉奈娅-「专家的直感觉」", def_bonus);
        }
    }
}

impl BuffMeta for BuffLinneaC4 {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::LinneaC4,
        name_locale: locale!(
            zh_cn: "莉奈娅-「专家的直感觉」",
            en: "Linnea-「Expert's Intuition」"
        ),
        image: BuffImage::Avatar(CharacterName::Linnea),
        genre: BuffGenre::Character,
        description: Some(locale!(
            zh_cn: "莉奈娅后台时防御力提升25%；前台时防御力提升50%。",
            en: "When Linnea is off-field, DEF increases by 25%; when on-field, DEF increases by 50%."
        )),
        from: BuffFrom::Character(CharacterName::Linnea),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "mode",
            title: locale!(zh_cn: "效果", en: "Effect"),
            config: ItemConfigType::Option { options: "关闭,莉奈娅后台,莉奈娅前台", default: 1 }
        }
    ]);

    fn create<A: Attribute>(b: &BuffConfig) -> Box<dyn Buff<A>> {
        let mode = match *b {
            BuffConfig::LinneaC4 { mode } => mode,
            _ => 0
        };
        Box::new(BuffLinneaC4 { mode })
    }
}

// 六命：黄金猎犬之梦 - 月结晶反应擢升+25%
pub struct BuffLinneaC6;

impl<A: Attribute> Buff<A> for BuffLinneaC6 {
    fn change_attribute(&self, attribute: &mut A) {
        attribute.set_value_by(AttributeName::ElevateMoonCrystallize, "莉奈娅-「黄金猎犬之梦」", 0.25);
    }
}

impl BuffMeta for BuffLinneaC6 {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::LinneaC6,
        name_locale: locale!(
            zh_cn: "莉奈娅-「黄金猎犬之梦」",
            en: "Linnea-「Golden Retriever's Dream」"
        ),
        image: BuffImage::Avatar(CharacterName::Linnea),
        genre: BuffGenre::Character,
        description: Some(locale!(
            zh_cn: "月兆·满辉状态下，月结晶反应擢升25%。",
            en: "When Full Moon is active, Moon Crystallize reaction DMG is elevated by 25%."
        )),
        from: BuffFrom::Character(CharacterName::Linnea),
    };

    fn create<A: Attribute>(_b: &BuffConfig) -> Box<dyn Buff<A>> {
        Box::new(BuffLinneaC6)
    }
}
