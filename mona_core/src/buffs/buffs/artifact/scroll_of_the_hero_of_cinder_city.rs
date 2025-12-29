use smallvec::{SmallVec, smallvec};
use crate::artifacts::ArtifactSetName;
use crate::attribute::{Attribute, AttributeName};
use crate::buffs::{Buff, BuffConfig};
use crate::buffs::buff::BuffMeta;
use crate::buffs::buff_meta::{BuffFrom, BuffGenre, BuffImage, BuffMetaData};
use crate::buffs::buff_name::BuffName;
use crate::common::item_config_type::{ConfigElements8Multi, ItemConfig, ItemConfigType};

pub struct BuffScrollOfTheHeroOfCinderCity4 {
    pub elements: ConfigElements8Multi,
    pub rate1: f64,
    pub rate2: f64,
}

impl<A: Attribute> Buff<A> for BuffScrollOfTheHeroOfCinderCity4 {
    fn change_attribute(&self, attribute: &mut A) {
        for &element in self.elements.collect_elements().iter() {
            let bonus_attribute_name = AttributeName::bonus_name_by_element(element);
            // Combined bonus: rate1 * 12% + rate2 * 28%
            let combined = self.rate1 * 0.12 + self.rate2 * 0.28;
            attribute.set_value_by(bonus_attribute_name, "烬城勇者绘卷4", combined);
        }
    }
}

impl BuffMeta for BuffScrollOfTheHeroOfCinderCity4 {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::ScrollOfTheHeroOfCinderCity4,
        name_locale: crate::common::i18n::locale!(
            zh_cn: "烬城勇者绘卷4",
            en: "Scroll of the Hero of Cinder City (4)",
        ),
        image: BuffImage::Artifact(ArtifactSetName::ScrollOfTheHeroOfCinderCity),
        genre: BuffGenre::Artifact,
        description: Some(crate::common::i18n::locale!(
            zh_cn: "装备者触发其对应元素类型的相关反应后，队伍中附近的所有角色的该元素反应相关的元素伤害加成提升12%，持续15秒。若触发该效果时，装备者处于夜魂加持状态下，还将使队伍中附近的所有角色的与该元素反应相关的元素伤害加成提升28%，持续20秒。装备者处于后台时也能触发上述效果。同名圣遗物套装产生的伤害加成效果无法叠加。",
            en: "After the equipping character triggers a reaction related to their Elemental Type, all nearby party members gain a 12% Elemental DMG Bonus for the Elemental Types involved in the elemental reaction for 15s. If the equipping character is in the Nightsoul's Blessing state when triggering this effect, all nearby party members gain an additional 28% Elemental DMG Bonus for the Elemental Types involved in the elemental reaction for 20s. The equipping character can trigger this effect while off-field, and the DMG bonus from Artifact Sets with the same name do not stack.",
        )),
        from: BuffFrom::Artifact(ArtifactSetName::ScrollOfTheHeroOfCinderCity)
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "elements",
            title: crate::common::i18n::locale!(
                zh_cn: "元素",
                en: "Elements",
            ),
            config: ItemConfigType::Element8Multi {
                default: ConfigElements8Multi { pyro: false, electro: false, dendro: false, cryo: false, anemo: false, geo: false, hydro: false, physical: false }
            }
        },
        ItemConfig {
            name: "rate1",
            title: crate::common::i18n::locale!(
                zh_cn: "效果1比例",
                en: "Ratio 1",
            ),
            config: ItemConfigType::Float { min: 0.0, max: 1.0, default: 1.0 }
        },
        ItemConfig {
            name: "rate2",
            title: crate::common::i18n::locale!(
                zh_cn: "效果2比例",
                en: "Ratio 2",
            ),
            config: ItemConfigType::Float { min: 0.0, max: 1.0, default: 1.0 }
        }
    ]);

    fn create<A: Attribute>(b: &BuffConfig) -> Box<dyn Buff<A>> {
        let (elements, rate1, rate2) = match *b {
            BuffConfig::ScrollOfTheHeroOfCinderCity4 { ref elements, rate1, rate2 } => (elements.clone(), rate1, rate2),
            _ => (ConfigElements8Multi { pyro: false, electro: false, dendro: false, cryo: false, anemo: false, geo: false, hydro: false, physical: false }, 0.0, 0.0)
        };

        Box::new(BuffScrollOfTheHeroOfCinderCity4 { elements, rate1, rate2 })
    }
}
