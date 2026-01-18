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
            config: ItemConfigType::Bool { default: false }
        },
        ItemConfig {
            name: "geo",
            title: crate::common::i18n::locale!(zh_cn: "岩元素共鸣 (20%防御)", en: "Geo Resonance"),
            config: ItemConfigType::Bool { default: false }
        },
        ItemConfig {
            name: "electro",
            title: crate::common::i18n::locale!(zh_cn: "雷元素共鸣 (20%充能)", en: "Electro Resonance"),
            config: ItemConfigType::Bool { default: false }
        },
        ItemConfig {
            name: "dendro",
            title: crate::common::i18n::locale!(zh_cn: "草元素共鸣 (60精通)", en: "Dendro Resonance"),
            config: ItemConfigType::Bool { default: false }
        },
        ItemConfig {
            name: "hydro",
            title: crate::common::i18n::locale!(zh_cn: "水元素共鸣 (20%生命)", en: "Hydro Resonance"),
            config: ItemConfigType::Bool { default: false }
        },
        ItemConfig {
            name: "pyro",
            title: crate::common::i18n::locale!(zh_cn: "火元素共鸣 (20%攻击)", en: "Pyro Resonance"),
            config: ItemConfigType::Bool { default: false }
        },
        ItemConfig {
            name: "cryo",
            title: crate::common::i18n::locale!(zh_cn: "冰元素共鸣 (20%爆伤)", en: "Cryo Resonance"),
            config: ItemConfigType::Bool { default: false }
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
