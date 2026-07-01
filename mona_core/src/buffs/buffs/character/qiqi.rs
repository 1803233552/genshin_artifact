use crate::attribute::{Attribute, AttributeName};
use crate::buffs::{Buff};
use crate::buffs::buff::BuffMeta;
use crate::buffs::buff_meta::{BuffFrom, BuffGenre, BuffImage, BuffMetaData};
use crate::buffs::buff_name::BuffName;
use crate::character::CharacterName;
use crate::common::item_config_type::{ItemConfig, ItemConfigType};

pub struct BuffQiqiTalent2StellarConduct;

impl<A: Attribute> Buff<A> for BuffQiqiTalent2StellarConduct {
    fn change_attribute(&self, attribute: &mut A) {
        // 七宝奉真·辉映·星超导：寒病鬼差持续期间，队伍中自己的角色造成的超导、星超导、冰元素扩散反应伤害提升50%
        attribute.set_value_by(AttributeName::EnhanceSuperconduct, "BUFF: 七七「七宝奉真」（辉映·星超导）", 0.5);
        attribute.set_value_by(AttributeName::EnhanceStellarConduct, "BUFF: 七七「七宝奉真」（辉映·星超导）", 0.5);
        attribute.set_value_by(AttributeName::EnhanceSwirlCryo, "BUFF: 七七「七宝奉真」（辉映·星超导）", 0.5);
    }
}

impl BuffMeta for BuffQiqiTalent2StellarConduct {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::QiqiTalent2StellarConduct,
        name_locale: crate::common::i18n::locale!(
            zh_cn: "七七-「七宝奉真」（辉映·星超导）",
            en: "Qiqi - Rite of Resurrection (Stellar Conduct)",
        ),
        image: BuffImage::Avatar(CharacterName::Qiqi),
        genre: BuffGenre::Character,
        description: Some(crate::common::i18n::locale!(
            zh_cn: "七七天赋「七宝奉真」（辉映·星超导）：寒病鬼差持续期间，队伍中自己的角色造成的超导、星超导、冰元素扩散反应伤害提升50%。",
            en: "Qiqi Talent: During Herald of Frost, Superconduct, Stellar Conduct and Cryo Swirl reaction DMG dealt by your team's characters is increased by 50%.",
        )),
        from: BuffFrom::Character(CharacterName::Qiqi),
    };

    fn create<A: Attribute>(_b: &crate::buffs::BuffConfig) -> Box<dyn Buff<A>> {
        Box::new(BuffQiqiTalent2StellarConduct)
    }
}

pub struct BuffQiqiC6StellarConduct {
    pub atk: f64,
}

impl<A: Attribute> Buff<A> for BuffQiqiC6StellarConduct {
    fn change_attribute(&self, attribute: &mut A) {
        // 六命起死回骸·辉映·星超导：洞玄——除七七外队伍角色造成星超导反应伤害时，提升值相当于七七攻击力的600%
        attribute.set_value_by(AttributeName::StellarConductExtraFixedDmg, "BUFF: 七七「起死回骸」洞玄（辉映·星超导）", self.atk * 6.0);
    }
}

impl BuffMeta for BuffQiqiC6StellarConduct {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::QiqiC6StellarConduct,
        name_locale: crate::common::i18n::locale!(
            zh_cn: "七七-「起死回骸」洞玄（辉映·星超导）",
            en: "Qiqi - Rite of Return: Dongxuan (Stellar Conduct)",
        ),
        image: BuffImage::Avatar(CharacterName::Qiqi),
        genre: BuffGenre::Character,
        description: Some(crate::common::i18n::locale!(
            zh_cn: "七七命座6「起死回骸」（辉映·星超导）：施放仙法·救苦度厄后，七七获得4层洞玄；除七七外的队伍角色造成星超导反应伤害时，将消耗1层洞玄，提升造成的伤害，提升值相当于七七攻击力的600%。",
            en: "Qiqi C6 (Stellar Conduct): After casting Burst, allies (other than Qiqi) dealing Stellar Conduct reaction DMG gain a fixed DMG bonus equal to 600% of Qiqi's ATK.",
        )),
        from: BuffFrom::Character(CharacterName::Qiqi),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "atk",
            title: crate::common::i18n::locale!(zh_cn: "七七攻击力", en: "Qiqi's ATK"),
            config: ItemConfigType::Float { min: 0.0, max: 5000.0, default: 2000.0 },
        }
    ]);

    fn create<A: Attribute>(b: &crate::buffs::BuffConfig) -> Box<dyn Buff<A>> {
        let atk = match *b {
            crate::buffs::BuffConfig::QiqiC6StellarConduct { atk } => atk,
            _ => 2000.0,
        };

        Box::new(BuffQiqiC6StellarConduct { atk })
    }
}
