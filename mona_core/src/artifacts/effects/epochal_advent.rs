use crate::artifacts::artifact_trait::{ArtifactMetaData, ArtifactTrait};
use crate::artifacts::{ArtifactSetName, effect_config::ArtifactEffectConfig};
use crate::artifacts::effect::ArtifactEffect;
use crate::attribute::{Attribute, AttributeCommon, AttributeName};
use crate::character::character_common_data::CharacterCommonData;
use crate::common::item_config_type::{ItemConfig, ItemConfigType};

pub struct EpochalAdventEffect {
    pub active: bool,
    pub rate: f64,
}

impl<A: Attribute> ArtifactEffect<A> for EpochalAdventEffect {
    fn effect2(&self, attribute: &mut A) {
        attribute.add_atk_percentage("肇史之遗2", 0.18);
    }

    fn effect4(&self, attribute: &mut A) {
        if !self.active {
            return;
        }
        // 持有「星火」时获得「不灭明光」：冰元素伤害暴击率提升 20%，
        // 若该伤害为星烁反应伤害，则暴击率额外提升 20%。
        attribute.set_value_by(AttributeName::CriticalCryo, "肇史之遗4：不灭明光（冰伤暴击率）", 0.20 * self.rate);
        attribute.set_value_by(AttributeName::CriticalStellarConduct, "肇史之遗4：不灭明光（星烁暴击率）", 0.20 * self.rate);
        attribute.set_value_by(AttributeName::CriticalStellarSwirl, "肇史之遗4：不灭明光（星烁暴击率）", 0.20 * self.rate);
    }
}

pub struct EpochalAdvent;

impl ArtifactTrait for EpochalAdvent {
    fn create_effect<A: Attribute>(config: &ArtifactEffectConfig, _common: &CharacterCommonData) -> Box<dyn ArtifactEffect<A>> {
        Box::new(EpochalAdventEffect {
            active: config.config_epochal_advent.active,
            rate: config.config_epochal_advent.rate,
        })
    }

    #[cfg(not(target_family = "wasm"))]
    const META_DATA: ArtifactMetaData = ArtifactMetaData {
        name: ArtifactSetName::EpochalAdvent,
        name_mona: "EpochalAdvent",
        name_locale: crate::common::i18n::locale!(zh_cn: "肇史之遗", en: "Epochal Advent"),
        flower: Some(crate::common::i18n::locale!(zh_cn: "恩典之华", en: "Blossom of Grace")),
        feather: Some(crate::common::i18n::locale!(zh_cn: "承命之翎", en: "Pinion of Ordained Duty")),
        sand: Some(crate::common::i18n::locale!(zh_cn: "含信之晷", en: "Sundial of the Everfaithful")),
        goblet: Some(crate::common::i18n::locale!(zh_cn: "坚贞之盏", en: "Chalice of Steadfastness")),
        head: Some(crate::common::i18n::locale!(zh_cn: "公义之冕", en: "Crown of Righteousness")),
        star: (5, 5),
        effect1: None,
        effect2: Some(crate::common::i18n::locale!(zh_cn: "攻击力提高18%。", en: "ATK +18%.")),
        effect3: None,
        effect4: Some(crate::common::i18n::locale!(
            zh_cn: "装备者施放元素战技、元素爆发或进行普通攻击时，将获得一枚「星火」，至多持有两枚。持有「星火」时，装备者获得「不灭明光」：造成的冰元素伤害的暴击率提升20%，若该伤害为星烁反应伤害，则暴击率额外提升20%。装备者处于场上时，每3秒将会移除一枚「星火」；「星火」全部熄灭后，将移除「不灭明光」。",
            en: "The equipping character gains 1 Starspark when they use an Elemental Skill, Elemental Burst, or perform a Normal Attack. Up to 2 Starsparks can be held at once. The equipping character gains Undying Radiance while holding at least 1 Starspark. This effect increases the CRIT Rate of their Cryo DMG by 20%, with an additional 20% CRIT Rate if that DMG is Stellar Glimmer reaction DMG. The equipping character loses 1 Starspark every 3s while on the field. Undying Radiance ends when all Starsparks are extinguished."
        )),
        effect5: None,
        internal_id: 15049,
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG4: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "active",
            title: crate::common::i18n::locale!(zh_cn: "「不灭明光」生效", en: "Undying Radiance Active"),
            config: ItemConfigType::Bool { default: true },
        },
        ItemConfig {
            name: "rate",
            title: crate::common::i18n::locale!(zh_cn: "效果应用比例", en: "Effect Apply Ratio"),
            config: ItemConfigType::Float { min: 0.0, max: 1.0, default: 1.0 },
        },
    ]);
}
