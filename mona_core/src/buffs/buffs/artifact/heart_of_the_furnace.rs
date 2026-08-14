use crate::artifacts::ArtifactSetName;
use crate::attribute::{Attribute, AttributeName};
use crate::buffs::{Buff, BuffConfig};
use crate::buffs::buff::BuffMeta;
use crate::buffs::buff_meta::{BuffFrom, BuffGenre, BuffImage, BuffMetaData};
use crate::buffs::buff_name::BuffName;
use crate::common::item_config_type::{ItemConfig, ItemConfigType};

pub struct BuffHeartOfTheFurnace4 {
    pub rate: f64,
}

impl<A: Attribute> Buff<A> for BuffHeartOfTheFurnace4 {
    fn change_attribute(&self, attribute: &mut A) {
        attribute.set_value_by(
            AttributeName::EnhanceStellarGlimmerReaction,
            "buff「炉火融炼之心4」",
            0.50 * self.rate,
        );
    }
}

impl BuffMeta for BuffHeartOfTheFurnace4 {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::HeartOfTheFurnace4,
        name_locale: crate::common::i18n::locale!(zh_cn: "炉火融炼之心4", en: "Heart of the Furnace (4)"),
        image: BuffImage::Artifact(ArtifactSetName::HeartOfTheFurnace),
        genre: BuffGenre::Artifact,
        description: Some(crate::common::i18n::locale!(
            zh_cn: "装备者触发星烁反应或造成星烁反应伤害后的12秒内，队伍中附近所有角色造成的星烁反应伤害提升50%；装备者处于后台时也能触发，同名圣遗物套装产生的伤害加成效果无法叠加。",
            en: "For 12s after the equipping character triggers a Stellar Glimmer reaction or deals Stellar Glimmer reaction DMG, Stellar Glimmer reaction DMG dealt by all nearby party members is increased by 50%. The equipping character can trigger this effect while off-field, and the DMG bonus from Artifact Sets with the same name do not stack.",
        )),
        from: BuffFrom::Artifact(ArtifactSetName::HeartOfTheFurnace),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "rate",
            title: crate::common::i18n::locale!(zh_cn: "效果覆盖率", en: "Buff Uptime Ratio"),
            config: ItemConfigType::Float { min: 0.0, max: 1.0, default: 1.0 },
        },
    ]);

    fn create<A: Attribute>(b: &BuffConfig) -> Box<dyn Buff<A>> {
        let rate = match *b {
            BuffConfig::HeartOfTheFurnace4 { rate } => rate,
            _ => 1.0,
        };
        Box::new(BuffHeartOfTheFurnace4 { rate })
    }
}