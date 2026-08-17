use crate::attribute::{Attribute, AttributeName};
use crate::buffs::{Buff, BuffConfig};
use crate::buffs::buff::BuffMeta;
use crate::buffs::buff_meta::{BuffFrom, BuffGenre, BuffImage, BuffMetaData};
use crate::buffs::buff_name::BuffName;
use crate::character::CharacterName;
use crate::common::item_config_type::{ItemConfig, ItemConfigType};
use crate::enemies::Enemy;

pub struct BuffYaeMikoC1;

impl<A: Attribute> Buff<A> for BuffYaeMikoC1 {
    fn change_attribute(&self, attribute: &mut A) {
        attribute.set_value_by(AttributeName::BonusElectro, "BUFF: 八重神子一命：「野狐供真篇」", 0.5);
        attribute.set_value_by(AttributeName::EnhanceStellarConduct, "BUFF: 八重神子一命：「野狐供真篇」", 0.5);
    }
}

impl BuffMeta for BuffYaeMikoC1 {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::YaeMikoC1,
        name_locale: crate::common::i18n::locale!(
            zh_cn: "八重神子-「野狐供真篇」",
            en: "Yae - Yakan Offering",
        ),
        image: BuffImage::Avatar(CharacterName::YaeMiko),
        genre: BuffGenre::Character,
        description: Some(crate::common::i18n::locale!(
            zh_cn: "八重神子命座1（辉映·星超导）：八重神子触发超导/星超导反应或造成星超导反应伤害后，队伍中附近的角色获得50%雷元素伤害加成和50%星超导伤害加成，持续10秒，重复触发刷新持续时间。",
            en: "Yae C1 (Stellar Conduct): After Yae Miko triggers Superconduct/Stellar Conduct or deals Stellar Conduct reaction DMG, nearby party members gain 50% Electro DMG Bonus and 50% Stellar Conduct DMG Bonus for 10s. Repeated triggers refresh the duration.",
        )),
        from: BuffFrom::Character(CharacterName::YaeMiko)
    };

    fn create<A: Attribute>(_b: &BuffConfig) -> Box<dyn Buff<A>> {
        Box::new(BuffYaeMikoC1)
    }
}

pub struct BuffYaeMikoC2 {
    pub em: f64,
}

impl<A: Attribute> Buff<A> for BuffYaeMikoC2 {
    fn change_attribute(&self, attribute: &mut A) {
        attribute.set_value_by(AttributeName::ElementalMastery, "BUFF: 八重神子二命：「望月吼哕声」", self.em);
    }
}

impl BuffMeta for BuffYaeMikoC2 {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::YaeMikoC2,
        name_locale: crate::common::i18n::locale!(
            zh_cn: "八重神子-「望月吼哕声」",
            en: "Yae - The Shrine's Sacred Shade",
        ),
        image: BuffImage::Avatar(CharacterName::YaeMiko),
        genre: BuffGenre::Character,
        description: Some(crate::common::i18n::locale!(
            zh_cn: "八重神子命座2（辉映·星超导）：杀生樱在场时，根据其位阶使八重神子与队伍中自己的当前场上角色的元素精通提升60/90/120/200点。",
            en: "Yae C2 (Stellar Conduct): While Sesshou Sakura are on the field, Yae Miko and your own active character gain 60/90/120/200 Elemental Mastery based on the Sakura's level.",
        )),
        from: BuffFrom::Character(CharacterName::YaeMiko)
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "sakura_level",
            title: crate::common::i18n::locale!(zh_cn: "杀生樱位阶", en: "Sesshou Sakura Level"),
            config: ItemConfigType::Float { min: 1.0, max: 4.0, default: 4.0 },
        }
    ]);

    fn create<A: Attribute>(b: &BuffConfig) -> Box<dyn Buff<A>> {
        let sakura_level = match *b {
            BuffConfig::YaeMikoC2 { sakura_level } => sakura_level,
            _ => 4.0,
        };
        let em = match sakura_level.round() as i32 {
            1 => 60.0,
            2 => 90.0,
            3 => 120.0,
            _ => 200.0,
        };
        Box::new(BuffYaeMikoC2 { em })
    }
}

pub struct BuffYaeMikoC4;

impl<A: Attribute> Buff<A> for BuffYaeMikoC4 {
    fn change_attribute(&self, attribute: &mut A) {
        attribute.set_value_by(AttributeName::BonusElectro, "BUFF: 八重神子四命：「绯樱引雷章」", 0.2);
    }
}

impl BuffMeta for BuffYaeMikoC4 {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::YaeMikoC4,
        name_locale: crate::common::i18n::locale!(
            zh_cn: "八重神子-「绯樱引雷章」",
            en: "Yae-「Sakura Channeling」",
        ),
        image: BuffImage::Avatar(CharacterName::YaeMiko),
        genre: BuffGenre::Character,
        description: Some(crate::common::i18n::locale!(
            zh_cn: "八重神子命座4：杀生樱的落雷命中敌人后，队伍中附近的所有角色获得20%雷元素伤害加成，持续5秒。",
            en: "Yae Miko C4: When Sesshou Sakura lightning hits an opponent, all nearby party members gain a 20% Electro DMG Bonus for 5s.",
        )),
        from: BuffFrom::Character(CharacterName::YaeMiko)
    };

    fn create<A: Attribute>(b: &BuffConfig) -> Box<dyn Buff<A>> {
        Box::new(BuffYaeMikoC4)
    }
}
