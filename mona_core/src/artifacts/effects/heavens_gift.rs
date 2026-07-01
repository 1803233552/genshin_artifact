use crate::artifacts::artifact_trait::{ArtifactMetaData, ArtifactTrait};
use crate::artifacts::{ArtifactSetName, effect_config::ArtifactEffectConfig};
use crate::artifacts::effect::ArtifactEffect;
use crate::attribute::{Attribute, AttributeName};
use crate::character::character_common_data::CharacterCommonData;
use crate::common::Element;
use crate::common::item_config_type::{ItemConfig, ItemConfigType};

pub struct HeavensGiftEffect {
    pub element: Element,
    pub rate: f64,
    pub is_completed_witch_homework: bool,
    pub is_secret_arts: bool,
}

impl<A: Attribute> ArtifactEffect<A> for HeavensGiftEffect {
    fn effect2(&self, attribute: &mut A) {
        attribute.set_value_by(AttributeName::Recharge, "天之美赐2", 0.20);
    }
    fn effect4(&self, attribute: &mut A) {
        if !self.is_completed_witch_homework {
            return;
        }
        let bonus = if self.is_secret_arts { 0.40 } else { 0.20 };
        let attr = AttributeName::bonus_name_by_element(self.element);
        attribute.set_value_by(attr, "天之美赐4", bonus * self.rate);
    }
}

pub struct HeavensGift;

impl ArtifactTrait for HeavensGift {
    fn create_effect<A: Attribute>(config: &ArtifactEffectConfig, common: &CharacterCommonData) -> Box<dyn ArtifactEffect<A>> {
        Box::new(HeavensGiftEffect {
            element: common.static_data.element,
            rate: config.config_heavens_gift.rate,
            is_completed_witch_homework: config.config_heavens_gift.is_completed_witch_homework,
            is_secret_arts: config.config_heavens_gift.is_secret_arts,
        })
    }

    #[cfg(not(target_family = "wasm"))]
    const META_DATA: ArtifactMetaData = ArtifactMetaData {
        name: ArtifactSetName::HeavensGift,
        name_mona: "HeavensGift",
        name_locale: crate::common::i18n::locale!(
            zh_cn: "天之美赐",
            en: "Celestial Gift",
        ),
        flower: Some(crate::common::i18n::locale!(zh_cn: "天授之馨", en: "Fragrance Bestowed by Heaven")),
        feather: Some(crate::common::i18n::locale!(zh_cn: "天授之殁", en: "Demise Bestowed by Heaven")),
        sand: Some(crate::common::i18n::locale!(zh_cn: "天授之令", en: "Decree Bestowed by Heaven")),
        goblet: Some(crate::common::i18n::locale!(zh_cn: "天授之禄", en: "Bounty Bestowed by Heaven")),
        head: Some(crate::common::i18n::locale!(zh_cn: "天授之冕", en: "Crown Bestowed by Heaven")),
        star: (4, 5),
        effect1: None,
        effect2: Some(crate::common::i18n::locale!(
            zh_cn: "元素充能效率提升20%。",
            en: "Energy Recharge +20%.",
        )),
        effect3: None,
        effect4: Some(crate::common::i18n::locale!(
            zh_cn: "	若装备者已经完成了魔女的课业，则施放元素战技后，会获得「天光之引」效果：依据装备者的元素类型，使队伍中附近的所有角色获得20%对应元素伤害加成，持续20秒。装备者处于后台时也能触发上述效果，同名圣遗物套装产生的伤害加成效果无法叠加。
·队伍拥有「魔导·秘仪」效果时，「天光之引」效果将会升级为「凡世颂歌」，除装备者的元素类型外，还会依据队伍中自己的当前场上角色的元素类型，使队伍中附近的所有角色获得对应元素伤害加成，且上述两种元素伤害加成提升至40%，同元素类型的元素伤害加成效果无法叠加。",
            en: "After the equipping character completes Witch's Homework, the DMG dealt of their corresponding Elemental Type is increased by 20% (same Element does not stack). If further upgraded to Hymn of the Mortal World, this DMG Bonus is upgraded to 40%.",
        )),
        effect5: None,
        internal_id: 20006,
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG4: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "rate",
            title: crate::common::i18n::locale!(zh_cn: "效果应用比例", en: "Effect Apply Ratio"),
            config: ItemConfigType::Float { min: 0.0, max: 1.0, default: 1.0 },
        },
        ItemConfig {
            name: "is_completed_witch_homework",
            title: crate::common::i18n::locale!(zh_cn: "完成了「魔女的课业」", en: "Completed Witch's Homework"),
            config: ItemConfigType::Bool { default: true },
        },
        ItemConfig {
            name: "is_secret_arts",
            title: crate::common::i18n::locale!(zh_cn: "升级为「凡世颂歌」", en: "Upgraded to Hymn of the Mortal World"),
            config: ItemConfigType::Bool { default: true },
        },
    ]);
}
