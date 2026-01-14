use crate::artifacts::artifact_trait::{ArtifactMetaData, ArtifactTrait};
use crate::artifacts::{ArtifactSetName, effect_config::ArtifactEffectConfig};
use crate::artifacts::effect::ArtifactEffect;
use crate::attribute::{Attribute, AttributeName};
use crate::character::character_common_data::CharacterCommonData;
use crate::common::item_config_type::{ItemConfig, ItemConfigType};

pub struct AubadeOfMorningstarAndMoonEffect {
    pub rate: f64,
    pub is_ascendant_gleam: bool,
}

impl<A: Attribute> ArtifactEffect<A> for AubadeOfMorningstarAndMoonEffect {
    fn effect2(&self, attribute: &mut A) {
        attribute.set_value_by(AttributeName::ElementalMastery, "晨星与月的晓歌2", 80.0);
    }
    fn effect4(&self, attribute: &mut A) {
        let mut bonus = 0.2;
        if self.is_ascendant_gleam {
            bonus += 0.4;
        }
        attribute.set_value_by(AttributeName::EnhanceMoonReaction, "晨星与月的晓歌4", bonus * self.rate);
    }
}

pub struct AubadeOfMorningstarAndMoon;

impl ArtifactTrait for AubadeOfMorningstarAndMoon {
    fn create_effect<A: Attribute>(config: &ArtifactEffectConfig, _: &CharacterCommonData) -> Box<dyn ArtifactEffect<A>> {
        Box::new(AubadeOfMorningstarAndMoonEffect {
            rate: config.config_aubade_of_morningstar_and_moon.rate,
            is_ascendant_gleam: config.config_aubade_of_morningstar_and_moon.is_ascendant_gleam,
        })
    }

    #[cfg(not(target_family = "wasm"))]
    const META_DATA: ArtifactMetaData = ArtifactMetaData {
        name: ArtifactSetName::AubadeOfMorningstarAndMoon,
        name_mona: "AubadeOfMorningstarAndMoon",
        name_locale: crate::common::i18n::locale!(
            zh_cn: "晨星与月的晓歌",
            en: "Aubade of Morningstar and Moon",
        ),
        flower: Some(crate::common::i18n::locale!(zh_cn: "献与月的华梦", en: "Moonlit Offering's Opulent Dream")),
        feather: Some(crate::common::i18n::locale!(zh_cn: "献与月的离光", en: "Moonlit Offering's Parting Light")),
        sand: Some(crate::common::i18n::locale!(zh_cn: "献与月的终时", en: "Moonlit Offering's Final Hour")),
        goblet: Some(crate::common::i18n::locale!(zh_cn: "献与月的酹祭", en: "Moonlit Offering's Libation")),
        head: Some(crate::common::i18n::locale!(zh_cn: "献与月的银冕", en: "Moonlit Offering's Silver Crown")),
        star: (5, 5),
        effect1: None,
        effect2: Some(crate::common::i18n::locale!(
            zh_cn: "元素精通提高80点。",
            en: "Increases Elemental Mastery by 80.",
        )),
        effect3: None,
        effect4: Some(crate::common::i18n::locale!(
            zh_cn: "装备者处于队伍后台时，造成的月曜反应伤害提升20%；队伍的月兆等级至少为满辉时，造成的月曜反应伤害进一步提升40%。上述效果将在装备者位于场上3秒后移除。",
            en: "When the equipping character is off-field, Lunar Reaction DMG is increased by 20%. When the party’s Moonsign Level is at least Ascendant Gleam, Lunar Reaction DMG will be further increased by 40%. This effect will disappear after the equipping character is active for 3s.",
        )),
        effect5: None,
        internal_id: 20003,
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG4: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "rate",
            title: crate::common::i18n::locale!(zh_cn: "处于后台或在场时间<3秒比例", en: "Off-field or Active < 3s Ratio"),
            config: ItemConfigType::Float { min: 0.0, max: 1.0, default: 1.0 },
        },
        ItemConfig {
            name: "is_ascendant_gleam",
            title: crate::common::i18n::locale!(zh_cn: "月兆等级为满辉", en: "Moonsign Level >= Ascendant Gleam"),
            config: ItemConfigType::Bool { default: true },
        }
    ]);
}
