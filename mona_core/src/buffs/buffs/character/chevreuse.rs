use crate::attribute::{Attribute, AttributeName, AttributeCommon};
use crate::buffs::{Buff, BuffConfig};
use crate::buffs::buff::BuffMeta;
use crate::buffs::buff_meta::{BuffFrom, BuffGenre, BuffImage, BuffMetaData};
use crate::buffs::buff_name::BuffName;
use crate::character::CharacterName;
use crate::common::i18n::locale;
use crate::common::item_config_type::{ItemConfig, ItemConfigType};

pub struct BuffChevreuseTalent1;

impl<A: Attribute> Buff<A> for BuffChevreuseTalent1 {
    fn change_attribute(&self, attribute: &mut A) {
        attribute.set_value_by(AttributeName::ResMinusPyro, "夏沃蕾-「尖兵协同战法」", 0.4);
        attribute.set_value_by(AttributeName::ResMinusElectro, "夏沃蕾-「尖兵协同战法」", 0.4);
    }
}

impl BuffMeta for BuffChevreuseTalent1 {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::ChevreuseTalent1,
        name_locale: locale!(
            zh_cn: "夏沃蕾-「尖兵协同战法」",
            en: "Chevreuse-「Vanguard's Coordinated Tactics」"
        ),
        image: BuffImage::Avatar(CharacterName::Chevreuse),
        genre: BuffGenre::Character,
        description: Some(locale!(
            zh_cn: "角色触发超载反应后，受本次反应影响的敌人的火元素与雷元素抗性降低40%，持续6秒。",
            en: "After a character triggers an Overloaded reaction, the Pyro and Electro RES of the opponent(s) affected by the reaction will be decreased by 40% for 6s."
        )),
        from: BuffFrom::Character(CharacterName::Chevreuse),
    };

    fn create<A: Attribute>(_: &BuffConfig) -> Box<dyn Buff<A>> {
        Box::new(BuffChevreuseTalent1)
    }
}

pub struct BuffChevreuseTalent2 {
    pub hp: f64,
}

impl<A: Attribute> Buff<A> for BuffChevreuseTalent2 {
    fn change_attribute(&self, attribute: &mut A) {
        let atk_bonus = ((self.hp / 1000.0).floor() * 0.01).min(0.4);
        attribute.add_atk_percentage("夏沃蕾-「纵阵武力统筹」", atk_bonus);
    }
}

impl BuffMeta for BuffChevreuseTalent2 {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::ChevreuseTalent2,
        name_locale: locale!(
            zh_cn: "夏沃蕾-「纵阵武力统筹」",
            en: "Chevreuse-「Vertical Force Coordination」"
        ),
        image: BuffImage::Avatar(CharacterName::Chevreuse),
        genre: BuffGenre::Character,
        description: Some(locale!(
            zh_cn: "夏沃蕾发射「超量装药弹头」后，基于夏沃蕾的生命值上限，每1000点生命值上限都将使队伍中所有火元素与雷元素角色的攻击力提升1%，持续30秒，至多提升40%。",
            en: "After Chevreuse fires an Overcharged Ball, all nearby Pyro and Electro characters in the party will have their ATK increased by 1% for every 1,000 Max HP Chevreuse has for 30s. ATK can be increased by up to 40% in this way."
        )),
        from: BuffFrom::Character(CharacterName::Chevreuse),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "hp",
            title: locale!(
                zh_cn: "夏沃蕾生命值上限",
                en: "Chevreuse Max HP"
            ),
            config: ItemConfigType::Float { min: 0.0, max: 40000.0, default: 40000.0 }
        }
    ]);

    fn create<A: Attribute>(b: &BuffConfig) -> Box<dyn Buff<A>> {
        let hp = match *b {
            BuffConfig::ChevreuseTalent2 { hp } => hp,
            _ => 0.0
        };
        Box::new(BuffChevreuseTalent2 { hp })
    }
}

pub struct BuffChevreuseC6 {
    pub stack: usize,
}

impl<A: Attribute> Buff<A> for BuffChevreuseC6 {
    fn change_attribute(&self, attribute: &mut A) {
        let bonus = self.stack as f64 * 0.2;
        attribute.set_value_by(AttributeName::BonusPyro, "夏沃蕾-「终结罪恶的追缉」", bonus);
        attribute.set_value_by(AttributeName::BonusElectro, "夏沃蕾-「终结罪恶的追缉」", bonus);
    }
}

impl BuffMeta for BuffChevreuseC6 {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::ChevreuseC6,
        name_locale: locale!(
            zh_cn: "夏沃蕾-「终结罪恶的追缉」",
            en: "Chevreuse-「In Pursuit of Ending Evil」"
        ),
        image: BuffImage::Avatar(CharacterName::Chevreuse),
        genre: BuffGenre::Character,
        description: Some(locale!(
            zh_cn: "队伍中的角色受到「近迫式急促拦射」的治疗后，获得20%火元素伤害加成与雷元素伤害加成，持续8秒，此效果至多叠加3层。",
            en: "After a character in the party is healed by Short-Range Rapid Interdiction Fire, they will gain a 20% Pyro DMG Bonus and Electro DMG Bonus for 8s. Max 3 stacks. Each stack's duration is counted independently."
        )),
        from: BuffFrom::Character(CharacterName::Chevreuse),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "stack",
            title: locale!(
                zh_cn: "层数",
                en: "Stacks"
            ),
            config: ItemConfigType::Int { min: 0, max: 3, default: 3 }
        }
    ]);

    fn create<A: Attribute>(b: &BuffConfig) -> Box<dyn Buff<A>> {
        let stack = match *b {
            BuffConfig::ChevreuseC6 { stack } => stack,
            _ => 0
        };
        Box::new(BuffChevreuseC6 { stack })
    }
}
