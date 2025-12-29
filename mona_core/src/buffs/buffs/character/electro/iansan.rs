use crate::attribute::{Attribute, AttributeName, AttributeCommon};
use crate::buffs::{Buff, BuffConfig};
use crate::buffs::buff::BuffMeta;
use crate::buffs::buff_meta::{BuffFrom, BuffGenre, BuffImage, BuffMetaData};
use crate::buffs::buff_name::BuffName;
use crate::character::CharacterName;
use crate::common::i18n::locale;
use crate::common::item_config_type::{ItemConfig, ItemConfigType};

pub struct BuffIansanTalent2 {
    pub nightsoul: f64,
    pub atk: f64,
    pub skill_level: usize,
    pub off_field_buff: bool,
    pub training_buff: bool,
}

impl<A: Attribute> Buff<A> for BuffIansanTalent2 {
    fn change_attribute(&self, attribute: &mut A) {
        let max_bonus = [
            330.0, 370.0, 410.0, 450.0, 490.0, 530.0, 570.0, 610.0, 650.0, 690.0, 730.0, 770.0, 810.0, 850.0, 890.0
        ];
        let limit = max_bonus[self.skill_level.clamp(0, 14)];

        let bonus = if self.nightsoul < 42.0 {
            self.nightsoul * 0.005 * self.atk
        } else {
            0.27 * self.atk
        };

        let final_bonus = bonus.min(limit);
        attribute.set_value_by(AttributeName::ATKFixed, "伊安珊天赋2", final_bonus);

        if self.off_field_buff {
            attribute.add_atk_percentage("伊安珊-「偷懒是健身大忌！」", 0.3);
        }
        if self.training_buff {
            attribute.set_value_by(AttributeName::BonusBase, "伊安珊-「沃陆之邦」的训教", 0.25);
        }
    }
}

impl BuffMeta for BuffIansanTalent2 {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::IansanTalent2,
        name_locale: locale!(
            zh_cn: "伊安珊-「动能标示」",
            en: "Iansan-「Kinetic Marker」"
        ),
        image: BuffImage::Avatar(CharacterName::Iansan),
        genre: BuffGenre::Character,
        description: Some(locale!(
            zh_cn: "若伊安珊的夜魂值少于42点，将基于伊安珊的夜魂值与攻击力，获得攻击力加成；若伊安珊拥有至少42点夜魂值，动能标示将切换至「炽烈声援！」模式，基于伊安珊的攻击力，获得更高的攻击力加成。",
            en: "If Iansan's Nightsoul points are less than 42, she gains an ATK bonus based on her Nightsoul points and ATK. If she has at least 42 Nightsoul points, the Kinetic Marker switches to 'Blazing Cheer!' mode, granting a higher ATK bonus based on her ATK."
        )),
        from: BuffFrom::Character(CharacterName::Iansan),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "nightsoul",
            title: locale!(
                zh_cn: "夜魂值",
                en: "Nightsoul Points"
            ),
            config: ItemConfigType::Float { min: 0.0, max: 42.0, default: 42.0 }
        },
        ItemConfig {
            name: "atk",
            title: locale!(
                zh_cn: "伊安珊攻击力",
                en: "Iansan ATK"
            ),
            config: ItemConfigType::Float { min: 0.0, max: 5000.0, default: 2000.0 }
        },
        ItemConfig {
            name: "skill_level",
            title: locale!(
                zh_cn: "天赋等级",
                en: "Talent Level"
            ),
            config: ItemConfigType::Int { min: 1, max: 15, default: 10 }
        },
        ItemConfig {
            name: "off_field_buff",
            title: locale!(
                zh_cn: "偷懒是健身大忌！",
                en: "Laziness is a taboo in fitness!"
            ),
            config: ItemConfigType::Bool { default: false }
        },
        ItemConfig {
            name: "training_buff",
            title: locale!(
                zh_cn: "「沃陆之邦」的训教",
                en: "Training of the \"Land of Earth\""
            ),
            config: ItemConfigType::Bool { default: false }
        }
    ]);

    fn create<A: Attribute>(b: &BuffConfig) -> Box<dyn Buff<A>> {
        let (nightsoul, atk, skill_level, off_field_buff, training_buff) = match *b {
            BuffConfig::IansanTalent2 { nightsoul, atk, skill_level, off_field_buff, training_buff } => (nightsoul, atk, skill_level, off_field_buff, training_buff),
            _ => (0.0, 0.0, 1, false, false)
        };
        Box::new(BuffIansanTalent2 {
            nightsoul,
            atk,
            skill_level: skill_level - 1,
            off_field_buff,
            training_buff,
        })
    }
}
