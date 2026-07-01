use crate::attribute::{Attribute, AttributeName};
use crate::buffs::{Buff, BuffConfig};
use crate::buffs::buff::BuffMeta;
use crate::buffs::buff_meta::{BuffFrom, BuffGenre, BuffImage, BuffMetaData};
use crate::buffs::buff_name::BuffName;
use crate::character::CharacterName;
use crate::common::item_config_type::{ItemConfig, ItemConfigType};
use crate::enemies::Enemy;

pub struct BuffKleeC1;

impl<A: Attribute> Buff<A> for BuffKleeC1 {
    fn change_attribute(&self, attribute: &mut A) {
        // 可莉一命「连环轰隆」（魔导·秘仪强化态）：触发火花轰击效果后的12秒内，可莉的攻击力提升60%
        attribute.set_value_by(AttributeName::ATKPercentage, "BUFF: 可莉一命「连环轰隆」", 0.6);
    }
}

impl BuffMeta for BuffKleeC1 {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::KleeC1,
        name_locale: crate::common::i18n::locale!(
            zh_cn: "可莉-「连环轰隆」",
            en: "Klee-「Chained Reactions」",
        ),
        image: BuffImage::Avatar(CharacterName::Klee),
        genre: BuffGenre::Character,
        description: Some(crate::common::i18n::locale!(
            zh_cn: "可莉命座1（魔导·秘仪）：攻击与施放技能时，有几率召唤火花轰击敌人；触发该效果后的12秒内，可莉的攻击力提升60％。",
            en: "Klee C1 (Magus): When attacking or casting skills, there is a chance to summon sparks; for 12s after triggering this effect, Klee's ATK is increased by 60%.",
        )),
        from: BuffFrom::Character(CharacterName::Klee),
    };

    fn create<A: Attribute>(_b: &BuffConfig) -> Box<dyn Buff<A>> {
        Box::new(BuffKleeC1)
    }
}

pub struct BuffKleeC2;

impl<A: Attribute> Buff<A> for BuffKleeC2 {
    fn change_attribute(&self, attribute: &mut A) {
        attribute.set_value_by(AttributeName::DefMinus, "BUFF: 可莉二命「破破弹片」", 0.23);
    }
}

impl BuffMeta for BuffKleeC2 {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::KleeC2,
        name_locale: crate::common::i18n::locale!(
            zh_cn: "可莉-「破破弹片」",
            en: "Klee-「Explosive Frags」",
        ),
        image: BuffImage::Avatar(CharacterName::Klee),
        genre: BuffGenre::Character,
        description: Some(crate::common::i18n::locale!(
            zh_cn: "可莉命座2：蹦蹦炸弹的诡雷会使敌人防御力降低23％，持续10秒。",
            en: "可莉命座2：蹦蹦炸弹的诡雷会使敌人防御力降低23％，持续10秒。",
        )),
        from: BuffFrom::Character(CharacterName::Klee),
    };

    fn create<A: Attribute>(_b: &BuffConfig) -> Box<dyn Buff<A>> {
        Box::new(BuffKleeC2)
    }
}

pub struct BuffKleeC6 {
    pub is_self: bool,
}

impl<A: Attribute> Buff<A> for BuffKleeC6 {
    fn change_attribute(&self, attribute: &mut A) {
        // 火力全开（魔导·秘仪强化态）：队伍中其他角色+10%火元素伤害，可莉自己+50%火元素伤害
        let v = if self.is_self { 0.5 } else { 0.1 };
        attribute.set_value_by(AttributeName::BonusPyro, "BUFF: 可莉六命「火力全开」", v);
    }
}

impl BuffMeta for BuffKleeC6 {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::KleeC6,
        name_locale: crate::common::i18n::locale!(
            zh_cn: "可莉-「火力全开」",
            en: "Klee-「Blazing Delight」",
        ),
        image: BuffImage::Avatar(CharacterName::Klee),
        genre: BuffGenre::Character,
        description: Some(crate::common::i18n::locale!(
            zh_cn: "可莉命座6：施放轰轰火花后的25秒内，队伍中所有其他角色获得10％火元素伤害加成；魔导·秘仪强化态下，可莉自己获得50％火元素伤害加成。",
            en: "Klee C6: For 25s after casting Sparks 'n' Splash, all other party members gain 10% Pyro DMG Bonus; in the Magus Mechanicus state, Klee herself gains 50% Pyro DMG Bonus.",
        )),
        from: BuffFrom::Character(CharacterName::Klee),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "is_self",
            title: crate::common::i18n::locale!(
                zh_cn: "可莉自身（魔导·秘仪+50％）",
                en: "Klee Self (Magus +50%)",
            ),
            config: ItemConfigType::Bool { default: false }
        }
    ]);

    fn create<A: Attribute>(b: &BuffConfig) -> Box<dyn Buff<A>> {
        let is_self = match *b {
            BuffConfig::KleeC6 { is_self } => is_self,
            _ => false
        };
        Box::new(BuffKleeC6 { is_self })
    }
}
