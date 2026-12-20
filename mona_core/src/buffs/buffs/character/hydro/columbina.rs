use crate::attribute::{Attribute, AttributeName, AttributeCommon};
use crate::buffs::{Buff, BuffConfig};
use crate::buffs::buff::BuffMeta;
use crate::buffs::buff_meta::{BuffFrom, BuffGenre, BuffImage, BuffMetaData};
use crate::buffs::buff_name::BuffName;
use crate::character::CharacterName;
use crate::character::characters::hydro::columbina::COLUMBINA_SKILL;
use crate::common::item_config_type::{ItemConfig, ItemConfigType, ConfigElements8Multi};
use crate::common::Element;

pub struct BuffColumbinaP1 {
    pub hp: f64,
}

impl<A: Attribute> Buff<A> for BuffColumbinaP1 {
    fn change_attribute(&self, attribute: &mut A) {
        let v = (self.hp / 1000.0 * 0.002).min(0.07);
        attribute.set_value_by(AttributeName::EnhanceMoonelectroBase, "哥伦比娅-「月兆祝赐·借汝月光」", v);
        attribute.set_value_by(AttributeName::EnhanceMoonbloomBase, "哥伦比娅-「月兆祝赐·借汝月光」", v);
        attribute.set_value_by(AttributeName::EnhanceMoonCrystallizeBase, "哥伦比娅-「月兆祝赐·借汝月光」", v);
    }
}

impl BuffMeta for BuffColumbinaP1 {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::ColumbinaP1,
        name_locale: crate::common::i18n::locale!(
            zh_cn: "哥伦比娅-「月兆祝赐·借汝月光」",
            en: "Columbina-「Moondew Blessing: Borrow Thy Moonlight」",
        ),
        image: BuffImage::Avatar(CharacterName::Columbina),
        genre: BuffGenre::Character,
        description: Some(crate::common::i18n::locale!(
            zh_cn: "基于哥伦比娅的生命值上限，提升队伍中角色造成的月曜反应的基础伤害。",
            en: "Based on Columbina's Max HP, increases team member's Moon Reaction base DMG.",
        )),
        from: BuffFrom::Character(CharacterName::Columbina),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "hp",
            title: crate::common::i18n::locale!(
                zh_cn: "哥伦比娅生命值",
                en: "Columbina Max HP",
            ),
            config: ItemConfigType::Float { min: 0.0, max: 35000.0, default: 35000.0 },
        }
    ]);

    fn create<A: Attribute>(b: &BuffConfig) -> Box<dyn Buff<A>> {
        let hp = match *b {
            BuffConfig::ColumbinaP1 { hp } => hp,
            _ => 0.0
        };
        Box::new(BuffColumbinaP1 { hp })
    }
}

pub struct BuffColumbinaQ {
    pub level: usize,
}

impl<A: Attribute> Buff<A> for BuffColumbinaQ {
    fn change_attribute(&self, attribute: &mut A) {
        let bonus = COLUMBINA_SKILL.q_reaction_bonus[(self.level - 1).min(14)];
        attribute.set_value_by(AttributeName::EnhanceMoonReaction, "哥伦比娅-「月之领域」", bonus);
    }
}

impl BuffMeta for BuffColumbinaQ {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::ColumbinaQ,
        name_locale: crate::common::i18n::locale!(
            zh_cn: "哥伦比娅-「她的乡愁·月之领域」",
            en: "Columbina-「Moonlit Melancholy: Lunar Domain」",
        ),
        image: BuffImage::Avatar(CharacterName::Columbina),
        genre: BuffGenre::Character,
        description: Some(crate::common::i18n::locale!(
            zh_cn: "月之领域：队伍中当前场上角色的月曜反应增伤提升。",
            en: "Lunar Domain: Active character's Moon Reaction DMG bonus is increased.",
        )),
        from: BuffFrom::Character(CharacterName::Columbina),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "level",
            title: crate::common::i18n::locale!(
                zh_cn: "元素爆发等级",
                en: "Elemental Burst Level",
            ),
            config: ItemConfigType::Int { min: 1, max: 15, default: 10 },
        }
    ]);

    fn create<A: Attribute>(b: &BuffConfig) -> Box<dyn Buff<A>> {
        let level = match *b {
            BuffConfig::ColumbinaQ { level } => level,
            _ => 10
        };
        Box::new(BuffColumbinaQ { level })
    }
}

pub struct BuffColumbinaC2 {
    pub hp: f64,
    pub type_index: usize,
}

impl<A: Attribute> Buff<A> for BuffColumbinaC2 {
    fn change_attribute(&self, attribute: &mut A) {
        match self.type_index {
            1 => {
                attribute.set_value_by(AttributeName::ATKFixed, "哥伦比娅-「为夜增辉，与君遥伴」(月感电攻击提升)", self.hp * 0.01);
            },
            2 => {
                attribute.set_value_by(AttributeName::ElementalMastery, "哥伦比娅-「为夜增辉，与君遥伴」(月绽放精通提升)", self.hp * 0.0035);
            },
            3 => {
                attribute.set_value_by(AttributeName::DEFFixed, "哥伦比娅-「为夜增辉，与君遥伴」(月结晶防御提升)", self.hp * 0.01);
            },
            _ => {}
        }
    }
}

impl BuffMeta for BuffColumbinaC2 {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::ColumbinaC2,
        name_locale: crate::common::i18n::locale!(
            zh_cn: "哥伦比娅-「为夜增辉，与君遥伴」",
            en: "Columbina-「Lunar Omen: Full Splendor」",
        ),
        image: BuffImage::Avatar(CharacterName::Columbina),
        genre: BuffGenre::Character,
        description: Some(crate::common::i18n::locale!(
            zh_cn: "依据积攒引力值最多的反应类型，提升当前角色的攻击/精通/防御。",
            en: "Increases active character's ATK/EM/DEF based on the reaction type.",
        )),
        from: BuffFrom::Character(CharacterName::Columbina),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "hp",
            title: crate::common::i18n::locale!(
                zh_cn: "哥伦比娅生命值",
                en: "Columbina Max HP",
            ),
            config: ItemConfigType::Float { min: 0.0, max: 200000.0, default: 30000.0 },
        },
        ItemConfig {
            name: "type_index",
            title: crate::common::i18n::locale!(
                zh_cn: "对应提升类型",
                en: "Bonus Type",
            ),
            config: ItemConfigType::Option {
                options: "无,月感电(攻击提升),月绽放(精通提升),月结晶(防御提升)",
                default: 0
            }
        }
    ]);

    fn create<A: Attribute>(b: &BuffConfig) -> Box<dyn Buff<A>> {
        let (hp, type_index) = match *b {
            BuffConfig::ColumbinaC2 { hp, type_index } => (hp, type_index),
            _ => (0.0, 0)
        };
        Box::new(BuffColumbinaC2 { hp, type_index })
    }
}

pub struct BuffColumbinaConstellation {
    pub constellation: usize,
}

impl<A: Attribute> Buff<A> for BuffColumbinaConstellation {
    fn change_attribute(&self, attribute: &mut A) {
        let mut elevated = 0.0;
        if self.constellation >= 1 { elevated += 0.015; }
        if self.constellation >= 2 { elevated += 0.07; }
        if self.constellation >= 3 { elevated += 0.015; }
        if self.constellation >= 4 { elevated += 0.015; }
        if self.constellation >= 5 { elevated += 0.015; }
        if self.constellation >= 6 { elevated += 0.07; }

        if elevated > 0.0 {
            attribute.set_value_by(AttributeName::ElevateMoonReaction, "哥伦比娅-「多重之月擢升」", elevated);
        }
    }
}

impl BuffMeta for BuffColumbinaConstellation {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::ColumbinaConstellation,
        name_locale: crate::common::i18n::locale!(
            zh_cn: "哥伦比娅-「多重之月擢升」",
            en: "Columbina-「Elevated Moon Reaction」",
        ),
        image: BuffImage::Avatar(CharacterName::Columbina),
        genre: BuffGenre::Character,
        description: Some(crate::common::i18n::locale!(
            zh_cn: "根据命座提升月曜反应伤害。",
            en: "Increases Moon Reaction DMG based on constellation level.",
        )),
        from: BuffFrom::Character(CharacterName::Columbina),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "constellation",
            title: crate::common::i18n::locale!(
                zh_cn: "命座",
                en: "Constellation",
            ),
            config: ItemConfigType::Int { min: 0, max: 6, default: 0 },
        }
    ]);

    fn create<A: Attribute>(b: &BuffConfig) -> Box<dyn Buff<A>> {
        let constellation = match *b {
            BuffConfig::ColumbinaConstellation { constellation } => constellation,
            _ => 0
        };
        Box::new(BuffColumbinaConstellation { constellation })
    }
}

pub struct BuffColumbinaC6 {
    pub elements: ConfigElements8Multi,
}

impl<A: Attribute> Buff<A> for BuffColumbinaC6 {
    fn change_attribute(&self, attribute: &mut A) {
        let name = "哥伦比娅-「夜昏且暗，且随月光」";
        if self.elements.hydro { attribute.set_value_by(AttributeName::CriticalDamageHydro, name, 0.8); }
        if self.elements.electro { attribute.set_value_by(AttributeName::CriticalDamageElectro, name, 0.8); }
        if self.elements.dendro { attribute.set_value_by(AttributeName::CriticalDamageDendro, name, 0.8); }
        if self.elements.geo { attribute.set_value_by(AttributeName::CriticalDamageGeo, name, 0.8); }
    }
}

impl BuffMeta for BuffColumbinaC6 {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::ColumbinaC6,
        name_locale: crate::common::i18n::locale!(
            zh_cn: "哥伦比娅-「夜昏且暗，且随月光」",
            en: "Columbina-「Moonlit Melancholy: Night and Moonlight」",
        ),
        image: BuffImage::Avatar(CharacterName::Columbina),
        genre: BuffGenre::Character,
        description: Some(crate::common::i18n::locale!(
            zh_cn: "触发月曜反应后，提升对应元素类型的暴击伤害。",
            en: "Increases CRIT DMG of the corresponding element after triggering a Moon Reaction.",
        )),
        from: BuffFrom::Character(CharacterName::Columbina),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "elements",
            title: crate::common::i18n::locale!(
                zh_cn: "触发反应的元素",
                en: "Elements",
            ),
            config: ItemConfigType::Element8Multi { default: ConfigElements8Multi {
                pyro: false,
                electro: false,
                dendro: false,
                cryo: false,
                anemo: false,
                geo: false,
                hydro: true,
                physical: false,
            } },
        }
    ]);

    fn create<A: Attribute>(b: &BuffConfig) -> Box<dyn Buff<A>> {
        let elements = match *b {
            BuffConfig::ColumbinaC6 { elements } => elements,
            _ => ConfigElements8Multi::default()
        };
        Box::new(BuffColumbinaC6 { elements })
    }
}
