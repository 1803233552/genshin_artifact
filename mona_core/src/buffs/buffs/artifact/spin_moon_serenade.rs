use crate::attribute::{Attribute, AttributeName};
use crate::buffs::{Buff, BuffConfig};
use crate::buffs::buff::BuffMeta;
use crate::buffs::buff_meta::{BuffFrom, BuffGenre, BuffImage, BuffMetaData};
use crate::buffs::buff_name::BuffName;
use crate::common::i18n::locale;
use crate::common::item_config_type::{ItemConfig, ItemConfigType};
use crate::artifacts::ArtifactSetName;

pub struct BuffSpinMoonSerenade {
    pub rate: f64,
    pub mode: usize,
}

impl<A: Attribute> Buff<A> for BuffSpinMoonSerenade {
    fn change_attribute(&self, attribute: &mut A) {
        attribute.set_value_by(AttributeName::EnhanceMoonReaction, "纺月的夜歌-月辉明光", self.rate);
        if self.mode == 1 {
            attribute.set_value_by(AttributeName::ElementalMastery, "纺月的夜歌-初辉", 60.0);
        } else if self.mode == 2 {
            attribute.set_value_by(AttributeName::ElementalMastery, "纺月的夜歌-满辉", 120.0);
        }
    }
}

impl BuffMeta for BuffSpinMoonSerenade {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::SpinMoonSerenade,
        name_locale: locale!(
            zh_cn: "纺月的夜歌-月辉明光",
            en: "Silken Moon's Serenade - Gleaming Moon: Devotion",
        ),
        image: BuffImage::Artifact(ArtifactSetName::SpinMoonSerenade),
        genre: BuffGenre::Artifact,
        description: Some(locale!(
            zh_cn: "队伍中的角色每拥有一种不同的「月辉明光」效果,队伍中的所有角色触发的月曜反应造成的伤害提升10%。由「月辉明光」产生的效果无法叠加。此外，队伍的月兆为初辉/满辉时，队伍中的所有角色的元素精通提高60点/120点。",
            en: "For each different 'Moonlight Faith' effect in the party, all characters' Moonlight Reaction DMG increases by 10%. Effects from 'Moonlight Faith' cannot stack. Additionally, when the party's Moon Phase is First/Full Radiance, all characters' Elemental Mastery increases by 60/120.",
        )),
        from: BuffFrom::Artifact(ArtifactSetName::SpinMoonSerenade),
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
        },
        ItemConfig {
            name: "mode",
            title: locale!(
                zh_cn: "月兆状态",
                en: "Moon Phase"
            ),
            config: ItemConfigType::Option {
                options: "无,初辉,满辉",
                default: 0,
            }
        }
    ]);

    fn create<A: Attribute>(b: &BuffConfig) -> Box<dyn Buff<A>> {
        let (rate, mode) = match *b {
            BuffConfig::SpinMoonSerenade { rate, mode } => (rate, mode),
            _ => (0.0, 0)
        };

        Box::new(BuffSpinMoonSerenade {
            rate,
            mode,
        })
    }
}
