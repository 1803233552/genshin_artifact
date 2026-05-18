use crate::attribute::{Attribute, AttributeCommon, AttributeName};
use crate::buffs::{Buff, BuffConfig};
use crate::buffs::buff::BuffMeta;
use crate::buffs::buff_meta::{BuffFrom, BuffGenre, BuffImage, BuffMetaData};
use crate::buffs::buff_name::BuffName;
use crate::character::CharacterName;
use crate::common::i18n::locale;
use crate::common::item_config_type::{ItemConfig, ItemConfigType};

// 1固有天赋「魔女的前夜礼·寻魔之誓」：受「振铃鼓舞」影响的魔导角色触发扩散反应后，
// 其自身攻击力额外提高30%，持续5s。
pub struct BuffPruneTalent1 {
    pub rate: f64,
}

impl<A: Attribute> Buff<A> for BuffPruneTalent1 {
    fn change_attribute(&self, attribute: &mut A) {
        attribute.add_atk_percentage("BUFF: 布伦妮-「寻魔之誓」", 0.30 * self.rate);
    }
}

impl BuffMeta for BuffPruneTalent1 {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::PruneTalent1,
        name_locale: locale!(
            zh_cn: "布伦妮-「魔女的前夜礼·寻魔之誓」",
            en: "Prune-「The Witch's Eve Gift: Witch-Seeking Oath」"
        ),
        image: BuffImage::Avatar(CharacterName::Prune),
        genre: BuffGenre::Character,
        description: Some(locale!(
            zh_cn: "队伍中处于「振铃鼓舞」效果影响下的魔导角色对敌人触发任意元素反应后，若该角色触发的元素反应为扩散反应，则其自身的攻击力还将额外提高30%，持续5秒。",
            en: "Prune A1 Talent: When an Arcane character affected by Bell-Ringing Inspiration triggers a Swirl reaction, that character gains +30% ATK for 5s."
        )),
        from: BuffFrom::Character(CharacterName::Prune),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "rate",
            title: locale!(zh_cn: "效果应用比例", en: "Effect Apply Ratio"),
            config: ItemConfigType::Float { min: 0.0, max: 1.0, default: 1.0 },
        },
    ]);

    fn create<A: Attribute>(b: &BuffConfig) -> Box<dyn Buff<A>> {
        let rate = match *b {
            BuffConfig::PruneTalent1 { rate } => rate,
            _ => 1.0,
        };
        Box::new(BuffPruneTalent1 { rate })
    }
}

// 天赋「振铃同心」: 经过元素转化的「狩灾誓锤」命中后, 队伍中附近的其他角色获得「振铃鼓舞」5s。
// 该效果基于获得「振铃鼓舞」时布伦妮攻击力超过 2000 的部分,
// 普攻/重击/下落/E/Q 命中敌人时, 每 1 点 ATK 提升伤害 0.025%, 上限 +50%。
pub struct BuffPruneTalent2 {
    pub prune_atk: f64,
    pub rate: f64,
}

impl<A: Attribute> Buff<A> for BuffPruneTalent2 {
    fn change_attribute(&self, attribute: &mut A) {
        let extra = (self.prune_atk - 2000.0).max(0.0);
        let bonus = (0.00025 * extra).min(0.50) * self.rate;
        attribute.set_value_by(AttributeName::BonusBase, "BUFF: 布伦妮-「振铃同心」", bonus);
    }
}

impl BuffMeta for BuffPruneTalent2 {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::PruneTalent2,
        name_locale: locale!(
            zh_cn: "布伦妮-「振铃同心」",
            en: "Prune-「Bell-Ringing Heart」"
        ),
        image: BuffImage::Avatar(CharacterName::Prune),
        genre: BuffGenre::Character,
        description: Some(locale!(
            zh_cn: "布伦妮天赋「振铃同心」: 受影响的队友获得加成: 基于布伦妮攻击力超过2000的部分, 每1点提升本次攻击伤害0.025%, 上限+50%",
            en: "Prune A4 Talent: Bell-Ringing Inspiration: ATK over 2000 grants 0.025% per ATK damage bonus, max +50%"
        )),
        from: BuffFrom::Character(CharacterName::Prune),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "prune_atk",
            title: locale!(
                zh_cn: "布伦妮的攻击力",
                en: "Prune's ATK"
            ),
            config: ItemConfigType::Float { min: 0.0, max: 4000.0, default: 4000.0 },
        },
        ItemConfig {
            name: "rate",
            title: locale!(zh_cn: "效果应用比例", en: "Effect Apply Ratio"),
            config: ItemConfigType::Float { min: 0.0, max: 1.0, default: 1.0 },
        },
    ]);

    fn create<A: Attribute>(b: &BuffConfig) -> Box<dyn Buff<A>> {
        let (prune_atk, rate) = match *b {
            BuffConfig::PruneTalent2 { prune_atk, rate } => (prune_atk, rate),
            _ => (0.0, 1.0),
        };
        Box::new(BuffPruneTalent2 { prune_atk, rate })
    }
}

// C6「故事结尾在这儿」: 受「振铃鼓舞」影响的角色触发任意元素反应后,
// 使布伦妮及附近其他拥有「振铃鼓舞」的角色攻击力 +350, 持续 5s。
pub struct BuffPruneC6 {
    pub rate: f64,
}

impl<A: Attribute> Buff<A> for BuffPruneC6 {
    fn change_attribute(&self, attribute: &mut A) {
        attribute.set_value_by(AttributeName::ATKFixed, "BUFF: 布伦妮-「故事结尾在这儿」", 350.0 * self.rate);
    }
}

impl BuffMeta for BuffPruneC6 {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::PruneC6,
        name_locale: locale!(
            zh_cn: "布伦妮-「故事结尾在这儿」",
            en: "Prune-「The Story's Ending」"
        ),
        image: BuffImage::Avatar(CharacterName::Prune),
        genre: BuffGenre::Character,
        description: Some(locale!(
            zh_cn: "布伦妮六命: 受「振铃鼓舞」影响的角色触发元素反应后, 使附近拥有「振铃鼓舞」的角色攻击力+350, 持续5秒",
            en: "Prune C6: When a character with Bell-Ringing Inspiration triggers an Elemental Reaction, nearby characters with the same effect gain +350 ATK for 5s"
        )),
        from: BuffFrom::Character(CharacterName::Prune),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "rate",
            title: locale!(zh_cn: "效果应用比例", en: "Effect Apply Ratio"),
            config: ItemConfigType::Float { min: 0.0, max: 1.0, default: 1.0 },
        },
    ]);

    fn create<A: Attribute>(b: &BuffConfig) -> Box<dyn Buff<A>> {
        let rate = match *b {
            BuffConfig::PruneC6 { rate } => rate,
            _ => 1.0,
        };
        Box::new(BuffPruneC6 { rate })
    }
}
