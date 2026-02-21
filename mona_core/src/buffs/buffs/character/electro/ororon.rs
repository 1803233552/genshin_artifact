use crate::attribute::{Attribute, AttributeName, AttributeCommon};
use crate::buffs::{Buff, BuffConfig};
use crate::buffs::buff::BuffMeta;
use crate::buffs::buff_meta::{BuffFrom, BuffGenre, BuffImage, BuffMetaData};
use crate::buffs::buff_name::BuffName;
use crate::common::i18n::locale;
use crate::common::item_config_type::{ItemConfig, ItemConfigType};

pub struct BuffOroronC6 {
    pub stack: usize,
}

impl<A: Attribute> Buff<A> for BuffOroronC6 {
    fn change_attribute(&self, attribute: &mut A) {
        let value = (self.stack as f64) * 0.1;
        attribute.add_atk_percentage("欧洛伦C6「致深泉的颂赞」", value);
    }
}

impl BuffMeta for BuffOroronC6 {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::OroronC6,
        name_locale: locale!(
            zh_cn: "欧洛伦-C6「致深泉的颂赞」",
            en: "Ororon-C6: A Hymn to the Deep Well"
        ),
        image: BuffImage::Avatar(crate::character::CharacterName::Ororon),
        genre: BuffGenre::Character,
        description: Some(locale!(
            zh_cn: "触发突破天赋「夜翳的通感」的「显象超感」后，会使队伍中自己的当前场上角色的攻击力提升10%，持续9秒。该效果至多叠加3层，每层独立计算持续时间。",
            en: "After triggering a Hypersense from the Passive Talent \"Nightshade Nightwalk,\" the active character's ATK is increased by 10% for 9s. Max 3 stacks. Each stack's duration is independent."
        )),
        from: BuffFrom::Character(crate::character::CharacterName::Ororon),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "stack",
            title: locale!(
                zh_cn: "层数",
                en: "Stacks"
            ),
            config: ItemConfigType::Int { min: 0, max: 3, default: 0 }
        }
    ]);

    fn create<A: Attribute>(config: &BuffConfig) -> Box<dyn Buff<A>> {
        match *config {
            BuffConfig::OroronC6 { stack } => Box::new(BuffOroronC6 { stack }),
            _ => Box::new(BuffOroronC6 { stack: 0 })
        }
    }
}
