use crate::artifacts::artifact_trait::{ArtifactMetaData, ArtifactTrait};
use crate::artifacts::{ArtifactSetName, effect_config::ArtifactEffectConfig};
use crate::artifacts::effect::ArtifactEffect;
use crate::attribute::{Attribute, AttributeName};
use crate::attribute::attribute::AttributeCommon;
use crate::character::character_common_data::CharacterCommonData;
use crate::common::item_config_type::{ItemConfig, ItemConfigType};

pub struct ScarletProofEffect {
    pub rate: f64,
}

impl<A: Attribute> ArtifactEffect<A> for ScarletProofEffect {
    fn effect2(&self, attribute: &mut A) {
        attribute.add_atk_percentage("血红之证2", 0.18);
    }

    fn effect4(&self, attribute: &mut A) {
        attribute.set_value_by(AttributeName::CriticalBase, "血红之证4", 0.16 * self.rate);
        attribute.set_value_by(AttributeName::EnhanceStellarSwirl, "血红之证4", 0.40 * self.rate);
    }
}

pub struct ScarletProof;

impl ArtifactTrait for ScarletProof {
    fn create_effect<A: Attribute>(config: &ArtifactEffectConfig, _: &CharacterCommonData) -> Box<dyn ArtifactEffect<A>> {
        Box::new(ScarletProofEffect {
            rate: config.config_scarlet_proof.rate,
        })
    }

    #[cfg(not(target_family = "wasm"))]
    const META_DATA: ArtifactMetaData = ArtifactMetaData {
        name: ArtifactSetName::ScarletProof,
        name_mona: "scarletProof",
        name_locale: crate::common::i18n::locale!(zh_cn: "血红之证", en: "Scarlet Proof"),
        flower: Some(crate::common::i18n::locale!(zh_cn: "感谢你的奉献", en: "Honor to Your Devotion")),
        feather: Some(crate::common::i18n::locale!(zh_cn: "铭记你的功勋", en: "Glory to Your Legacy")),
        sand: Some(crate::common::i18n::locale!(zh_cn: "授予你的年华", en: "Time Gifted Unto You")),
        goblet: Some(crate::common::i18n::locale!(zh_cn: "饮尽你的血泪", en: "Chalice of Your Blood and Sorrow")),
        head: Some(crate::common::i18n::locale!(zh_cn: "缅怀你的信仰", en: "Testament to Your Faith")),
        star: (4, 5),
        effect1: None,
        effect2: Some(crate::common::i18n::locale!(zh_cn: "攻击力提高18%。", en: "ATK +18%.")),
        effect3: None,
        effect4: Some(crate::common::i18n::locale!(
            zh_cn: "装备者触发星扩散反应后的10秒内，暴击率提升16%，星扩散反应造成的伤害提升40%。",
            en: "For 10s after the equipping character triggers a Stellar Swirl reaction, their CRIT Rate is increased by 16%, and their Stellar Swirl reaction DMG is increased by 40%.",
        )),
        effect5: None,
        internal_id: 20007,
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG4: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "rate",
            title: crate::common::i18n::locale!(zh_cn: "效果覆盖率", en: "Buff Uptime Ratio"),
            config: ItemConfigType::Float { min: 0.0, max: 1.0, default: 1.0 },
        },
    ]);
}