use crate::attribute::{Attribute, AttributeName};
use crate::buffs::{Buff, BuffConfig};
use crate::buffs::buff::BuffMeta;
use crate::buffs::buff_meta::{BuffFrom, BuffGenre, BuffImage, BuffMetaData};
use crate::buffs::buff_name::BuffName;
use crate::character::CharacterName;
use crate::character::characters::pyro::nicole::NICOLE_SKILL;
use crate::common::Element;
use crate::common::i18n::locale;
use crate::common::item_config_type::{ConfigElements8Multi, ItemConfig, ItemConfigType};

pub struct BuffNicoleE {
    pub nicole_atk: f64,
    pub e_level: usize,
    pub ascended: bool,
    pub c2: bool,
}

impl<A: Attribute> Buff<A> for BuffNicoleE {
    fn change_attribute(&self, attribute: &mut A) {
        let idx = (self.e_level.max(1) - 1).min(14);
        let scale = NICOLE_SKILL.e_blessing_atk_scale[idx];
        let cap = NICOLE_SKILL.e_blessing_atk_cap[idx];
        let mut value = (self.nicole_atk * scale).min(cap);
        if self.ascended {
            value += 300.0;
        }
        if self.c2 {
            value += 300.0;
        }
        attribute.set_value_by(AttributeName::ATKFixed, "BUFF：尼可-「虚己之赐」", value);
    }
}

impl BuffMeta for BuffNicoleE {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::NicoleE,
        name_locale: locale!(
            zh_cn: "尼可-「虚己之赐」",
            en: "Nicole-「Self-Renunciation」",
        ),
        image: BuffImage::Avatar(CharacterName::Nicole),
        genre: BuffGenre::Character,
        description: Some(locale!(
            zh_cn: "尼可元素战技为队友附加攻击力加成。基础值依据尼可的攻击力 × 战技等级倍率，受到上限限制。升变为「圣祝之引」后额外+300点攻击力，二命再额外+300点攻击力。",
            en: "Nicole's Elemental Skill grants ATK to allies, scaled by her ATK and skill level (capped). Ascended to Sacred Guidance: +300 flat ATK. C2: additional +300 flat ATK."
        )),
        from: BuffFrom::Character(CharacterName::Nicole),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "nicole_atk",
            title: locale!(
                zh_cn: "尼可的攻击力",
                en: "Nicole's ATK"
            ),
            config: ItemConfigType::Float { min: 0.0, max: 4000.0, default: 4000.0 }
        },
        ItemConfig {
            name: "e_level",
            title: locale!(
                zh_cn: "元素战技等级",
                en: "E Skill Level"
            ),
            config: ItemConfigType::Int { min: 1, max: 15, default: 10 }
        },
        ItemConfig {
            name: "ascended",
            title: locale!(
                zh_cn: "升变为「圣祝之引」(+300攻击力)",
                en: "Sacred Guidance (+300 ATK)"
            ),
            config: ItemConfigType::Bool { default: true }
        },
        ItemConfig {
            name: "c2",
            title: locale!(
                zh_cn: "二命额外提升 (+300攻击力)",
                en: "C2 (+300 ATK)"
            ),
            config: ItemConfigType::Bool { default: false }
        },
    ]);

    fn create<A: Attribute>(b: &BuffConfig) -> Box<dyn Buff<A>> {
        let (nicole_atk, e_level, ascended, c2) = match *b {
            BuffConfig::NicoleE { nicole_atk, e_level, ascended, c2 } => (nicole_atk, e_level, ascended, c2),
            _ => (4000.0, 10, true, false)
        };
        Box::new(BuffNicoleE { nicole_atk, e_level, ascended, c2 })
    }
}

pub struct BuffNicoleC2 {
    pub elements: ConfigElements8Multi,
}

impl<A: Attribute> Buff<A> for BuffNicoleC2 {
    fn change_attribute(&self, attribute: &mut A) {
        for element in self.elements.collect_elements() {
            let attr = match element {
                Element::Pyro => AttributeName::ResMinusPyro,
                Element::Hydro => AttributeName::ResMinusHydro,
                Element::Cryo => AttributeName::ResMinusCryo,
                Element::Electro => AttributeName::ResMinusElectro,
                Element::Anemo => AttributeName::ResMinusAnemo,
                Element::Geo => AttributeName::ResMinusGeo,
                Element::Dendro => AttributeName::ResMinusDendro,
                Element::Physical => continue, // 角色不存在物理元素类型
            };
            attribute.set_value_by(attr, "BUFF：尼可C2", 0.25);
        }
    }
}

impl BuffMeta for BuffNicoleC2 {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::NicoleC2,
        name_locale: locale!(
            zh_cn: "尼可-「我要教导你，指引你应走的路」",
            en: "Nicole-C2",
        ),
        image: BuffImage::Avatar(CharacterName::Nicole),
        genre: BuffGenre::Character,
        description: Some(locale!(
            zh_cn: "尼可二命：圣祝之引还会依据角色的元素类型，使附近敌人的对应元素抗性降低25%，同元素类型的元素抗性降低效果不能叠加。",
            en: "Nicole C2: Enemies hit by Sacred Guidance bearer have RES of bearer's element decreased by 25%. Same-element doesn't stack. (Multi-select; physical option ignored)"
        )),
        from: BuffFrom::Character(CharacterName::Nicole),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "elements",
            title: locale!(
                zh_cn: "角色的元素类型（可多选）",
                en: "Bearer Element(s)"
            ),
            config: ItemConfigType::Element8Multi { default: ConfigElements8Multi {
                pyro: true, hydro: true, cryo: true, electro: true,
                anemo: true, geo: true, dendro: true, physical: false,
            } }
        },
    ]);

    fn create<A: Attribute>(b: &BuffConfig) -> Box<dyn Buff<A>> {
        let elements = match *b {
            BuffConfig::NicoleC2 { elements } => elements,
            _ => ConfigElements8Multi::default()
        };
        Box::new(BuffNicoleC2 { elements })
    }
}

pub struct BuffNicoleC4 {
    pub nicole_atk: f64,
    pub rate: f64,
}

impl<A: Attribute> Buff<A> for BuffNicoleC4 {
    fn change_attribute(&self, attribute: &mut A) {
        let v = self.nicole_atk * 0.70 * self.rate;
        attribute.set_value_by(AttributeName::ExtraDmgNormalAttack, "BUFF：尼可C4「先导之佑」", v);
        attribute.set_value_by(AttributeName::ExtraDmgChargedAttack, "BUFF：尼可C4「先导之佑」", v);
        attribute.set_value_by(AttributeName::ExtraDmgPlungingAttack, "BUFF：尼可C4「先导之佑」", v);
        attribute.set_value_by(AttributeName::ExtraDmgElementalSkill, "BUFF：尼可C4「先导之佑」", v);
        attribute.set_value_by(AttributeName::ExtraDmgElementalBurst, "BUFF：尼可C4「先导之佑」", v);
    }
}

impl BuffMeta for BuffNicoleC4 {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::NicoleC4,
        name_locale: locale!(
            zh_cn: "尼可-「向左或向右，无论你行往何方」",
            en: "Nicole-Vanguard's Blessing",
        ),
        image: BuffImage::Avatar(CharacterName::Nicole),
        genre: BuffGenre::Character,
        description: Some(locale!(
            zh_cn: "尼可四命：队伍中附近的角色拥有的「虚己之赐」升变为「圣祝之引」时，尼可还会为其赋予「先导之佑」效果，持续20秒，每名角色每16秒至多获得一次该效果。拥有「先导之佑」的角色的普通攻击、重击、下落攻击、元素战技与元素爆发造成的伤害提升，提升值相当于尼可攻击力的70%。该效果将在生效8次或持续时间结束时解除。",
            en: "Nicole C4: Sacred Guidance bearer gains Vanguard's Blessing — Normal/Charged/Plunging/Skill/Burst DMG +70% of Nicole's ATK as flat extra DMG (8 hits or 20s)."
        )),
        from: BuffFrom::Character(CharacterName::Nicole),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "nicole_atk",
            title: locale!(
                zh_cn: "尼可的攻击力",
                en: "Nicole's ATK"
            ),
            config: ItemConfigType::Float { min: 0.0, max: 15000.0, default: 4000.0 }
        },
        ItemConfig {
            name: "rate",
            title: locale!(
                zh_cn: "效果应用比例",
                en: "Effect Apply Ratio"
            ),
            config: ItemConfigType::Float { min: 0.0, max: 1.0, default: 1.0 }
        },
    ]);

    fn create<A: Attribute>(b: &BuffConfig) -> Box<dyn Buff<A>> {
        let (nicole_atk, rate) = match *b {
            BuffConfig::NicoleC4 { nicole_atk, rate } => (nicole_atk, rate),
            _ => (4000.0, 1.0)
        };
        Box::new(BuffNicoleC4 { nicole_atk, rate })
    }
}

pub struct BuffNicoleC6 {
    pub rate: f64,
}

impl<A: Attribute> Buff<A> for BuffNicoleC6 {
    fn change_attribute(&self, attribute: &mut A) {
        attribute.set_value_by(AttributeName::DefPenetration, "BUFF：尼可C6", 0.40 * self.rate);
    }
}

impl BuffMeta for BuffNicoleC6 {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::NicoleC6,
        name_locale: locale!(
            zh_cn: "尼可-「这便是正确的道路，莫要彷徨」",
            en: "Nicole-C6",
        ),
        image: BuffImage::Avatar(CharacterName::Nicole),
        genre: BuffGenre::Character,
        description: Some(locale!(
            zh_cn: "尼可六命：受到「圣祝之引」效果的角色对敌人造成伤害时，无视敌人40%的防御力。",
            en: "Nicole C6: Sacred Guidance bearer ignores 40% of enemy DEF."
        )),
        from: BuffFrom::Character(CharacterName::Nicole),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "rate",
            title: locale!(
                zh_cn: "效果应用比例",
                en: "Effect Apply Ratio"
            ),
            config: ItemConfigType::Float { min: 0.0, max: 1.0, default: 1.0 }
        },
    ]);

    fn create<A: Attribute>(b: &BuffConfig) -> Box<dyn Buff<A>> {
        let rate = match *b {
            BuffConfig::NicoleC6 { rate } => rate,
            _ => 1.0
        };
        Box::new(BuffNicoleC6 { rate })
    }
}
