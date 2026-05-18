use crate::attribute::{Attribute, AttributeCommon, AttributeName};
use crate::buffs::{Buff, BuffConfig};
use crate::buffs::buff::BuffMeta;
use crate::buffs::buff_meta::{BuffFrom, BuffGenre, BuffImage, BuffMetaData};
use crate::buffs::buff_name::BuffName;
use crate::character::CharacterName;
use crate::common::i18n::locale;
use crate::common::item_config_type::{ItemConfig, ItemConfigType};

// 天赋「戏言的杰作」: 在奇谋状态下，队伍中附近的其他角色对敌人触发冰元素相关反应后的8秒内，
// 该角色的攻击力提升15%，洛恩的攻击力提升15%。
pub struct BuffLohenTalent2 {
    pub rate: f64,
}

impl<A: Attribute> Buff<A> for BuffLohenTalent2 {
    fn change_attribute(&self, attribute: &mut A) {
        attribute.add_atk_percentage("BUFF: 洛恩-「戏言的杰作」", 0.15 * self.rate);
    }
}

impl BuffMeta for BuffLohenTalent2 {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::LohenTalent2,
        name_locale: locale!(
            zh_cn: "洛恩-「戏言的杰作」",
            en: "Lohen-「Masterpiece of Jest」"
        ),
        image: BuffImage::Avatar(CharacterName::Lohen),
        genre: BuffGenre::Character,
        description: Some(locale!(
            zh_cn: "奇谋状态下，队伍中附近的其他角色对敌人触发冰元素相关反应后的8秒内，该角色与洛恩的攻击力提升15%。",
            en: "Lohen A4 Talent: In Stratagem state, after a nearby party member triggers a Cryo-related reaction, that character and Lohen gain +15% ATK for 8s."
        )),
        from: BuffFrom::Character(CharacterName::Lohen),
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
            BuffConfig::LohenTalent2 { rate } => rate,
            _ => 1.0,
        };
        Box::new(BuffLohenTalent2 { rate })
    }
}

// C2「凡飞翔者，皆为靶标」: 处于奇谋状态下时，特殊E镂骨彻心命中敌人或施放Q裁罚遂成后的4秒内，
// 洛恩获得「破邪之刃」效果，其下次NA/CA命中敌人时追加500% ATK 冰范围伤害，
// 并使队伍中附近的其他角色的元素精通提升200点，持续8秒。
pub struct BuffLohenC2 {
    pub rate: f64,
}

impl<A: Attribute> Buff<A> for BuffLohenC2 {
    fn change_attribute(&self, attribute: &mut A) {
        attribute.set_value_by(AttributeName::ElementalMastery, "BUFF: 洛恩C2-「凡飞翔者，皆为靶标」", 200.0 * self.rate);
    }
}

impl BuffMeta for BuffLohenC2 {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::LohenC2,
        name_locale: locale!(
            zh_cn: "洛恩-「凡飞翔者，皆为靶标」",
            en: "Lohen-「All Who Soar Are Targets」"
        ),
        image: BuffImage::Avatar(CharacterName::Lohen),
        genre: BuffGenre::Character,
        description: Some(locale!(
            zh_cn: "洛恩二命: 触发「破邪之刃」时, 队伍中附近的其他角色元素精通+200, 持续8秒。",
            en: "Lohen C2: When 「Edge of Exorcism」 triggers, nearby other party members gain +200 Elemental Mastery for 8s."
        )),
        from: BuffFrom::Character(CharacterName::Lohen),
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
            BuffConfig::LohenC2 { rate } => rate,
            _ => 1.0,
        };
        Box::new(BuffLohenC2 { rate })
    }
}
