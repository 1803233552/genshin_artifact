use crate::attribute::{Attribute, AttributeName, AttributeCommon};
use crate::buffs::{Buff, BuffConfig};
use crate::buffs::buff::BuffMeta;
use crate::buffs::buff_meta::{BuffFrom, BuffGenre, BuffImage, BuffMetaData};
use crate::buffs::buff_name::BuffName;
use crate::common::i18n::locale;
use crate::common::item_config_type::{ItemConfig, ItemConfigType};

pub struct BuffAinoC1;

impl<A: Attribute> Buff<A> for BuffAinoC1 {
    fn change_attribute(&self, attribute: &mut A) {
        attribute.set_value_by(AttributeName::ElementalMastery, "C1「灰与力场的平衡理论」", 80.0);
    }
}

impl BuffMeta for BuffAinoC1 {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::AinoC1,
        name_locale: locale!(
            zh_cn: "爱诺-C1「灰与力场的平衡理论」",
            en: "Aino-C1: Theory of Ash and Force Fields"
        ),
        image: BuffImage::Avatar(crate::character::CharacterName::Aino),
        genre: BuffGenre::Character,
        description: Some(locale!(
            zh_cn: "爱诺施放元素战技或元素爆发后，爱诺自身的元素精通提升80点，附近的当前场上其他角色的元素精通提升80点，持续15秒。",
            en: "After Aino uses her Elemental Skill or Elemental Burst, Aino gains 80 Elemental Mastery, and nearby active party members gain 80 Elemental Mastery for 15s."
        )),
        from: BuffFrom::Character(crate::character::CharacterName::Aino),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = None;

    fn create<A: Attribute>(_config: &BuffConfig) -> Box<dyn Buff<A>> {
        Box::new(BuffAinoC1)
    }
}

pub struct BuffAinoC6 {
    pub full_moon: bool,
}

impl<A: Attribute> Buff<A> for BuffAinoC6 {
    fn change_attribute(&self, attribute: &mut A) {
        let bonus = if self.full_moon { 0.35 } else { 0.15 };
        attribute.set_value_by(AttributeName::EnhanceElectroCharged, "C6「天才之为构造之责任」", bonus);
        attribute.set_value_by(AttributeName::EnhanceBloom, "C6「天才之为构造之责任」", bonus);
        attribute.set_value_by(AttributeName::EnhanceMoonelectro, "C6「天才之为构造之责任」", bonus);
        attribute.set_value_by(AttributeName::EnhanceMoonbloom, "C6「天才之为构造之责任」", bonus);
        attribute.set_value_by(AttributeName::EnhanceMoonCrystallize, "C6「天才之为构造之责任」", bonus);
    }
}

impl BuffMeta for BuffAinoC6 {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::AinoC6,
        name_locale: locale!(
            zh_cn: "爱诺-C6「天才之为构造之责任」",
            en: "Aino-C6: The Genius's Constructive Duty"
        ),
        image: BuffImage::Avatar(crate::character::CharacterName::Aino),
        genre: BuffGenre::Character,
        description: Some(locale!(
            zh_cn: "施放元素爆发精密水冷仪后的15秒内，附近的当前场上角色触发的感电、绽放、月感电、月绽放、月结晶造成的伤害提升15%。\n月兆·满辉：上述反应造成的伤害额外提升20%。",
            en: "For 15s after using Elemental Burst Precision Hydronic Cooler, Electro-Charged, Bloom, Moonelectro, Moonbloom, and Moon Crystallize reactions triggered by nearby active party members deal 15% more DMG.\nMoonsign: Full Radiance: The aforementioned reactions deal 20% more DMG."
        )),
        from: BuffFrom::Character(crate::character::CharacterName::Aino),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "full_moon",
            title: locale!(
                zh_cn: "月兆·满辉",
                en: "Moonsign: Full Radiance"
            ),
            config: ItemConfigType::Bool { default: false }
        }
    ]);

    fn create<A: Attribute>(config: &BuffConfig) -> Box<dyn Buff<A>> {
        match *config {
            BuffConfig::AinoC6 { full_moon } => Box::new(BuffAinoC6 { full_moon }),
            _ => Box::new(BuffAinoC6 { full_moon: false })
        }
    }
}
