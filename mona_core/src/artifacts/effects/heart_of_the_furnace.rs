use crate::artifacts::artifact_trait::{ArtifactMetaData, ArtifactTrait};
use crate::artifacts::{ArtifactSetName, effect_config::ArtifactEffectConfig};
use crate::artifacts::effect::ArtifactEffect;
use crate::attribute::{Attribute, AttributeName};
use crate::attribute::attribute::AttributeCommon;
use crate::character::character_common_data::CharacterCommonData;
use crate::common::item_config_type::{ItemConfig, ItemConfigType};

pub struct HeartOfTheFurnaceEffect {
    pub rate: f64,
}

impl<A: Attribute> ArtifactEffect<A> for HeartOfTheFurnaceEffect {
    fn effect2(&self, attribute: &mut A) {
        attribute.add_atk_percentage("炉火融炼之心2", 0.18);
    }

    fn effect4(&self, attribute: &mut A) {
        attribute.add_atk_percentage("炉火融炼之心4", 0.12 * self.rate);
        attribute.set_value_by(
            AttributeName::EnhanceStellarGlimmerReaction,
            "炉火融炼之心4",
            0.50 * self.rate,
        );
    }
}

pub struct HeartOfTheFurnace;

impl ArtifactTrait for HeartOfTheFurnace {
    fn create_effect<A: Attribute>(config: &ArtifactEffectConfig, _: &CharacterCommonData) -> Box<dyn ArtifactEffect<A>> {
        Box::new(HeartOfTheFurnaceEffect {
            rate: config.config_heart_of_the_furnace.rate,
        })
    }

    #[cfg(not(target_family = "wasm"))]
    const META_DATA: ArtifactMetaData = ArtifactMetaData {
        name: ArtifactSetName::HeartOfTheFurnace,
        name_mona: "heartOfTheFurnace",
        name_locale: crate::common::i18n::locale!(zh_cn: "炉火融炼之心", en: "Heart of the Furnace"),
        flower: Some(crate::common::i18n::locale!(zh_cn: "熔铸者的揣度", en: "Foundryman's Conjecture")),
        feather: Some(crate::common::i18n::locale!(zh_cn: "熔铸者的观测", en: "Foundryman's Observation")),
        sand: Some(crate::common::i18n::locale!(zh_cn: "熔铸者的计算", en: "Foundryman's Calculus")),
        goblet: Some(crate::common::i18n::locale!(zh_cn: "熔铸者的雅量", en: "Foundryman's Magnanimity")),
        head: Some(crate::common::i18n::locale!(zh_cn: "熔铸者的继志", en: "Foundryman's Legacy")),
        star: (4, 5),
        effect1: None,
        effect2: Some(crate::common::i18n::locale!(zh_cn: "攻击力提高18%。", en: "ATK +18%.")),
        effect3: None,
        effect4: Some(crate::common::i18n::locale!(
            zh_cn: "装备者触发星烁反应或造成星烁反应伤害后的12秒内，攻击力提升12%，队伍中附近所有角色造成的星烁反应伤害提升50%；装备者处于后台时也能触发上述效果，同名圣遗物套装产生的伤害加成效果无法叠加。",
            en: "For 12s after the equipping character triggers a Stellar Glimmer reaction or deals Stellar Glimmer reaction DMG, their ATK is increased by 12%, and Stellar Glimmer reaction DMG dealt by all nearby party members is increased by 50%. The equipping character can trigger this effect while off-field, and the DMG bonus from Artifact Sets with the same name do not stack.",
        )),
        effect5: None,
        internal_id: 20008,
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