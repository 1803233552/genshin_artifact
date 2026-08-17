use crate::artifacts::artifact_trait::{ArtifactMetaData, ArtifactTrait};
use crate::artifacts::ArtifactSetName;
use crate::artifacts::effect_config::ArtifactEffectConfig;
use super::super::effect::ArtifactEffect;
use crate::attribute::{Attribute, AttributeName};
use crate::character::character_common_data::CharacterCommonData;
use crate::common::Element;
use crate::common::item_config_type::{ItemConfig, ItemConfigType};

pub struct ViridescentVenererEffect {
    pub element: Element,
    pub rate: f64,
}

impl<T: Attribute> ArtifactEffect<T> for ViridescentVenererEffect {
    fn effect2(&self, attribute: &mut T) {
        attribute.set_value_by(AttributeName::BonusAnemo, "翠绿之影2", 0.15);
    }

    fn effect4(&self, attribute: &mut T) {
        attribute.set_value_by(AttributeName::EnhanceSwirlBase, "翠绿之影4", 0.6);
        attribute.set_value_by(AttributeName::EnhanceStellarSwirl, "翠绿之影4", 0.2);

        let res_minus = AttributeName::res_minus_name_by_element(self.element);
        attribute.set_value_by(res_minus, "翠绿之影4·扩散减抗", 0.4 * self.rate);
    }
}

pub struct ViridescentVenerer;

impl ArtifactTrait for ViridescentVenerer {
    fn create_effect<A: Attribute>(config: &ArtifactEffectConfig, _character_common_data: &CharacterCommonData) -> Box<dyn ArtifactEffect<A>> {
        Box::new(ViridescentVenererEffect {
            element: config.config_viridescent_venerer.element,
            rate: config.config_viridescent_venerer.rate,
        })
    }

    #[cfg(not(target_family = "wasm"))]
    const META_DATA: ArtifactMetaData = ArtifactMetaData {
        name: ArtifactSetName::ViridescentVenerer,
        name_mona: "viridescentVenerer",
        name_locale: crate::common::i18n::locale!(
            zh_cn: "翠绿之影",
            en: "Viridescent Venerer",
        ),
        flower: Some(crate::common::i18n::locale!(
            zh_cn: "野花记忆的绿野",
            en: "In Remembrance of Viridescent Fields",
        )),
        feather: Some(crate::common::i18n::locale!(
            zh_cn: "猎人青翠的箭羽",
            en: "Viridescent Arrow Feather",
        )),
        sand: Some(crate::common::i18n::locale!(
            zh_cn: "翠绿猎人的笃定",
            en: "Viridescent Venerer's Determination",
        )),
        goblet: Some(crate::common::i18n::locale!(
            zh_cn: "翠绿猎人的容器",
            en: "Viridescent Venerer's Vessel",
        )),
        head: Some(crate::common::i18n::locale!(
            zh_cn: "翠绿的猎人之冠",
            en: "Viridescent Venerer's Diadem",
        )),
        star: (4, 5),
        effect1: None,
        effect2: Some(crate::common::i18n::locale!(
            zh_cn: "获得15%风元素伤害加成。",
            en: "Anemo DMG Bonus +15%",
        )),
        effect3: None,
        effect4: Some(crate::common::i18n::locale!(
            zh_cn: "扩散反应造成的伤害提升60%，星扩散反应造成的伤害提升20%。根据扩散的元素类型，降低受到影响的敌人40%的对应元素抗性，持续10秒。对敌人触发星扩散反应时，也会降低其40%的冰元素抗性。同元素类型的抗性降低效果无法叠加。",
            en: "Increases Swirl DMG by 60% and Stellar Swirl DMG by 20%. Decreases affected opponents' corresponding Elemental RES by 40% for 10s based on the Swirled element. Triggering Stellar Swirl on an opponent also decreases their Cryo RES by 40%. RES reductions of the same Elemental Type cannot stack.",
        )),
        effect5: None,
        internal_id: 15002,
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG4: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "element",
            title: crate::common::i18n::locale!(
                zh_cn: "扩散元素",
                en: "Swirl Element",
            ),
            config: ItemConfigType::Element4 { default: Element::Electro },
        },
        ItemConfig {
            name: "rate",
            title: crate::common::i18n::locale!(
                zh_cn: "效果应用比例",
                en: "Effect Apply Ratio",
            ),
            config: ItemConfigType::Float { min: 0.0, max: 1.0, default: 1.0 },
        },
    ]);
}
