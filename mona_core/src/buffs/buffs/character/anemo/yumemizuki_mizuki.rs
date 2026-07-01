use crate::attribute::{Attribute, AttributeName};
use crate::buffs::{Buff, BuffConfig};
use crate::buffs::buff::BuffMeta;
use crate::buffs::buff_meta::{BuffFrom, BuffGenre, BuffImage, BuffMetaData};
use crate::buffs::buff_name::BuffName;
use crate::character::CharacterName;
use crate::common::i18n::locale;
use crate::common::item_config_type::{ItemConfig, ItemConfigType};

pub struct BuffYumemizukiMizukiC1 {
    pub em: f64,
}

impl<A: Attribute> Buff<A> for BuffYumemizukiMizukiC1 {
    fn change_attribute(&self, attribute: &mut A) {
        attribute.set_value_by(AttributeName::SwirlExtraDmg, "梦见月瑞希C1", 11.0 * self.em);
    }
}

impl BuffMeta for BuffYumemizukiMizukiC1 {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::YumemizukiMizukiC1,
        name_locale: locale!(
            zh_cn: "梦见月瑞希-「宿雾若水遥」",
            en: "Yumemizuki Mizuki-'In Mist-Like Waters'"
        ),
        image: BuffImage::Avatar(CharacterName::YumemizukiMizuki),
        genre: BuffGenre::Character,
        description: Some(locale!(
            zh_cn: "梦见月瑞希处于梦浮状态下时，每3.5秒将对附近的敌人施加持续3秒的「二十三夜待」效果。处于二十三夜待状态下的敌人受到风元素伤害而触发扩散反应时，将移除该效果，使此次扩散反应对该敌人造成的伤害提升，提升值相当于梦见月瑞希元素精通的1100%。",
            en: "When Yumemizuki Mizuki is in the Dreamdrifter state, she will continuously apply the \"Twenty-Three Nights' Awaiting\" effect to nearby opponents for 3s every 3.5s. When an opponent is affected by Anemo DMG-triggered Swirl reactions while the aforementioned effect is active, the effect will be canceled and this Swirl instance has its DMG against this opponent increased by 900% of Mizuki's Elemental Mastery."
        )),
        from: BuffFrom::Character(CharacterName::YumemizukiMizuki),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "em",
            title: locale!(
                zh_cn: "梦见月瑞希的元素精通",
                en: "EM of Mizuki"
            ),
            config: ItemConfigType::Float { min: 0.0, max: 5000.0, default: 1000.0 }
        }
    ]);

    fn create<A: Attribute>(b: &BuffConfig) -> Box<dyn Buff<A>> {
        let em = match *b {
            BuffConfig::YumemizukiMizukiC1 { em } => em,
            _ => 0.0
        };
        Box::new(BuffYumemizukiMizukiC1 {
            em
        })
    }
}

pub struct BuffYumemizukiMizukiC2 {
    pub em: f64,
}

impl<A: Attribute> Buff<A> for BuffYumemizukiMizukiC2 {
    fn change_attribute(&self, attribute: &mut A) {
        let bonus = self.em * 0.0004;

        attribute.set_value_by(AttributeName::BonusPyro, "梦见月瑞希C2", bonus);
        attribute.set_value_by(AttributeName::BonusHydro, "梦见月瑞希C2", bonus);
        attribute.set_value_by(AttributeName::BonusCryo, "梦见月瑞希C2", bonus);
        attribute.set_value_by(AttributeName::BonusElectro, "梦见月瑞希C2", bonus);

        // Buffed State：梦浮状态下，附近敌人火/水/冰/雷/风抗性降低20%
        attribute.set_value_by(AttributeName::ResMinusPyro, "梦见月瑞希C2（梦浮减抗）", 0.2);
        attribute.set_value_by(AttributeName::ResMinusHydro, "梦见月瑞希C2（梦浮减抗）", 0.2);
        attribute.set_value_by(AttributeName::ResMinusCryo, "梦见月瑞希C2（梦浮减抗）", 0.2);
        attribute.set_value_by(AttributeName::ResMinusElectro, "梦见月瑞希C2（梦浮减抗）", 0.2);
        attribute.set_value_by(AttributeName::ResMinusAnemo, "梦见月瑞希C2（梦浮减抗）", 0.2);
    }
}

impl BuffMeta for BuffYumemizukiMizukiC2 {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::YumemizukiMizukiC2,
        name_locale: locale!(
            zh_cn: "梦见月瑞希-「缠忆君影梦相见」",
            en: "Yumemizuki Mizuki-'Your Echo I Meet in Dreams'"
        ),
        image: BuffImage::Avatar(CharacterName::YumemizukiMizuki),
        genre: BuffGenre::Character,
        description: Some(locale!(
            zh_cn: "进入梦浮状态时，梦见月瑞希的每点元素精通，会为附近的队伍中所有其他角色提供0.04%火元素、水元素、冰元素与雷元素伤害加成，效果持续至梦浮状态结束。\n\nBuffed State：梦浮状态下，附近敌人的火、水、冰、雷、风元素抗性降低20%。",
            en: "When entering the Dreamdrifter state, every Elemental Mastery point Yumemizuki Mizuki has will increase all nearby party members' Pyro, Hydro, Cryo, and Electro DMG Bonuses by 0.04% until the Dreamdrifter state ends. Buffed State: nearby opponents' Pyro/Hydro/Cryo/Electro/Anemo RES decreased by 20%."
        )),
        from: BuffFrom::Character(CharacterName::YumemizukiMizuki),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "em",
            title: locale!(
                zh_cn: "梦见月瑞希的元素精通",
                en: "EM of Mizuki"
            ),
            config: ItemConfigType::Float { min: 0.0, max: 5000.0, default: 1000.0 }
        }
    ]);

    fn create<A: Attribute>(b: &BuffConfig) -> Box<dyn Buff<A>> {
        let em = match *b {
            BuffConfig::YumemizukiMizukiC2 { em } => em,
            _ => 0.0
        };
        Box::new(BuffYumemizukiMizukiC2 {
            em
        })
    }
}

pub struct BuffYumemizukiMizukiC6 {
    pub em: f64,
}

impl<A: Attribute> Buff<A> for BuffYumemizukiMizukiC6 {
    fn change_attribute(&self, attribute: &mut A) {
        // Buffed State：基于元素精通超过500的部分，每100点EM使暴击率+0.04%、暴击伤害+0.16%，
        // 至多使暴击率+20%、暴击伤害+80%
        let excess = (self.em - 500.0).max(0.0);
        let crit_rate = (excess / 100.0 * 0.0004).min(0.20);
        let crit_dmg = (excess / 100.0 * 0.0016).min(0.80);
        attribute.set_value_by(AttributeName::CriticalBase, "梦见月瑞希C6（精通转暴击）", crit_rate);
        attribute.set_value_by(AttributeName::CriticalDamageBase, "梦见月瑞希C6（精通转暴伤）", crit_dmg);
    }
}

impl BuffMeta for BuffYumemizukiMizukiC6 {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::YumemizukiMizukiC6,
        name_locale: locale!(
            zh_cn: "梦见月瑞希-「慕念萦心间」",
            en: "Yumemizuki Mizuki-'Longing Lingers in the Heart'"
        ),
        image: BuffImage::Avatar(CharacterName::YumemizukiMizuki),
        genre: BuffGenre::Character,
        description: Some(locale!(
            zh_cn: "Buffed State：基于梦见月瑞希元素精通超过500的部分，每100点元素精通都会使梦见月瑞希的暴击率提升0.04%、暴击伤害提升0.16%，至多使暴击率提升20%、暴击伤害提升80%。",
            en: "Buffed State: For Mizuki's EM exceeding 500, every 100 EM increases her CRIT Rate by 0.04% and CRIT DMG by 0.16%, up to a maximum of +20% CRIT Rate and +80% CRIT DMG."
        )),
        from: BuffFrom::Character(CharacterName::YumemizukiMizuki),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "em",
            title: locale!(
                zh_cn: "梦见月瑞希的元素精通",
                en: "EM of Mizuki"
            ),
            config: ItemConfigType::Float { min: 0.0, max: 5000.0, default: 1000.0 }
        }
    ]);

    fn create<A: Attribute>(b: &BuffConfig) -> Box<dyn Buff<A>> {
        let em = match *b {
            BuffConfig::YumemizukiMizukiC6 { em } => em,
            _ => 0.0
        };
        Box::new(BuffYumemizukiMizukiC6 {
            em
        })
    }
}
