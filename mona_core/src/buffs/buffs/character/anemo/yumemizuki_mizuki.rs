use crate::attribute::{Attribute, AttributeName};
use crate::buffs::{Buff, BuffConfig};
use crate::buffs::buff::BuffMeta;
use crate::buffs::buff_meta::{BuffFrom, BuffGenre, BuffImage, BuffMetaData};
use crate::buffs::buff_name::BuffName;
use crate::character::CharacterName;
use crate::character::characters::anemo::YUMEMIZUKI_MIZUKI_SKILL;
use crate::common::i18n::locale;
use crate::common::item_config_type::{ItemConfig, ItemConfigType};

pub struct BuffYumemizukiMizukiC1 {
    pub em: f64,
}

impl<A: Attribute> Buff<A> for BuffYumemizukiMizukiC1 {
    fn change_attribute(&self, attribute: &mut A) {
        attribute.set_value_by(AttributeName::SwirlExtraDmg, "梦见月瑞希C1", 11.0 * self.em);
        attribute.set_value_by(AttributeName::StellarSwirlExtraFixedDmg, "梦见月瑞希C1·星扩散", 5.5 * self.em);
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
            zh_cn: "梦见月瑞希处于梦浮状态下时，每3.5秒对附近敌人施加「二十三夜待」。效果被扩散/星扩散触发时，此次扩散/星扩散伤害分别提升梦见月瑞希元素精通的1100%/550%；星扩散部分同时作用于直伤星扩散与反应星扩散。",
            en: "Twenty-Three Nights' Awaiting increases the triggering Swirl/Stellar Swirl DMG by 1100%/550% of Mizuki's Elemental Mastery. The Stellar Swirl bonus applies to both direct and reaction Stellar Swirl DMG."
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
            config: ItemConfigType::Float { min: 0.0, max: 10000.0, default: 1000.0 }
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
            zh_cn: "进入梦浮状态时，梦见月瑞希的每点元素精通，会为附近的队伍中所有其他角色提供0.04%火元素、水元素、冰元素与雷元素伤害加成，效果持续至梦浮状态结束。此外，梦浮状态下，附近敌人的火、水、冰、雷、风元素抗性降低20%。",
            en: "When entering the Dreamdrifter state, every Elemental Mastery point Yumemizuki Mizuki has will increase all nearby party members' Pyro, Hydro, Cryo, and Electro DMG Bonuses by 0.04% until the Dreamdrifter state ends. Additionally, while in the Dreamdrifter state, nearby opponents' Pyro/Hydro/Cryo/Electro/Anemo RES is decreased by 20%."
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
            config: ItemConfigType::Float { min: 0.0, max: 10000.0, default: 1000.0 }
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

pub struct BuffYumemizukiMizukiE {
    pub em: f64,
    pub skill_level: usize,
}

impl<A: Attribute> Buff<A> for BuffYumemizukiMizukiE {
    fn change_attribute(&self, attribute: &mut A) {
        let skill_level = self.skill_level.clamp(1, 15);
        let swirl_bonus = self.em * YUMEMIZUKI_MIZUKI_SKILL.e_bonus[skill_level - 1];

        for target in [
            AttributeName::EnhanceSwirlPyro,
            AttributeName::EnhanceSwirlHydro,
            AttributeName::EnhanceSwirlCryo,
            AttributeName::EnhanceSwirlElectro,
        ] {
            attribute.set_value_by(target, "BUFF：梦见月瑞希E技能", swirl_bonus);
        }

        attribute.set_value_by(
            AttributeName::EnhanceStellarSwirl,
            "BUFF：梦见月瑞希E技能·星扩散",
            swirl_bonus * 0.1,
        );
    }
}

impl BuffMeta for BuffYumemizukiMizukiE {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::YumemizukiMizukiE,
        name_locale: locale!(
            zh_cn: "梦见月瑞希-「秋沙歌枕巡礼」",
            en: "Yumemizuki Mizuki-「Aisa Utamakura Pilgrimage」"
        ),
        image: BuffImage::Avatar(CharacterName::YumemizukiMizuki),
        genre: BuffGenre::Character,
        description: Some(locale!(
            zh_cn: "基于梦见月瑞希的元素精通，提升附近角色触发的扩散反应与星扩散反应造成的伤害。",
            en: "Increases the Swirl and Stellar Swirl DMG dealt by nearby characters based on Yumemizuki Mizuki's Elemental Mastery."
        )),
        from: BuffFrom::Character(CharacterName::YumemizukiMizuki),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "em",
            title: locale!(zh_cn: "梦见月瑞希的元素精通", en: "EM of Mizuki"),
            config: ItemConfigType::Float { min: 0.0, max: 10000.0, default: 1000.0 }
        },
        ItemConfig {
            name: "skill_level",
            title: locale!(zh_cn: "E技能等级", en: "Elemental Skill Level"),
            config: ItemConfigType::Int { min: 1, max: 15, default: 10 }
        }
    ]);

    fn create<A: Attribute>(b: &BuffConfig) -> Box<dyn Buff<A>> {
        let (em, skill_level) = match *b {
            BuffConfig::YumemizukiMizukiE { em, skill_level } => (em, skill_level),
            _ => (0.0, 1),
        };
        Box::new(BuffYumemizukiMizukiE { em, skill_level })
    }
}

pub struct BuffYumemizukiMizukiC6;

impl<A: Attribute> Buff<A> for BuffYumemizukiMizukiC6 {
    fn change_attribute(&self, attribute: &mut A) {
        attribute.set_value_by(AttributeName::CriticalSwirl, "梦见月瑞希C6（扩散暴击率）", 0.30);
        attribute.set_value_by(AttributeName::CriticalDamageSwirl, "梦见月瑞希C6（扩散暴击伤害）", 1.00);
        attribute.set_value_by(AttributeName::CriticalStellarSwirl, "梦见月瑞希C6（星扩散暴击率）", 0.10);
        attribute.set_value_by(AttributeName::CriticalDamageStellarSwirl, "梦见月瑞希C6（星扩散暴击伤害）", 0.20);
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
            zh_cn: "梦浮状态下，队伍角色触发的扩散反应暴击率固定为30%、暴击伤害固定为100%；星扩散反应暴击率提升10%、暴击伤害提升20%。",
            en: "During Dreamdrifter, Swirl has a fixed 30% CRIT Rate and 100% CRIT DMG, while Stellar Swirl gains 10% CRIT Rate and 20% CRIT DMG."
        )),
        from: BuffFrom::Character(CharacterName::YumemizukiMizuki),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = None;

    fn create<A: Attribute>(b: &BuffConfig) -> Box<dyn Buff<A>> {
        let _ = b;
        Box::new(BuffYumemizukiMizukiC6)
    }
}

pub struct BuffYumemizukiMizukiEnhancedEM {
    pub em: f64,
}

impl<A: Attribute> Buff<A> for BuffYumemizukiMizukiEnhancedEM {
    fn change_attribute(&self, attribute: &mut A) {
        attribute.set_value_by(
            AttributeName::ElementalMasteryExtra,
            "梦见月瑞希「廓然梦生」",
            self.em * 0.1,
        );
    }
}

impl BuffMeta for BuffYumemizukiMizukiEnhancedEM {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::YumemizukiMizukiEnhancedEM,
        name_locale: locale!(
            zh_cn: "梦见月瑞希-「廓然梦生」",
            en: "Yumemizuki Mizuki-Unclouded Dream"
        ),
        image: BuffImage::Avatar(CharacterName::YumemizukiMizuki),
        genre: BuffGenre::Character,
        description: Some(locale!(
            zh_cn: "强化状态下，梦浮期间队伍中附近角色的元素精通提升，提升值为梦见月瑞希元素精通的10%。",
            en: "During the buffed Dreamdrifter state, nearby party members gain Elemental Mastery equal to 10% of Mizuki's Elemental Mastery."
        )),
        from: BuffFrom::Character(CharacterName::YumemizukiMizuki),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "em",
            title: locale!(zh_cn: "梦见月瑞希的元素精通", en: "EM of Mizuki"),
            config: ItemConfigType::Float { min: 0.0, max: 10000.0, default: 1000.0 }
        }
    ]);

    fn create<A: Attribute>(b: &BuffConfig) -> Box<dyn Buff<A>> {
        let em = match *b {
            BuffConfig::YumemizukiMizukiEnhancedEM { em } => em,
            _ => 0.0,
        };
        Box::new(BuffYumemizukiMizukiEnhancedEM { em })
    }
}
