use crate::attribute::{Attribute, AttributeName};
use crate::buffs::{Buff, BuffConfig};
use crate::buffs::buff::BuffMeta;
use crate::buffs::buff_meta::{BuffFrom, BuffGenre, BuffImage, BuffMetaData};
use crate::buffs::buff_name::BuffName;
use crate::character::CharacterName;
use crate::common::Element;
use crate::common::item_config_type::{ItemConfig, ItemConfigType};
use crate::enemies::Enemy;

pub struct BuffSucroseTalent1;

impl<A: Attribute> Buff<A> for BuffSucroseTalent1 {
    fn change_attribute(&self, attribute: &mut A) {
        attribute.set_value_by(AttributeName::ElementalMastery, "BUFF: 砂糖天赋「触媒置换术」", 50.0);
    }
}

impl BuffMeta for BuffSucroseTalent1 {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::SucroseTalent1,
        name_locale: crate::common::i18n::locale!(
            zh_cn: "砂糖-「触媒置换术」",
            en: "Sucrose-「Catalyst Conversion」",
        ),
        image: BuffImage::Avatar(CharacterName::Sucrose),
        genre: BuffGenre::Character,
        description: Some(crate::common::i18n::locale!(
            zh_cn: "砂糖天赋1：砂糖触发扩散反应时，使队伍中所有对应元素类型的角色（不包括砂糖自己）元素精通提升50，持续8秒。",
            en: "砂糖天赋1：砂糖触发扩散反应时，使队伍中所有对应元素类型的角色（不包括砂糖自己）元素精通提升50，持续8秒。",
        )),
        from: BuffFrom::Character(CharacterName::Sucrose),
    };

    fn create<A: Attribute>(_b: &BuffConfig) -> Box<dyn Buff<A>> {
        Box::new(BuffSucroseTalent1)
    }
}


pub struct BuffSucroseTalent2 {
    pub em: f64
}

impl<A: Attribute> Buff<A> for BuffSucroseTalent2 {
    fn change_attribute(&self, attribute: &mut A) {
        let v = self.em * 0.2;
        attribute.set_value_by(AttributeName::ElementalMasteryExtra, "BUFF: 砂糖天赋「小小的慧风」", v);
    }
}

impl BuffMeta for BuffSucroseTalent2 {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::SucroseTalent2,
        name_locale: crate::common::i18n::locale!(
            zh_cn: "砂糖-「小小的慧风」",
            en: "Sucrose-「Mollis Favonius」",
        ),
        image: BuffImage::Avatar(CharacterName::Sucrose),
        genre: BuffGenre::Character,
        description: Some(crate::common::i18n::locale!(
            zh_cn: "砂糖天赋2：风灵作成·陆叁零捌或禁·风灵作成·染伍同构贰型命中敌人时，基于砂糖元素精通的20%,为队伍中所有角色（不包括砂糖自己）提供元素精通加成，持续8秒。",
            en: "砂糖天赋2：风灵作成·陆叁零捌或禁·风灵作成·染伍同构贰型命中敌人时，基于砂糖元素精通的20%,为队伍中所有角色（不包括砂糖自己）提供元素精通加成，持续8秒。",
        )),
        from: BuffFrom::Character(CharacterName::Sucrose),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "em",
            title: crate::common::i18n::locale!(
                zh_cn: "砂糖的元素精通",
                en: "Sucrose's EM",
            ),
            config: ItemConfigType::FloatInput { default: 200.0 }
        }
    ]);

    fn create<A: Attribute>(b: &BuffConfig) -> Box<dyn Buff<A>> {
        let em = match *b {
            BuffConfig::SucroseTalent2 { em } => em,
            _ => 0.0
        };

        Box::new(BuffSucroseTalent2 {
            em
        })
    }
}


pub struct BuffSucroseC6 {
    pub element: Element,
    pub magus: bool,
}

impl<A: Attribute> Buff<A> for BuffSucroseC6 {
    fn change_attribute(&self, attribute: &mut A) {
        let name = AttributeName::bonus_name_by_element(self.element);
        attribute.set_value_by(name, "BUFF: 砂糖六命「混元熵增论」", 0.2);
        // Buffed State：使队伍中附近的魔导角色额外获得8.57142%的对应元素伤害加成
        if self.magus {
            attribute.set_value_by(name, "BUFF: 砂糖六命「混元熵增论」（魔导·秘仪）", 0.0857142);
        }
    }
}

impl BuffMeta for BuffSucroseC6 {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::SucroseC6,
        name_locale: crate::common::i18n::locale!(
            zh_cn: "砂糖-「混元熵增论」",
            en: "Sucrose-「Chaotic Entropy」",
        ),
        image: BuffImage::Avatar(CharacterName::Sucrose),
        genre: BuffGenre::Character,
        description: Some(crate::common::i18n::locale!(
            zh_cn: "砂糖命座6：禁·风灵作成·柒伍同构贰型如果发生了元素转化，则使队伍中所有角色在技能持续时间内获得20%的对应元素伤害加成。",
            en: "砂糖命座6：禁·风灵作成·柒伍同构贰型如果发生了元素转化，则使队伍中所有角色在技能持续时间内获得20%的对应元素伤害加成。",
        )),
        from: BuffFrom::Character(CharacterName::Sucrose),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "element",
            title: crate::common::i18n::locale!(
                zh_cn: "扩散类型",
                en: "Swirl Type",
            ),
            config: ItemConfigType::Element4 { default: Element::Electro }
        },
        ItemConfig {
            name: "magus",
            title: crate::common::i18n::locale!(
                zh_cn: "魔导·秘仪强化（附近魔导角色额外+8.57142%）",
                en: "Magus (nearby Magus +8.57142%)",
            ),
            config: ItemConfigType::Bool { default: false }
        }
    ]);

    fn create<A: Attribute>(b: &BuffConfig) -> Box<dyn Buff<A>> {
        let (element, magus) = match *b {
            BuffConfig::SucroseC6 { element, magus } => (element, magus),
            _ => (Element::Electro, false)
        };

        Box::new(BuffSucroseC6 {
            element,
            magus,
        })
    }
}

pub struct BuffSucroseTalentMagusE;

impl<A: Attribute> Buff<A> for BuffSucroseTalentMagusE {
    fn change_attribute(&self, attribute: &mut A) {
        // 魔导·秘仪：召唤小型风灵后15秒内，队伍中附近角色全类型伤害提升5.71428%
        attribute.set_value_by(AttributeName::BonusBase, "BUFF: 砂糖「魔导·秘仪」（小型风灵）", 0.0571428);
    }
}

impl BuffMeta for BuffSucroseTalentMagusE {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::SucroseTalentMagusE,
        name_locale: crate::common::i18n::locale!(
            zh_cn: "砂糖-「魔导·秘仪」（小型风灵）",
            en: "Sucrose-Magus Mechanicus (Small Wind Spirit)",
        ),
        image: BuffImage::Avatar(CharacterName::Sucrose),
        genre: BuffGenre::Character,
        description: Some(crate::common::i18n::locale!(
            zh_cn: "砂糖「魔导·秘仪」：队伍中编入至少2名魔导角色时生效。召唤小型风灵（元素战技）后的15秒内，队伍中附近的角色的普通攻击、重击、下落攻击、元素战技和元素爆发造成的伤害提升5.71428%。",
            en: "Sucrose Magus Mechanicus: Requires at least 2 Magus characters. Within 15s of casting the small wind spirit (E), nearby party members' Normal/Charged/Plunging/Skill/Burst DMG increases by 5.71428%.",
        )),
        from: BuffFrom::Character(CharacterName::Sucrose),
    };

    fn create<A: Attribute>(_b: &BuffConfig) -> Box<dyn Buff<A>> {
        Box::new(BuffSucroseTalentMagusE)
    }
}

pub struct BuffSucroseTalentMagusQ;

impl<A: Attribute> Buff<A> for BuffSucroseTalentMagusQ {
    fn change_attribute(&self, attribute: &mut A) {
        // 魔导·秘仪：召唤大型风灵后20秒内，队伍中附近的魔导角色全类型伤害提升7.14285%
        attribute.set_value_by(AttributeName::BonusBase, "BUFF: 砂糖「魔导·秘仪」（大型风灵）", 0.0714285);
    }
}

impl BuffMeta for BuffSucroseTalentMagusQ {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::SucroseTalentMagusQ,
        name_locale: crate::common::i18n::locale!(
            zh_cn: "砂糖-「魔导·秘仪」（大型风灵）",
            en: "Sucrose-Magus Mechanicus (Large Wind Spirit)",
        ),
        image: BuffImage::Avatar(CharacterName::Sucrose),
        genre: BuffGenre::Character,
        description: Some(crate::common::i18n::locale!(
            zh_cn: "砂糖「魔导·秘仪」：队伍中编入至少2名魔导角色时生效。召唤大型风灵（元素爆发）后的20秒内，队伍中附近的魔导角色的普通攻击、重击、下落攻击、元素战技和元素爆发造成的伤害提升7.14285%。",
            en: "Sucrose Magus Mechanicus: Requires at least 2 Magus characters. Within 20s of casting the large wind spirit (Q), nearby Magus characters' Normal/Charged/Plunging/Skill/Burst DMG increases by 7.14285%.",
        )),
        from: BuffFrom::Character(CharacterName::Sucrose),
    };

    fn create<A: Attribute>(_b: &BuffConfig) -> Box<dyn Buff<A>> {
        Box::new(BuffSucroseTalentMagusQ)
    }
}
