use crate::attribute::{Attribute, AttributeName};
use crate::buffs::{Buff, BuffConfig};
use crate::buffs::buff::BuffMeta;
use crate::buffs::buff_meta::{BuffFrom, BuffGenre, BuffImage, BuffMetaData};
use crate::buffs::buff_name::BuffName;
use crate::character::CharacterName;
use crate::common::i18n::locale;
use crate::common::item_config_type::{ItemConfig, ItemConfigType};

// 天赋「振铃同心」: 经过元素转化的「狩灾誓锤」命中后, 队伍中附近的其他角色获得「振铃鼓舞」5s。
// 该效果基于获得「振铃鼓舞」时布伦妮攻击力超过 2000 的部分,
// 普攻/重击/下落/E/Q 命中敌人时, 每 1 点 ATK 提升伤害 0.025%, 上限 +50%。
pub struct BuffPruneTalent2 {
    pub prune_atk: f64,
}

impl<A: Attribute> Buff<A> for BuffPruneTalent2 {
    fn change_attribute(&self, attribute: &mut A) {
        let extra = (self.prune_atk - 2000.0).max(0.0);
        let bonus = (0.00025 * extra).min(0.50);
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
    ]);

    fn create<A: Attribute>(b: &BuffConfig) -> Box<dyn Buff<A>> {
        let prune_atk = match *b {
            BuffConfig::PruneTalent2 { prune_atk } => prune_atk,
            _ => 0.0,
        };
        Box::new(BuffPruneTalent2 { prune_atk })
    }
}

// C6「故事结尾在这儿」: 受「振铃鼓舞」影响的角色触发任意元素反应后,
// 使布伦妮及附近其他拥有「振铃鼓舞」的角色攻击力 +350, 持续 5s。
pub struct BuffPruneC6;

impl<A: Attribute> Buff<A> for BuffPruneC6 {
    fn change_attribute(&self, attribute: &mut A) {
        attribute.set_value_by(AttributeName::ATKFixed, "BUFF: 布伦妮-「故事结尾在这儿」", 350.0);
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

    fn create<A: Attribute>(_: &BuffConfig) -> Box<dyn Buff<A>> {
        Box::new(BuffPruneC6)
    }
}
