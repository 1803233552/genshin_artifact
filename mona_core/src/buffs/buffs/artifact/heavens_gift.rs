use crate::artifacts::ArtifactSetName;
use crate::attribute::{Attribute, AttributeName};
use crate::buffs::{Buff, BuffConfig};
use crate::buffs::buff::BuffMeta;
use crate::buffs::buff_meta::{BuffFrom, BuffGenre, BuffImage, BuffMetaData};
use crate::buffs::buff_name::BuffName;
use crate::common::item_config_type::{ConfigElements8Multi, ItemConfig, ItemConfigType};

pub struct BuffHeavensGift4 {
    pub elements1: ConfigElements8Multi,
    pub elements2: ConfigElements8Multi,
    pub is_secret_arts: bool,
    pub rate: f64,
}

impl<A: Attribute> Buff<A> for BuffHeavensGift4 {
    fn change_attribute(&self, attribute: &mut A) {
        let bonus = if self.is_secret_arts { 0.40 } else { 0.20 };
        let value = bonus * self.rate;
        let elements1 = self.elements1.collect_elements();
        for &element in elements1.iter() {
            let attr = AttributeName::bonus_name_by_element(element);
            attribute.set_value_by(attr, "buff「天之美赐4」", value);
        }
        if self.is_secret_arts {
            for &element in self.elements2.collect_elements().iter() {
                if elements1.contains(&element) {
                    continue;
                }
                let attr = AttributeName::bonus_name_by_element(element);
                attribute.set_value_by(attr, "buff「天之美赐4」", value);
            }
        }
    }
}

impl BuffMeta for BuffHeavensGift4 {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::HeavensGift4,
        name_locale: crate::common::i18n::locale!(
            zh_cn: "天之美赐4",
            en: "Celestial Gift (4)",
        ),
        image: BuffImage::Artifact(ArtifactSetName::HeavensGift),
        genre: BuffGenre::Artifact,
        description: Some(crate::common::i18n::locale!(
            zh_cn: "若装备者已经完成了魔女的课业，则施放元素战技后，会获得「天光之引」效果：依据装备者的元素类型，使队伍中附近的所有角色获得20%对应元素伤害加成，持续20秒。装备者处于后台时也能触发上述效果，同名圣遗物套装产生的伤害加成效果无法叠加。
·队伍拥有「魔导·秘仪」效果时，「天光之引」效果将会升级为「凡世颂歌」，除装备者的元素类型外，还会依据队伍中自己的当前场上角色的元素类型，使队伍中附近的所有角色获得对应元素伤害加成，且上述两种元素伤害加成提升至40%，同元素类型的元素伤害加成效果无法叠加。",
            en: "After the equipping character completes Witch's Homework, casting an Elemental Skill grants Skylight's Lead: based on the equipping character's Elemental Type, all nearby party members gain a 20% Elemental DMG Bonus of that type for 20s. Triggers off-field too; same-set bonuses do not stack.\nWhen the team has the Arcane Mystery effect, Skylight's Lead is upgraded to Hymn of the Mortal World: besides the equipping character's element, the on-field character's element also receives the bonus, and both bonuses are raised to 40% (same element does not stack).",
        )),
        from: BuffFrom::Artifact(ArtifactSetName::HeavensGift),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "elements1",
            title: crate::common::i18n::locale!(
                zh_cn: "装备者元素",
                en: "Equipping Character Element",
            ),
            config: ItemConfigType::Element8Multi {
                default: ConfigElements8Multi { pyro: true, hydro: true, cryo: true, electro: true, anemo: true, geo: true, dendro: true, physical: false }
            },
        },
        ItemConfig {
            name: "elements2",
            title: crate::common::i18n::locale!(
                zh_cn: "当前场上角色元素（仅凡世颂歌）",
                en: "On-Field Character Element (Hymn only)",
            ),
            config: ItemConfigType::Element8Multi {
                default: ConfigElements8Multi { pyro: true, hydro: true, cryo: true, electro: true, anemo: true, geo: true, dendro: true, physical: false }
            },
        },
        ItemConfig {
            name: "is_secret_arts",
            title: crate::common::i18n::locale!(
                zh_cn: "升级为「凡世颂歌」",
                en: "Upgraded to Hymn of the Mortal World",
            ),
            config: ItemConfigType::Bool { default: true },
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

    fn create<A: Attribute>(b: &BuffConfig) -> Box<dyn Buff<A>> {
        let (elements1, elements2, is_secret_arts, rate) = match *b {
            BuffConfig::HeavensGift4 { ref elements1, ref elements2, is_secret_arts, rate } => (elements1.clone(), elements2.clone(), is_secret_arts, rate),
            _ => {
                let d = ConfigElements8Multi { pyro: true, hydro: true, cryo: true, electro: true, anemo: true, geo: true, dendro: true, physical: false };
                (d.clone(), d, true, 1.0)
            }
        };
        Box::new(BuffHeavensGift4 { elements1, elements2, is_secret_arts, rate })
    }
}
