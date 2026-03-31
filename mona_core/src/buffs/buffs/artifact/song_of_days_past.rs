use crate::artifacts::ArtifactSetName;
use crate::attribute::{Attribute, AttributeName};
use crate::buffs::{Buff, BuffConfig};
use crate::buffs::buff::BuffMeta;
use crate::buffs::buff_meta::{BuffFrom, BuffGenre, BuffImage, BuffMetaData};
use crate::buffs::buff_name::BuffName;
use crate::common::i18n::locale;
use crate::common::item_config_type::{ItemConfig, ItemConfigType};

pub struct BuffSongOfDaysPast4 {
    pub regeneration: f64,
    pub rate: f64,
}

impl<A: Attribute> Buff<A> for BuffSongOfDaysPast4 {
    fn change_attribute(&self, attribute: &mut A) {
        let amount = self.regeneration.min(15000.0) * 0.08 * self.rate;
        attribute.set_value_by(AttributeName::ExtraDmgBase, "BUFF: 昔时之歌4", amount);
    }
}

impl BuffMeta for BuffSongOfDaysPast4 {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::SongOfDaysPast4,
        name_locale: locale!(
            zh_cn: "昔时之歌4",
            en: "Song of Days Past 4",
        ),
        image: BuffImage::Artifact(ArtifactSetName::SongOfDaysPast),
        genre: BuffGenre::Artifact,
        description: Some(locale!(
            zh_cn: "装备者对队伍中的角色进行治疗时，将产生持续6秒的渴盼效果，记录治疗的生命值回复量（包括溢出值）。持续时间结束时，渴盼效果将转变为「彼时的浪潮」效果：队伍中自己的当前场上角色的普通攻击、重击、下落攻击、元素战技与元素爆发命中敌人时，将基于渴盼效果所记录的回复量的8%提高造成的伤害，「彼时的浪潮」将在生效5次或10秒后移除。一次渴盼效果至多记录15000点回复量，同时至多存在一个，能够记录多个装备者的产生的回复量；装备者处于队伍后台时，依然能触发该效果。",
            en: "When the equipping character heals a party member, the Yearning effect will be created for 6s, recording healing received including overflow. After that, it transforms into Waves of Days Past: the active character's Normal, Charged, Plunging, Skill, and Burst hits gain bonus damage equal to 8% of the recorded healing. This effect is removed after triggering 5 times or after 10s. A single Yearning instance can record up to 15,000 healing and can record healing from multiple equipping characters. Can trigger while off-field.",
        )),
        from: BuffFrom::Artifact(ArtifactSetName::SongOfDaysPast),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "regeneration",
            title: locale!(
                zh_cn: "记录治疗量",
                en: "Recorded Healing"
            ),
            config: ItemConfigType::FloatInput { default: 15000.0 }
        },
        ItemConfig {
            name: "rate",
            title: locale!(
                zh_cn: "应用比例",
                en: "Apply Ratio"
            ),
            config: ItemConfigType::Float { min: 0.0, max: 1.0, default: 1.0 }
        }
    ]);

    fn create<A: Attribute>(b: &BuffConfig) -> Box<dyn Buff<A>> {
        let (regeneration, rate) = match *b {
            BuffConfig::SongOfDaysPast4 { regeneration, rate } => (regeneration, rate),
            _ => (0.0, 1.0)
        };

        Box::new(BuffSongOfDaysPast4 {
            regeneration,
            rate,
        })
    }
}