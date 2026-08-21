use crate::attribute::{Attribute, AttributeName, AttributeCommon};
use crate::buffs::{Buff, BuffConfig};
use crate::buffs::buff::BuffMeta;
use crate::buffs::buff_meta::{BuffFrom, BuffGenre, BuffImage, BuffMetaData};
use crate::buffs::buff_name::BuffName;
use crate::character::CharacterName;
use crate::common::item_config_type::{ItemConfig, ItemConfigType};

pub struct BuffTravelerElements {
    pub anemo: bool,
    pub geo: bool,
    pub electro: bool,
    pub dendro: bool,
    pub hydro: bool,
    pub pyro: bool,
    pub cryo: bool,
}

impl<A: Attribute> Buff<A> for BuffTravelerElements {
    fn change_attribute(&self, attribute: &mut A) {
        if self.anemo {
            attribute.set_value_by(AttributeName::CriticalBase, "BUFF: 旅行者-强化共鸣 (风)", 0.1);
        }
        if self.geo {
            attribute.add_def_percentage("BUFF: 旅行者-强化共鸣 (岩)", 0.2);
        }
        if self.electro {
            attribute.set_value_by(AttributeName::Recharge, "BUFF: 旅行者-强化共鸣 (雷)", 0.2);
        }
        if self.dendro {
            attribute.set_value_by(AttributeName::ElementalMastery, "BUFF: 旅行者-强化共鸣 (草)", 60.0);
        }
        if self.hydro {
            attribute.add_hp_percentage("BUFF: 旅行者-强化共鸣 (水)", 0.2);
        }
        if self.pyro {
            attribute.add_atk_percentage("BUFF: 旅行者-强化共鸣 (火)", 0.2);
        }
        if self.cryo {
            attribute.set_value_by(AttributeName::CriticalDamageBase, "BUFF: 旅行者-强化共鸣 (冰)", 0.2);
        }
    }
}

pub struct BuffTravelerEnhancedAttribute {
    pub first: bool,
    pub second: bool,
}

impl<A: Attribute> Buff<A> for BuffTravelerEnhancedAttribute {
    fn change_attribute(&self, attribute: &mut A) {
        if self.first {
            attribute.set_value_by(AttributeName::ATKBase, "BUFF: 旅行者-强化属性（第一项）", 3.0);
        }
        if self.second {
            attribute.set_value_by(AttributeName::ATKBase, "BUFF: 旅行者-强化属性（第二项）", 7.0);
            attribute.set_value_by(AttributeName::ElementalMastery, "BUFF: 旅行者-强化属性（第二项）", 15.0);
            attribute.set_value_by(AttributeName::HPBase, "BUFF: 旅行者-强化属性（第二项）", 50.0);
        }
    }
}

impl BuffMeta for BuffTravelerEnhancedAttribute {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::TravelerEnhancedAttribute,
        name_locale: crate::common::i18n::locale!(
            zh_cn: "旅行者-强化属性",
            en: "Traveler-Enhanced Attributes",
        ),
        image: BuffImage::Avatar(CharacterName::AetherAnemo),
        genre: BuffGenre::Character,
        description: Some(crate::common::i18n::locale!(
            zh_cn: "第一项强化：基础攻击力+3；第二项强化：基础攻击力+7、元素精通+15、基础生命值+50。",
            en: "First Enhancement: Base ATK +3; Second Enhancement: Base ATK +7, Elemental Mastery +15, and Base HP +50.",
        )),
        from: BuffFrom::Character(CharacterName::AetherAnemo),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "first",
            title: crate::common::i18n::locale!(zh_cn: "第一项强化：基础攻击力+3", en: "First Enhancement: Base ATK +3"),
            config: ItemConfigType::Bool { default: true },
        },
        ItemConfig {
            name: "second",
            title: crate::common::i18n::locale!(zh_cn: "第二项强化：基础攻击力+7、元素精通+15、基础生命值+50", en: "Second Enhancement: Base ATK +7, Elemental Mastery +15, Base HP +50"),
            config: ItemConfigType::Bool { default: true },
        },
    ]);

    fn create<A: Attribute>(b: &BuffConfig) -> Box<dyn Buff<A>> {
        let (first, second) = match *b {
            BuffConfig::TravelerEnhancedAttribute { first, second } => (first, second),
            _ => (false, false),
        };
        Box::new(BuffTravelerEnhancedAttribute { first, second })
    }
}

impl BuffMeta for BuffTravelerElements {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::TravelerElements,
        name_locale: crate::common::i18n::locale!(
            zh_cn: "旅行者-强化共鸣",
            en: "Traveler-Enhanced Resonance",
        ),
        image: BuffImage::Avatar(CharacterName::AetherAnemo),
        genre: BuffGenre::Character,
        description: Some(crate::common::i18n::locale!(
            zh_cn: "每与一种元素进行过共鸣，旅行者便会获得对应的属性提升",
            en: "Every time the Traveler resonates with an element, they gain a corresponding attribute boost.",
        )),
        from: BuffFrom::Character(CharacterName::AetherAnemo),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "anemo",
            title: crate::common::i18n::locale!(zh_cn: "风元素共鸣 (10%暴击)", en: "Anemo Resonance"),
            config: ItemConfigType::Bool { default: true }
        },
        ItemConfig {
            name: "geo",
            title: crate::common::i18n::locale!(zh_cn: "岩元素共鸣 (20%防御)", en: "Geo Resonance"),
            config: ItemConfigType::Bool { default: true }
        },
        ItemConfig {
            name: "electro",
            title: crate::common::i18n::locale!(zh_cn: "雷元素共鸣 (20%充能)", en: "Electro Resonance"),
            config: ItemConfigType::Bool { default: true }
        },
        ItemConfig {
            name: "dendro",
            title: crate::common::i18n::locale!(zh_cn: "草元素共鸣 (60精通)", en: "Dendro Resonance"),
            config: ItemConfigType::Bool { default: true }
        },
        ItemConfig {
            name: "hydro",
            title: crate::common::i18n::locale!(zh_cn: "水元素共鸣 (20%生命)", en: "Hydro Resonance"),
            config: ItemConfigType::Bool { default: true }
        },
        ItemConfig {
            name: "pyro",
            title: crate::common::i18n::locale!(zh_cn: "火元素共鸣 (20%攻击)", en: "Pyro Resonance"),
            config: ItemConfigType::Bool { default: true }
        },
        ItemConfig {
            name: "cryo",
            title: crate::common::i18n::locale!(zh_cn: "冰元素共鸣 (20%爆伤)", en: "Cryo Resonance"),
            config: ItemConfigType::Bool { default: true }
        },
    ]);

    fn create<A: Attribute>(b: &BuffConfig) -> Box<dyn Buff<A>> {
        match *b {
            BuffConfig::TravelerElements { anemo, geo, electro, dendro, hydro, pyro, cryo } => {
                Box::new(BuffTravelerElements {
                    anemo, geo, electro, dendro, hydro, pyro, cryo
                })
            },
            _ => Box::new(BuffTravelerElements {
                anemo: false, geo: false, electro: false, dendro: false, hydro: false, pyro: false, cryo: false
            })
        }
    }
}
