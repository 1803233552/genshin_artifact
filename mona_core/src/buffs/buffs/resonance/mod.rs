use crate::attribute::{Attribute, AttributeCommon, AttributeName};
use crate::buffs::{Buff, BuffConfig};
use crate::buffs::buff::BuffMeta;
use crate::buffs::buff_meta::{BuffFrom, BuffGenre, BuffImage, BuffMetaData};
use crate::buffs::buff_name::BuffName;
use crate::common::Element;
use crate::common::item_config_type::{ItemConfig, ItemConfigType};
use crate::enemies::Enemy;

struct PolestarFieldEffect {
    stellarconduct_base: f64,
    elemental_bonus: f64,
}

fn get_polestar_field_effect(stacks: f64) -> PolestarFieldEffect {
    match stacks.round().clamp(0.0, 12.0) as usize {
        0 => PolestarFieldEffect { stellarconduct_base: 1.00, elemental_bonus: 0.20 },
        1 => PolestarFieldEffect { stellarconduct_base: 1.45, elemental_bonus: 0.29 },
        2 => PolestarFieldEffect { stellarconduct_base: 1.50, elemental_bonus: 0.30 },
        3 => PolestarFieldEffect { stellarconduct_base: 1.54, elemental_bonus: 0.31 },
        4 => PolestarFieldEffect { stellarconduct_base: 1.60, elemental_bonus: 0.32 },
        5 => PolestarFieldEffect { stellarconduct_base: 1.64, elemental_bonus: 0.33 },
        6 => PolestarFieldEffect { stellarconduct_base: 1.70, elemental_bonus: 0.34 },
        7 => PolestarFieldEffect { stellarconduct_base: 1.75, elemental_bonus: 0.35 },
        8 => PolestarFieldEffect { stellarconduct_base: 1.79, elemental_bonus: 0.36 },
        9 => PolestarFieldEffect { stellarconduct_base: 1.85, elemental_bonus: 0.37 },
        10 => PolestarFieldEffect { stellarconduct_base: 1.89, elemental_bonus: 0.38 },
        11 => PolestarFieldEffect { stellarconduct_base: 1.95, elemental_bonus: 0.39 },
        _ => PolestarFieldEffect { stellarconduct_base: 2.00, elemental_bonus: 0.40 },
    }
}

pub struct BuffResonancePyro2;

impl<A: Attribute> Buff<A> for BuffResonancePyro2 {
    fn change_attribute(&self, attribute: &mut A) {
        attribute.add_atk_percentage("BUFF: 元素共鸣-热诚之火", 0.25);
    }
}

impl BuffMeta for BuffResonancePyro2 {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::ResonancePyro2,
        name_locale: crate::common::i18n::locale!(
            zh_cn: "元素共鸣-热诚之火",
            en: "Resonance-Fervent Flames",
        ),
        image: BuffImage::Misc("pyro"),
        genre: BuffGenre::Resonance,
        description: Some(crate::common::i18n::locale!(
            zh_cn: "攻击力提升25%。",
            en: "攻击力提升25%。",
        )),
        from: BuffFrom::Resonance,
    };

    fn create<A: Attribute>(_b: &BuffConfig) -> Box<dyn Buff<A>> {
        Box::new(BuffResonancePyro2)
    }
}


pub struct BuffResonanceCryo2 {
    pub rate: f64
}

impl<A: Attribute> Buff<A> for BuffResonanceCryo2 {
    fn change_attribute(&self, attribute: &mut A) {
        attribute.set_value_by(AttributeName::CriticalAttacking, "元素共鸣-粉碎之冰", self.rate * 0.15);
    }
}

impl BuffMeta for BuffResonanceCryo2 {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::ResonanceCryo2,
        name_locale: crate::common::i18n::locale!(
            zh_cn: "元素共鸣-粉碎之冰",
            en: "Resonance-Shattering Ice",
        ),
        image: BuffImage::Misc("cryo"),
        genre: BuffGenre::Resonance,
        description: Some(crate::common::i18n::locale!(
            zh_cn: "攻击冰元素附着或冻结状态下的敌人时，暴击率提高15%。",
            en: "攻击冰元素附着或冻结状态下的敌人时，暴击率提高15%。",
        )),
        from: BuffFrom::Resonance,
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "rate",
            title: crate::common::i18n::locale!(
                zh_cn: "应用比例",
                en: "Apply Ratio",
            ),
            config: ItemConfigType::Float { min: 0.0, max: 1.0, default: 1.0 }
        }
    ]);

    fn create<A: Attribute>(b: &BuffConfig) -> Box<dyn Buff<A>> {
        let rate = match *b {
            BuffConfig::ResonanceCryo2 { rate } => rate,
            _ => 0.0
        };

        Box::new(BuffResonanceCryo2 {
            rate
        })
    }
}


pub struct BuffResonanceGeo2 {
    pub rate1: f64,
    pub rate2: f64
}

impl<A: Attribute> Buff<A> for BuffResonanceGeo2 {
    fn change_attribute(&self, attribute: &mut A) {
        attribute.set_value_by(AttributeName::ShieldStrength, "元素共鸣-坚定之岩", 0.15);
        attribute.set_value_by(AttributeName::BonusBase, "元素共鸣-坚定之岩", self.rate1 * 0.15);
        attribute.set_value_by(AttributeName::ResMinusGeo, "元素共鸣-坚定之岩", self.rate2 * 0.2);
    }
}

impl BuffMeta for BuffResonanceGeo2 {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::ResonanceGeo2,
        name_locale: crate::common::i18n::locale!(
            zh_cn: "元素共鸣-坚定之岩",
            en: "Resonance-Enduring Rock",
        ),
        image: BuffImage::Misc("geo"),
        genre: BuffGenre::Resonance,
        description: Some(crate::common::i18n::locale!(
            zh_cn: "护盾强效提升15%。角色处于护盾保护状态时，①造成的伤害提升15%，对敌人造成伤害时会使敌人的的②岩元素抗性降低20%，持续15秒。",
            en: "护盾强效提升15%。角色处于护盾保护状态时，①造成的伤害提升15%，对敌人造成伤害时会使敌人的的②岩元素抗性降低20%，持续15秒。",
        )),
        from: BuffFrom::Common,
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "rate1",
            title: crate::common::i18n::locale!(
                zh_cn: "效果①比例",
                en: "Effect① Ratio",
            ),
            config: ItemConfigType::Float { min: 0.0, max: 1.0, default: 1.0 }
        },
        ItemConfig {
            name: "rate2",
            title: crate::common::i18n::locale!(
                zh_cn: "效果②比例",
                en: "Effect② Ratio",
            ),
            config: ItemConfigType::Float { min: 0.0, max: 1.0, default: 1.0 }
        }
    ]);

    fn create<A: Attribute>(b: &BuffConfig) -> Box<dyn Buff<A>> {
        let (rate1, rate2) = match *b {
            BuffConfig::ResonanceGeo2 { rate1, rate2 } => (rate1, rate2),
            _ => (0.0, 0.0)
        };

        Box::new(BuffResonanceGeo2 {
            rate1, rate2
        })
    }
}


pub struct BuffResonanceHydro2;

impl<A: Attribute> Buff<A> for BuffResonanceHydro2 {
    fn change_attribute(&self, attribute: &mut A) {
        attribute.add_hp_percentage("元素共鸣-愈疗之水", 0.25);
    }
}

impl BuffMeta for BuffResonanceHydro2 {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::ResonanceHydro2,
        name_locale: crate::common::i18n::locale!(
            zh_cn: "元素共鸣-愈疗之水",
            en: "Resonance-Soothing Water",
        ),
        image: BuffImage::Misc("hydro"),
        genre: BuffGenre::Resonance,
        description: Some(crate::common::i18n::locale!(
            zh_cn: "火元素附着的持续时间下降40%。生命值上限提升25%",
            en: "火元素附着的持续时间下降40%。生命值上限提升25%",
        )),
        from: BuffFrom::Resonance
    };

    fn create<A: Attribute>(b: &BuffConfig) -> Box<dyn Buff<A>> {
        Box::new(BuffResonanceHydro2)
    }
}

pub struct BuffResonanceDendro2 {
    pub rate1: f64,
    pub rate2: f64,
}

impl<A: Attribute> Buff<A> for BuffResonanceDendro2 {
    fn change_attribute(&self, attribute: &mut A) {
        let value = 50.0 + self.rate1 * 30.0 + self.rate2 * 20.0;
        attribute.set_value_by(AttributeName::ElementalMastery, "元素共鸣-蔓生之草", value);
    }
}

impl BuffMeta for BuffResonanceDendro2 {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::ResonanceDendro2,
        name_locale: crate::common::i18n::locale!(
            zh_cn: "元素共鸣-蔓生之草",
            en: "Resonance-Sprawling Greenery",
        ),
        image: BuffImage::Misc("dendro"),
        genre: BuffGenre::Resonance,
        description: Some(crate::common::i18n::locale!(
            zh_cn: "元素精通提升50点。触发燃烧、原激化、绽放反应后，队伍中附近的所有角色元素精通提升30点，持续6秒。触发超激化、蔓激化、超绽放、烈绽放反应后，队伍中附近的所有角色元素精通提升20点,持续6秒。以上效果的持续时间独立计算。",
            en: "元素精通提升50点。触发燃烧、原激化、绽放反应后，队伍中附近的所有角色元素精通提升30点，持续6秒。触发超激化、蔓激化、超绽放、烈绽放反应后，队伍中附近的所有角色元素精通提升20点,持续6秒。以上效果的持续时间独立计算。",
        )),
        from: BuffFrom::Resonance
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "rate1",
            title: crate::common::i18n::locale!(
                zh_cn: "效果①比例",
                en: "Effect① Ratio",
            ),
            config: ItemConfigType::Float { min: 0.0, max: 1.0, default: 1.0 }
        },
        ItemConfig {
            name: "rate2",
            title: crate::common::i18n::locale!(
                zh_cn: "效果②比例",
                en: "Effect② Ratio",
            ),
            config: ItemConfigType::Float { min: 0.0, max: 1.0, default: 1.0 }
        }
    ]);

    fn create<A: Attribute>(b: &BuffConfig) -> Box<dyn Buff<A>> {
        let (rate1, rate2) = match *b {
            BuffConfig::ResonanceDendro2 { rate1, rate2 } => (rate1, rate2),
            _ => (0.0, 0.0)
        };

        Box::new(BuffResonanceDendro2 {
            rate1, rate2
        })
    }
}


pub struct BuffResonanceMoonOmen {
    pub element: crate::common::Element,
    pub value: f64,
}

pub struct BuffResonancePolestarField {
    pub stacks: f64,
}

impl<A: Attribute> Buff<A> for BuffResonancePolestarField {
    fn change_attribute(&self, attribute: &mut A) {
        let effect = get_polestar_field_effect(self.stacks);

        attribute.set_value_by(
            AttributeName::StellarConductBaseMultiplier,
            "元素共鸣-极星辉域",
            effect.stellarconduct_base - 1.0,
        );
        attribute.set_value_by(AttributeName::BonusCryo, "元素共鸣-极星辉域", effect.elemental_bonus);
        attribute.set_value_by(AttributeName::BonusElectro, "元素共鸣-极星辉域", effect.elemental_bonus);
        attribute.set_value_by(AttributeName::ResMinusPhysical, "元素共鸣-极星辉域", 0.40);
    }
}

impl BuffMeta for BuffResonancePolestarField {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::ResonancePolestarField,
        name_locale: crate::common::i18n::locale!(
            zh_cn: "元素共鸣-极星辉域",
            en: "Resonance-Polestar Field",
        ),
        image: BuffImage::Misc("cryo"),
        genre: BuffGenre::Resonance,
        description: Some(crate::common::i18n::locale!(
            zh_cn: "根据极星辉域层数，提高冰、雷元素伤害与星超导基础倍率，并使敌人的物理抗性降低40%。",
            en: "Increases Cryo and Electro DMG and Stellar Conduct base multiplier based on Polestar Field stacks, and decreases enemy Physical RES by 40%.",
        )),
        from: BuffFrom::Resonance,
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "stacks",
            title: crate::common::i18n::locale!(
                zh_cn: "极星辉域层数",
                en: "Polestar Field Stacks",
            ),
            config: ItemConfigType::Float { min: 0.0, max: 12.0, default: 0.0 },
        },
    ]);

    fn create<A: Attribute>(b: &BuffConfig) -> Box<dyn Buff<A>> {
        let stacks = match *b {
            BuffConfig::ResonancePolestarField { stacks } => stacks,
            _ => 0.0,
        };
        Box::new(Self { stacks })
    }
}

impl<A: Attribute> Buff<A> for BuffResonanceMoonOmen {
    fn change_attribute(&self, attribute: &mut A) {
        let bonus = match self.element {
            crate::common::Element::Pyro | crate::common::Element::Electro | crate::common::Element::Cryo => self.value / 100.0 * 0.009,
            crate::common::Element::Hydro => self.value / 1000.0 * 0.006,
            crate::common::Element::Geo => self.value / 100.0 * 0.01,
            crate::common::Element::Anemo | crate::common::Element::Dendro => self.value / 100.0 * 0.0225,
            _ => 0.0,
        };
        let final_bonus = bonus.min(0.36);
        attribute.set_value_by(AttributeName::EnhanceMoonReaction, "元素共鸣-月兆", final_bonus);
    }
}

impl BuffMeta for BuffResonanceMoonOmen {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::ResonanceMoonOmen,
        name_locale: crate::common::i18n::locale!(
            zh_cn: "元素共鸣-月兆",
            en: "Resonance-Moon Omen",
        ),
        image: BuffImage::Misc("sword"),
        genre: BuffGenre::Resonance,
        description: Some(crate::common::i18n::locale!(
            zh_cn: "基于角色自己的元素类型，使附近所有角色造成的月曜反应伤害提升至多36%，该效果无法叠加。若角色的元素类型为：·火元素、雷元素、冰元素：每100点攻击力使上述伤害提升0.9%；·水元素：每1000点生命值上限使上述伤害提升0.6%；·岩元素：每100点防御力使上述伤害提升1%；·风元素、草元素：每100点元素精通使上述伤害提升2.25%。",
            en: "Based on the character's own element type, increases the Moon Reaction DMG of all nearby characters by up to 36%. This effect cannot stack. If the character's element type is: ·Pyro, Electro, Cryo: Every 100 ATK increases the above DMG by 0.9%; ·Hydro: Every 1,000 Max HP increases the above DMG by 0.6%; ·Geo: Every 100 DEF increases the above DMG by 1%; ·Anemo, Dendro: Every 100 Elemental Mastery increases the above DMG by 2.25%.",
        )),
        from: BuffFrom::Resonance
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "element",
            title: crate::common::i18n::locale!(
                zh_cn: "角色元素类型",
                en: "Character Element",
            ),
            config: ItemConfigType::Element8 { default: crate::common::Element::Pyro },
        },
        ItemConfig {
            name: "value",
            title: crate::common::i18n::locale!(
                zh_cn: "对应属性值",
                en: "Stat Value",
            ),
            config: ItemConfigType::Float { min: 0.0, max: 60000.0, default: 0.0 }
        }
    ]);

    fn create<A: Attribute>(b: &BuffConfig) -> Box<dyn Buff<A>> {
        let (element, value) = match *b {
            BuffConfig::ResonanceMoonOmen { element, value } => (element, value),
            _ => (crate::common::Element::Pyro, 0.0)
        };

        Box::new(BuffResonanceMoonOmen {
            element, value
        })
    }
}
