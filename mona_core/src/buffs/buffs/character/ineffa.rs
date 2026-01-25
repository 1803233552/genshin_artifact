use crate::attribute::{Attribute, AttributeCommon, AttributeName};
use crate::buffs::{Buff, BuffConfig};
use crate::buffs::buff::BuffMeta;
use crate::buffs::buff_meta::{BuffFrom, BuffGenre, BuffImage, BuffMetaData};
use crate::buffs::buff_name::BuffName;
use crate::character::CharacterName;
use crate::common::item_config_type::{ItemConfig, ItemConfigType};
use crate::enemies::Enemy;

pub struct BuffIneffaMoonelectroRelay {
    pub atk: f64,
}

impl<A: Attribute> Buff<A> for BuffIneffaMoonelectroRelay {
    fn change_attribute(&self, attribute: &mut A) {
        // 月兆祝赐·象拟中继 - 基于攻击力提升月感电反应基础伤害
        // 每100点攻击力提升0.7%基础伤害，至多14%
        let atk_bonus = (self.atk / 100.0 * 0.007).min(0.14);
        attribute.set_value_by(AttributeName::EnhanceMoonelectroBase, "月兆祝赐·象拟中继", atk_bonus);
    }
}

impl BuffMeta for BuffIneffaMoonelectroRelay {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::IneffaMoonelectroRelay,
        name_locale: crate::common::i18n::locale!(
            zh_cn: "伊涅芙-「月兆祝赐·象拟中继」",
            en: "Ineffa-\"Moonelectro Simulation Relay\"",
        ),
        image: BuffImage::Avatar(CharacterName::Ineffa),
        genre: BuffGenre::Character,
        description: Some(crate::common::i18n::locale!(
            zh_cn: "伊涅芙被动天赋：触发月感电反应时，基于伊涅芙自身攻击力，提升该次月感电反应的基础伤害，每100点攻击力提升0.7%，至多提升14%。",
            en: "Ineffa Passive Talent: When triggering Moonelectro reaction, increases the base damage of that Moonelectro reaction based on Ineffa's ATK. Every 100 ATK increases base DMG by 0.7%, up to a maximum of 14%.",
        )),
        from: BuffFrom::Character(CharacterName::Ineffa),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "atk",
            title: crate::common::i18n::locale!(
                zh_cn: "伊涅芙攻击力",
                en: "Ineffa's ATK",
            ),
            config: ItemConfigType::Float { min: 0.0, max: 5000.0, default: 2000.0 },
        }
    ]);

    fn create<A: Attribute>(b: &BuffConfig) -> Box<dyn Buff<A>> {
        let atk = match *b {
            BuffConfig::IneffaMoonelectroRelay { atk } => atk,
            _ => 2000.0
        };

        Box::new(BuffIneffaMoonelectroRelay {
            atk
        })
    }
}

pub struct BuffIneffaTalent3 {
    pub atk: f64,
}

impl<A: Attribute> Buff<A> for BuffIneffaTalent3 {
    fn change_attribute(&self, attribute: &mut A) {
        let em_bonus = self.atk * 0.06;
        attribute.set_value_by(AttributeName::ElementalMasteryExtra, "全相重构协议", em_bonus);
    }
}

impl BuffMeta for BuffIneffaTalent3 {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::IneffaTalent3,
        name_locale: crate::common::i18n::locale!(
            zh_cn: "伊涅芙-「全相重构协议」",
            en: "Ineffa-\"Omni-Reconstruction Protocol\"",
        ),
        image: BuffImage::Avatar(CharacterName::Ineffa),
        genre: BuffGenre::Character,
        description: Some(crate::common::i18n::locale!(
            zh_cn: "伊涅芙天赋：基于伊涅芙自身攻击力的6%，提升队伍中角色的元素精通。",
            en: "Ineffa Talent: Increases the Elemental Mastery of party members based on 6% of Ineffa's ATK.",
        )),
        from: BuffFrom::Character(CharacterName::Ineffa),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "atk",
            title: crate::common::i18n::locale!(
                zh_cn: "伊涅芙攻击力",
                en: "Ineffa's ATK",
            ),
            config: ItemConfigType::Float { min: 0.0, max: 10000.0, default: 2000.0 },
        }
    ]);

    fn create<A: Attribute>(b: &BuffConfig) -> Box<dyn Buff<A>> {
        let atk = match *b {
            BuffConfig::IneffaTalent3 { atk } => atk,
            _ => 2000.0
        };

        Box::new(BuffIneffaTalent3 {
            atk
        })
    }
}
