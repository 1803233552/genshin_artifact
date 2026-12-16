use crate::attribute::{Attribute, AttributeCommon, AttributeName};
use crate::buffs::buff::BuffMeta;
use crate::buffs::buff_meta::{BuffFrom, BuffGenre, BuffImage, BuffMetaData};
use crate::buffs::buff_name::BuffName;
use crate::buffs::{Buff, BuffConfig};
use crate::character::CharacterName;
use crate::common::i18n::locale;
use crate::common::item_config_type::{ItemConfig, ItemConfigType};

pub struct BuffVesnaTalent {
    pub cryo_anemo_count: usize,
    pub other_count: usize,
    pub c4: bool,
}

impl<A: Attribute> Buff<A> for BuffVesnaTalent {
    fn change_attribute(&self, attribute: &mut A) {
        let cryo_anemo_count = self.cryo_anemo_count.clamp(1, 4);
        let other_count = self.other_count.min(4usize.saturating_sub(cryo_anemo_count));
        let multiplier = if self.c4 { 3.0 } else { 1.0 };
        attribute.add_atk_percentage("BUFF: 薇斯纳天赋「理典·冬之凯风」", 0.06 * cryo_anemo_count as f64 * multiplier);
        attribute.set_value_by(AttributeName::ElementalMastery, "BUFF: 薇斯纳天赋「理典·冬之凯风」", 25.0 * other_count as f64 * multiplier);
    }
}

impl BuffMeta for BuffVesnaTalent {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::VesnaTalent,
        name_locale: locale!(zh_cn: "薇斯纳天赋-「理典·冬之凯风」", en: "Vesna Talent - Winter Gale Codex"),
        image: BuffImage::Avatar(CharacterName::Vesna),
        genre: BuffGenre::Character,
        description: Some(locale!(zh_cn: "依据队伍中角色的元素类型提升攻击力或元素精通；薇斯纳四命时该天赋效果提升至三倍。", en: "Increases ATK or Elemental Mastery based on the elements represented in the party; Vesna's C4 triples this talent's effects.")),
        from: BuffFrom::Character(CharacterName::Vesna),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig { name: "cryo_anemo_count", title: locale!(zh_cn: "队伍冰/风角色数量", en: "Team Cryo/Anemo Count"), config: ItemConfigType::Int { min: 1, max: 5, default: 4 } },
        ItemConfig { name: "other_count", title: locale!(zh_cn: "队伍其他元素角色数量", en: "Team Other Element Count"), config: ItemConfigType::Int { min: 0, max: 4, default: 0 } },
        ItemConfig { name: "c4", title: locale!(zh_cn: "薇斯纳四命效果", en: "Vesna C4 Effect"), config: ItemConfigType::Bool { default: false } },
    ]);

    fn create<A: Attribute>(b: &BuffConfig) -> Box<dyn Buff<A>> {
        let (cryo_anemo_count, other_count, c4) = match *b {
            BuffConfig::VesnaTalent { cryo_anemo_count, other_count, c4 } => (cryo_anemo_count, other_count, c4),
            _ => (0, 0, false),
        };
        Box::new(BuffVesnaTalent { cryo_anemo_count, other_count, c4 })
    }
}

pub struct BuffVesnaP1 {
    pub atk: f64,
}

impl<A: Attribute> Buff<A> for BuffVesnaP1 {
    fn change_attribute(&self, attribute: &mut A) {
        let base_bonus = (self.atk / 100.0 * 0.007).min(0.14);
        attribute.set_value_by(
            AttributeName::EnhanceStellarSwirlBase,
            "BUFF: 薇斯纳「星耀祝礼·散华序饰」",
            base_bonus,
        );
    }
}

impl BuffMeta for BuffVesnaP1 {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::VesnaP1,
        name_locale: locale!(zh_cn: "薇斯纳-「星耀祝礼·散华序饰」", en: "Vesna - Stellar Blessing: Floral Sequence"),
        image: BuffImage::Avatar(CharacterName::Vesna),
        genre: BuffGenre::Character,
        description: Some(locale!(zh_cn: "基于薇斯纳的攻击力，每100点攻击力提升星扩散反应基础伤害0.7%，至多14%。队伍角色在附近触发星扩散反应后，薇斯纳进入辉映·星扩散状态8秒（该计时状态暂不参与数值计算）。", en: "Every 100 ATK from Vesna increases Stellar Swirl base DMG by 0.7%, up to 14%. After a nearby party member triggers Stellar Swirl, Vesna enters Radiance: Stellar Swirl for 8s; this timed state is not currently included in numerical calculations.")),
        from: BuffFrom::Character(CharacterName::Vesna),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[ItemConfig {
        name: "atk",
        title: locale!(zh_cn: "薇斯纳攻击力", en: "Vesna ATK"),
        config: ItemConfigType::Float { min: 0.0, max: 5000.0, default: 2000.0 },
    }]);

    fn create<A: Attribute>(b: &BuffConfig) -> Box<dyn Buff<A>> {
        let atk = match *b {
            BuffConfig::VesnaP1 { atk } => atk,
            _ => 2000.0,
        };
        Box::new(BuffVesnaP1 { atk })
    }
}