use crate::attribute::{Attribute, AttributeName};
use crate::buffs::{Buff};
use crate::buffs::buff::BuffMeta;
use crate::buffs::buff_meta::{BuffFrom, BuffGenre, BuffImage, BuffMetaData};
use crate::buffs::buff_name::BuffName;
use crate::character::CharacterName;
use crate::common::item_config_type::{ItemConfig, ItemConfigType};

pub struct BuffCynoC1StellarConduct;

impl<A: Attribute> Buff<A> for BuffCynoC1StellarConduct {
    fn change_attribute(&self, attribute: &mut A) {
        // 一命「立仪·俯览昼冥」（辉映·星超导）：进入启途誓使状态时额外获得「偕日共升」效果，元素精通提升200点，可传递给下一名登场角色
        attribute.set_value_by(AttributeName::ElementalMastery, "BUFF: 赛诺「立仪·俯览昼冥」偕日共升（辉映·星超导）", 200.0);
    }
}

impl BuffMeta for BuffCynoC1StellarConduct {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::CynoC1StellarConduct,
        name_locale: crate::common::i18n::locale!(
            zh_cn: "赛诺-「立仪·俯览昼冥」偕日共升（辉映·星超导）",
            en: "Cyno - Ascension: Hael's Drift (Stellar Conduct)",
        ),
        image: BuffImage::Avatar(CharacterName::Cyno),
        genre: BuffGenre::Character,
        description: Some(crate::common::i18n::locale!(
            zh_cn: "赛诺命座1「立仪·俯览昼冥」（辉映·星超导）：赛诺进入启途誓使状态时，额外获得「偕日共升」效果，元素精通提升200点；该效果可传递给场上的下一名登场角色。",
            en: "Cyno C1 (Stellar Conduct): When Cyno enters the Pactsworn Pathclearer state, he gains the Sun-Rite effect, increasing Elemental Mastery by 200. This effect can be passed to the next character on the field.",
        )),
        from: BuffFrom::Character(CharacterName::Cyno),
    };

    fn create<A: Attribute>(_b: &crate::buffs::BuffConfig) -> Box<dyn Buff<A>> {
        Box::new(BuffCynoC1StellarConduct)
    }
}

pub struct BuffCynoC2StellarConduct {
    pub stack: f64,
}

impl<A: Attribute> Buff<A> for BuffCynoC2StellarConduct {
    fn change_attribute(&self, attribute: &mut A) {
        // 二命「令仪·引谒归灵」（辉映·星超导）：处于偕日共升效果下的角色的普通攻击或重击命中敌人时，该角色造成的星超导反应伤害提升10%，至多叠加5层
        attribute.set_value_by(AttributeName::EnhanceStellarConduct, "BUFF: 赛诺「令仪·引谒归灵」（辉映·星超导）", 0.1 * self.stack);
    }
}

impl BuffMeta for BuffCynoC2StellarConduct {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::CynoC2StellarConduct,
        name_locale: crate::common::i18n::locale!(
            zh_cn: "赛诺-「令仪·引谒归灵」（辉映·星超导）",
            en: "Cyno - Ceremony: Homecoming of Spirits (Stellar Conduct)",
        ),
        image: BuffImage::Avatar(CharacterName::Cyno),
        genre: BuffGenre::Character,
        description: Some(crate::common::i18n::locale!(
            zh_cn: "赛诺命座2「令仪·引谒归灵」（辉映·星超导）：处于「偕日共升」效果下的角色，其普通攻击或重击命中敌人时，该角色造成的星超导反应伤害提升10%，至多叠加5层（最多50%）。",
            en: "Cyno C2 (Stellar Conduct): While affected by Sun-Rite, when a character's Normal or Charged Attack hits an enemy, the Stellar Conduct reaction DMG they deal is increased by 10%, stacking up to 5 times (up to 50%).",
        )),
        from: BuffFrom::Character(CharacterName::Cyno),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "stack",
            title: crate::common::i18n::locale!(zh_cn: "叠加层数", en: "Stacks"),
            config: ItemConfigType::Float { min: 0.0, max: 5.0, default: 5.0 },
        }
    ]);

    fn create<A: Attribute>(b: &crate::buffs::BuffConfig) -> Box<dyn Buff<A>> {
        let stack = match *b {
            crate::buffs::BuffConfig::CynoC2StellarConduct { stack } => stack,
            _ => 5.0,
        };

        Box::new(BuffCynoC2StellarConduct { stack })
    }
}
