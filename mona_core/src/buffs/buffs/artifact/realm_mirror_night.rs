use crate::attribute::{Attribute, AttributeName};
use crate::buffs::{Buff, BuffConfig};
use crate::buffs::buff::BuffMeta;
use crate::buffs::buff_meta::{BuffFrom, BuffGenre, BuffImage, BuffMetaData};
use crate::buffs::buff_name::BuffName;
use crate::common::i18n::locale;
use crate::common::item_config_type::{ItemConfig, ItemConfigType};
use crate::artifacts::ArtifactSetName;

pub struct BuffRealmMirrorNight {
    pub rate: f64,
}

impl<A: Attribute> Buff<A> for BuffRealmMirrorNight {
    fn change_attribute(&self, attribute: &mut A) {
        attribute.set_value_by(AttributeName::EnhanceMoonReaction, "穹境示现之夜-月辉明光", self.rate);
    }
}

impl BuffMeta for BuffRealmMirrorNight {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::RealmMirrorNight,
        name_locale: locale!(
            zh_cn: "穹境示现之夜-月辉明光",
            en: "Night of the Sky's Unveiling - Gleaming Moon: Intent",
        ),
        image: BuffImage::Artifact(ArtifactSetName::RealmMirrorNight),
        genre: BuffGenre::Artifact,
        description: Some(locale!(
            zh_cn: "队伍中的角色每拥有一种不同的「月辉明光」效果,队伍中的所有角色触发的月曜反应造成的伤害提升10%。由「月辉明光」产生的效果无法叠加。",
            en: "For each different 'Moonlight Faith' effect in the party, all characters' Moonlight Reaction DMG increases by 10%. Effects from 'Moonlight Faith' cannot stack.",
        )),
        from: BuffFrom::Artifact(ArtifactSetName::RealmMirrorNight),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "rate",
            title: locale!(
                zh_cn: "月曜反应增伤",
                en: "Moon Reaction Bonus"
            ),
            config: ItemConfigType::Float { min: 0.0, max: 0.4, default: 0.1 },
        }
    ]);

    fn create<A: Attribute>(b: &BuffConfig) -> Box<dyn Buff<A>> {
        let rate = match *b {
            BuffConfig::RealmMirrorNight { rate } => rate,
            _ => 0.0
        };

        Box::new(BuffRealmMirrorNight {
            rate,
        })
    }
}
