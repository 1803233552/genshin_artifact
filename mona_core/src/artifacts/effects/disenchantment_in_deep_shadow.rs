use crate::artifacts::artifact_trait::{ArtifactMetaData, ArtifactTrait};
use crate::artifacts::{ArtifactSetName, effect_config::ArtifactEffectConfig};
use crate::artifacts::effect::ArtifactEffect;
use crate::attribute::{Attribute, AttributeName};
use crate::attribute::attribute::AttributeCommon;
use crate::character::character_common_data::CharacterCommonData;
use crate::common::item_config_type::{ItemConfig, ItemConfigType};

pub struct DisenchantmentInDeepShadowEffect {
    pub rate: f64,
}

impl<A: Attribute> ArtifactEffect<A> for DisenchantmentInDeepShadowEffect {
    fn effect2(&self, attribute: &mut A) {
        attribute.add_atk_percentage("影中沉凝的幻灭2", 0.18);
    }
    fn effect4(&self, attribute: &mut A) {
        attribute.set_value_by(AttributeName::EnhanceSuperconduct, "影中沉凝的幻灭4", 0.80);
        attribute.set_value_by(AttributeName::EnhanceStellarConduct, "影中沉凝的幻灭4", 0.40);
        attribute.set_value_by(AttributeName::CriticalBase, "影中沉凝的幻灭4", 0.16 * self.rate);
    }
}

pub struct DisenchantmentInDeepShadow;

impl ArtifactTrait for DisenchantmentInDeepShadow {
    fn create_effect<A: Attribute>(config: &ArtifactEffectConfig, _: &CharacterCommonData) -> Box<dyn ArtifactEffect<A>> {
        Box::new(DisenchantmentInDeepShadowEffect {
            rate: config.config_disenchantment_in_deep_shadow.rate,
        })
    }

    #[cfg(not(target_family = "wasm"))]
    const META_DATA: ArtifactMetaData = ArtifactMetaData {
        name: ArtifactSetName::DisenchantmentInDeepShadow,
        name_mona: "DisenchantmentInDeepShadow",
        name_locale: crate::common::i18n::locale!(
            zh_cn: "影中沉凝的幻灭",
            en: "Disenchantment in Deep Shadow",
        ),
        flower: Some(crate::common::i18n::locale!(zh_cn: "止于荣礼的缎彩", en: "Streamers of Ceremony's End")),
        feather: Some(crate::common::i18n::locale!(zh_cn: "止于妙想成型的锋毫", en: "Quill of Realized Whim")),
        sand: Some(crate::common::i18n::locale!(zh_cn: "止于宏伟梦醒的时刻", en: "Hour of Grand Awakening")),
        goblet: Some(crate::common::i18n::locale!(zh_cn: "止于祝庆的喝礼", en: "Toast of Celebration's End")),
        head: Some(crate::common::i18n::locale!(zh_cn: "止于阔步跌坠的灵摆", en: "Pendulum of Faltered Stride")),
        star: (4, 5),
        effect1: None,
        effect2: Some(crate::common::i18n::locale!(
            zh_cn: "攻击力提高18%。",
            en: "ATK +18%.",
        )),
        effect3: None,
        effect4: Some(crate::common::i18n::locale!(
            zh_cn: "超导反应造成的伤害提升80%，星超导反应造成的伤害提升40%；装备者攻击受到超导或星超导反应影响的敌人时，本次攻击的暴击率提高16%。",
            en: "Superconduct DMG is increased by 80%, and Stellar Conduct DMG is increased by 40%. When the equipping character attacks opponents affected by Superconduct or Stellar Conduct, this attack's CRIT Rate is increased by 16%.",
        )),
        effect5: None,
        internal_id: 20005,
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG4: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "rate",
            title: crate::common::i18n::locale!(zh_cn: "效果应用比例", en: "Effect Apply Ratio"),
            config: ItemConfigType::Float { min: 0.0, max: 1.0, default: 1.0 },
        },
    ]);
}
