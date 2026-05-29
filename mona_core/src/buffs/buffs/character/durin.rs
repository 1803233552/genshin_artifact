use crate::attribute::{Attribute, AttributeName};
use crate::buffs::{Buff, BuffConfig};
use crate::buffs::buff::BuffMeta;
use crate::buffs::buff_meta::{BuffFrom, BuffGenre, BuffImage, BuffMetaData};
use crate::buffs::buff_name::BuffName;
use crate::character::CharacterName;
use crate::common::i18n::locale;
use crate::common::item_config_type::{ItemConfig, ItemConfigType};

pub struct BuffDurinTalent2 {
    pub hexerei_secret_rite: bool,
}

impl<A: Attribute> Buff<A> for BuffDurinTalent2 {
    fn change_attribute(&self, attribute: &mut A) {
        let mut res_minus = 0.2;
        if self.hexerei_secret_rite {
            res_minus *= 1.75;
        }
        attribute.set_value_by(AttributeName::ResMinusPyro, "杜林-「光灵遵神数显现」", res_minus);
        attribute.set_value_by(AttributeName::ResMinusHydro, "杜林-「光灵遵神数显现」", res_minus);
        attribute.set_value_by(AttributeName::ResMinusCryo, "杜林-「光灵遵神数显现」", res_minus);
        attribute.set_value_by(AttributeName::ResMinusElectro, "杜林-「光灵遵神数显现」", res_minus);
        attribute.set_value_by(AttributeName::ResMinusGeo, "杜林-「光灵遵神数显现」", res_minus);
        attribute.set_value_by(AttributeName::ResMinusAnemo, "杜林-「光灵遵神数显现」", res_minus);
        attribute.set_value_by(AttributeName::ResMinusDendro, "杜林-「光灵遵神数显现」", res_minus);
    }
}

impl BuffMeta for BuffDurinTalent2 {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::DurinTalent2,
        name_locale: locale!(
            zh_cn: "杜林-「光灵遵神数显现」",
            en: "Durin-「Light Manifest of the Divine Calculus」"
        ),
        image: BuffImage::Avatar(CharacterName::Durin),
        genre: BuffGenre::Character,
        description: Some(locale!(
            zh_cn: "白焰之龙：触发火元素相关反应后，敌人的火元素抗性与参与反应的对应元素抗性降低20%，持续6秒。",
            en: "Dragon of White Flame: After triggering Pyro-related reactions, the opponent's Pyro RES and the corresponding Element RES are decreased by 20% for 6s."
        )),
        from: BuffFrom::Character(CharacterName::Durin),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "hexerei_secret_rite",
            title: locale!(zh_cn: "魔导·秘仪", en: "Hexerei: Secret Rite"),
            config: ItemConfigType::Bool { default: false }
        }
    ]);

    fn create<A: Attribute>(b: &BuffConfig) -> Box<dyn Buff<A>> {
        let hexerei_secret_rite = match *b {
            BuffConfig::DurinTalent2 { hexerei_secret_rite } => hexerei_secret_rite,
            _ => false
        };
        Box::new(BuffDurinTalent2 { hexerei_secret_rite })
    }
}

pub struct BuffDurinC1 {
    pub atk: f64,
    pub ratio: f64,
}

impl<A: Attribute> Buff<A> for BuffDurinC1 {
    fn change_attribute(&self, attribute: &mut A) {
        let bonus = self.atk * 0.6 * self.ratio;
        attribute.set_value_by(AttributeName::ExtraDmgNormalAttack, "杜林-红土之逆", bonus);
        attribute.set_value_by(AttributeName::ExtraDmgChargedAttack, "杜林-红土之逆", bonus);
        attribute.set_value_by(AttributeName::ExtraDmgPlungingAttack, "杜林-红土之逆", bonus);
        attribute.set_value_by(AttributeName::ExtraDmgElementalSkill, "杜林-红土之逆", bonus);
        attribute.set_value_by(AttributeName::ExtraDmgElementalBurst, "杜林-红土之逆", bonus);
    }
}

impl BuffMeta for BuffDurinC1 {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::DurinC1,
        name_locale: locale!(
            zh_cn: "杜林-「红土之逆」",
            en: "Durin-「Adamah's Redemption」"
        ),
        image: BuffImage::Avatar(CharacterName::Durin),
        genre: BuffGenre::Character,
        description: Some(locale!(
            zh_cn: "白化法·如光流变：队伍中附近的所有其他角色获得20层「轮变启迪」，提升造成的伤害，提升值相当于杜林攻击力的60%。",
            en: "Principle of Purity: As the Light Shifts: All other nearby party members gain 20 stacks of Cycle of Enlightenment. DMG dealt is increased by 60% of Durin's ATK."
        )),
        from: BuffFrom::Character(CharacterName::Durin),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "atk",
            title: locale!(zh_cn: "杜林攻击力", en: "Durin ATK"),
            config: ItemConfigType::Float { min: 0.0, max: 20000.0, default: 3000.0 }
        },
        ItemConfig {
            name: "ratio",
            title: locale!(zh_cn: "轮变启迪覆盖率", en: "Cycle of Enlightenment Ratio"),
            config: ItemConfigType::Float { min: 0.0, max: 1.0, default: 1.0 }
        }
    ]);

    fn create<A: Attribute>(b: &BuffConfig) -> Box<dyn Buff<A>> {
        let (atk, ratio) = match *b {
            BuffConfig::DurinC1 { atk, ratio } => (atk, ratio),
            _ => (0.0, 0.0)
        };
        Box::new(BuffDurinC1 { atk, ratio })
    }
}

pub struct BuffDurinC2;

impl<A: Attribute> Buff<A> for BuffDurinC2 {
    fn change_attribute(&self, attribute: &mut A) {
        attribute.set_value_by(AttributeName::BonusPyro, "杜林-「无底之想」", 0.5);
        attribute.set_value_by(AttributeName::BonusHydro, "杜林-「无底之想」", 0.5);
        attribute.set_value_by(AttributeName::BonusCryo, "杜林-「无底之想」", 0.5);
        attribute.set_value_by(AttributeName::BonusElectro, "杜林-「无底之想」", 0.5);
        attribute.set_value_by(AttributeName::BonusGeo, "杜林-「无底之想」", 0.5);
        attribute.set_value_by(AttributeName::BonusAnemo, "杜林-「无底之想」", 0.5);
        attribute.set_value_by(AttributeName::BonusDendro, "杜林-「无底之想」", 0.5);
    }
}

impl BuffMeta for BuffDurinC2 {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::DurinC2,
        name_locale: locale!(
            zh_cn: "杜林-「无底之想」",
            en: "Durin-「Unground Visions」"
        ),
        image: BuffImage::Avatar(CharacterName::Durin),
        genre: BuffGenre::Character,
        description: Some(locale!(
            zh_cn: "触发火元素相关反应后，队伍中附近的角色造成的火元素伤害与参与反应的对应元素伤害提升50%，持续6秒。",
            en: "After triggering Pyro-related reactions, all nearby party members gain a 50% increase to their Pyro DMG and to the corresponding elemental DMG for 6s."
        )),
        from: BuffFrom::Character(CharacterName::Durin),
    };

    fn create<A: Attribute>(_: &BuffConfig) -> Box<dyn Buff<A>> {
        Box::new(BuffDurinC2)
    }
}

pub struct BuffDurinC6;

impl<A: Attribute> Buff<A> for BuffDurinC6 {
    fn change_attribute(&self, attribute: &mut A) {
        attribute.set_value_by(AttributeName::DefMinus, "杜林-「双重诞生」", 0.3);
    }
}

impl BuffMeta for BuffDurinC6 {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::DurinC6,
        name_locale: locale!(
            zh_cn: "杜林-「双重诞生」",
            en: "Durin-「Dual Birth」"
        ),
        image: BuffImage::Avatar(CharacterName::Durin),
        genre: BuffGenre::Character,
        description: Some(locale!(
            zh_cn: "白化法·如光流变与「白焰之龙」命中敌人时，该敌人的防御力降低30%，持续6秒。",
            en: "After Principle of Purity: As the Light Shifts and Dragon of White Flame hit an opponent, that opponent's DEF is decreased by 30% for 6s."
        )),
        from: BuffFrom::Character(CharacterName::Durin),
    };

    fn create<A: Attribute>(_: &BuffConfig) -> Box<dyn Buff<A>> {
        Box::new(BuffDurinC6)
    }
}
