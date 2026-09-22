use crate::attribute::{Attribute, AttributeCommon, AttributeName};
use crate::buffs::buff::BuffMeta;
use crate::buffs::buff_meta::{BuffFrom, BuffGenre, BuffImage, BuffMetaData};
use crate::buffs::buff_name::BuffName;
use crate::buffs::{Buff, BuffConfig};
use crate::character::characters::electro::alyosha::ALYOSHA_SKILL;
use crate::character::CharacterName;
use crate::common::i18n::locale;
use crate::common::item_config_type::{ItemConfig, ItemConfigType};

pub struct BuffAlyoshaHunterPrecision {
    skill_level: usize,
    stacks: usize,
    stellar_conduct: bool,
    c6: bool,
}

impl<A: Attribute> Buff<A> for BuffAlyoshaHunterPrecision {
    fn change_attribute(&self, attribute: &mut A) {
        let max_stacks = if self.c6 { 2 } else { 1 };
        let stacks = self.stacks.clamp(0, max_stacks);
        let atk_bonus = ALYOSHA_SKILL.e_atk_bonus[self.skill_level.clamp(0, 14)] * stacks as f64;
        attribute.add_atk_percentage("BUFF: 阿罗夏「猎者之准」", atk_bonus);

        if self.stellar_conduct && stacks > 0 {
            attribute.set_value_by(
                AttributeName::EnhanceStellarConduct,
                "BUFF: 阿罗夏「星赴险域」",
                0.2 * stacks as f64,
            );
        }
        if stacks >= 2 {
            attribute.set_value_by(AttributeName::ElementalMastery, "BUFF: 阿罗夏六命「复夺旌幡」", 100.0);
        }
    }
}

impl BuffMeta for BuffAlyoshaHunterPrecision {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::AlyoshaHunterPrecision,
        name_locale: locale!(zh_cn: "阿罗夏-「猎者之准」", en: "Alyosha - Hunter's Precision"),
        image: BuffImage::Avatar(CharacterName::Alyosha),
        genre: BuffGenre::Character,
        description: Some(locale!(
            zh_cn: "激活弋猎印记后提升当前场上角色的攻击力。未解锁六命时至多生效1层；解锁六命后至多生效2层，且叠加至2层时额外提升100点元素精通。在辉映·星超导状态下额外提升20%星超导反应伤害。",
            en: "After activating Hunter's Mark, increases the active character's ATK. Before C6, at most 1 stack can take effect. At C6, up to 2 stacks can take effect, and reaching 2 stacks additionally grants 100 Elemental Mastery. In Radiance: Stellar-Conduct, also increases Stellar-Conduct reaction DMG by 20%."
        )),
        from: BuffFrom::Character(CharacterName::Alyosha),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "skill_level",
            title: locale!(zh_cn: "元素战技等级", en: "Elemental Skill Level"),
            config: ItemConfigType::Int { min: 1, max: 15, default: 10 },
        },
        ItemConfig {
            name: "stacks",
            title: locale!(zh_cn: "猎者之准层数", en: "Hunter's Precision Stacks"),
            config: ItemConfigType::Int { min: 0, max: 2, default: 2 },
        },
        ItemConfig {
            name: "stellar_conduct",
            title: locale!(zh_cn: "辉映·星超导", en: "Radiance: Stellar-Conduct"),
            config: ItemConfigType::Bool { default: true },
        },
        ItemConfig {
            name: "c6",
            title: locale!(zh_cn: "已解锁六命", en: "C6 Unlocked"),
            config: ItemConfigType::Bool { default: false },
        },
    ]);

    fn create<A: Attribute>(b: &BuffConfig) -> Box<dyn Buff<A>> {
        let (skill_level, stacks, stellar_conduct, c6) = match *b {
            BuffConfig::AlyoshaHunterPrecision { skill_level, stacks, stellar_conduct, c6 } => {
                (skill_level.saturating_sub(1), stacks, stellar_conduct, c6)
            }
            _ => (9, 1, true, false),
        };
        Box::new(BuffAlyoshaHunterPrecision { skill_level, stacks, stellar_conduct, c6 })
    }
}
