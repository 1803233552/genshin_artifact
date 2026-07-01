use crate::attribute::{Attribute, AttributeName};
use crate::buffs::{Buff, BuffConfig};
use crate::buffs::buff::BuffMeta;
use crate::buffs::buff_meta::{BuffFrom, BuffGenre, BuffImage, BuffMetaData};
use crate::buffs::buff_name::BuffName;
use crate::character::CharacterName;
use crate::common::i18n::locale;
use crate::common::item_config_type::{ItemConfig, ItemConfigType};

pub struct BuffSandroneTalent1 {
    pub atk: f64,
}

impl<A: Attribute> Buff<A> for BuffSandroneTalent1 {
    fn change_attribute(&self, attribute: &mut A) {
        let value = (self.atk / 100.0 * 0.007).min(0.14);
        attribute.set_value_by(AttributeName::EnhanceStellarConductBase, "BUFF: 桑多涅「星耀祝礼·唯理为光」", value);
    }
}

impl BuffMeta for BuffSandroneTalent1 {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::SandroneTalent1,
        name_locale: locale!(
            zh_cn: "桑多涅-「星耀祝礼·唯理为光」",
            en: "Sandrone - Stellar Blessing: Reason as Light",
        ),
        image: BuffImage::Avatar(CharacterName::Sandrone),
        genre: BuffGenre::Character,
        description: Some(locale!(
            zh_cn: "队伍中的角色触发星超导反应时，基于桑多涅的攻击力，每100点攻击力提升0.7%星超导反应基础伤害，至多14%。",
            en: "When party members trigger Stellar Conduct, increases Stellar Conduct base DMG based on Sandrone's ATK: every 100 ATK increases base DMG by 0.7%, up to 14%.",
        )),
        from: BuffFrom::Character(CharacterName::Sandrone),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "atk",
            title: locale!(zh_cn: "桑多涅攻击力", en: "Sandrone's ATK"),
            config: ItemConfigType::Float { min: 0.0, max: 5000.0, default: 2000.0 },
        }
    ]);

    fn create<A: Attribute>(b: &BuffConfig) -> Box<dyn Buff<A>> {
        let atk = match *b {
            BuffConfig::SandroneTalent1 { atk } => atk,
            _ => 2000.0,
        };

        Box::new(BuffSandroneTalent1 { atk })
    }
}

pub struct BuffSandroneC1;

impl<A: Attribute> Buff<A> for BuffSandroneC1 {
    fn change_attribute(&self, attribute: &mut A) {
        attribute.set_value_by(AttributeName::EnhanceStellarConduct, "BUFF: 桑多涅一命「鎏金未凋，夕暮已远」", 0.30);
    }
}

impl BuffMeta for BuffSandroneC1 {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::SandroneC1,
        name_locale: locale!(
            zh_cn: "桑多涅-「鎏金未凋，夕暮已远」",
            en: "Sandrone - Gilded Bloom, Distant Dusk",
        ),
        image: BuffImage::Avatar(CharacterName::Sandrone),
        genre: BuffGenre::Character,
        description: Some(locale!(
            zh_cn: "桑多涅命座1：队伍中的所有角色造成的星超导反应伤害提升30%。",
            en: "Sandrone C1: Stellar Conduct reaction DMG dealt by all party members is increased by 30%.",
        )),
        from: BuffFrom::Character(CharacterName::Sandrone),
    };

    fn create<A: Attribute>(_b: &BuffConfig) -> Box<dyn Buff<A>> {
        Box::new(BuffSandroneC1)
    }
}