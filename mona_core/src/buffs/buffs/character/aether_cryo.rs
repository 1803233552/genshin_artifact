use crate::attribute::{Attribute, AttributeName};
use crate::buffs::buff::BuffMeta;
use crate::buffs::buff_meta::{BuffFrom, BuffGenre, BuffImage, BuffMetaData};
use crate::buffs::buff_name::BuffName;
use crate::buffs::{Buff, BuffConfig};
use crate::character::CharacterName;
use crate::common::i18n::locale;
use crate::common::item_config_type::{ItemConfig, ItemConfigType};

pub struct BuffAetherCryoTalent1 {
    pub atk: f64,
    pub radiance_mode: usize,
}

impl<A: Attribute> Buff<A> for BuffAetherCryoTalent1 {
    fn change_attribute(&self, attribute: &mut A) {
        let bonus = (self.atk / 100.0 * 0.0035).min(0.07);
        match self.radiance_mode {
            1 => attribute.set_value_by(
                AttributeName::EnhanceStellarConductBase,
                "BUFF: 冰旅行者「星耀祝礼·幻变冰镜」",
                bonus,
            ),
            2 => attribute.set_value_by(
                AttributeName::EnhanceStellarSwirlBase,
                "BUFF: 冰旅行者「星耀祝礼·幻变冰镜」",
                bonus,
            ),
            _ => {}
        }
    }
}

impl BuffMeta for BuffAetherCryoTalent1 {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::AetherCryoTalent1,
        name_locale: locale!(zh_cn: "冰旅行者-「星耀祝礼·幻变冰镜」", en: "Cryo Traveler - Stellar Blessing: Prismatic Ice Mirror"),
        image: BuffImage::Avatar(CharacterName::AetherCryo),
        genre: BuffGenre::Character,
        description: Some(locale!(
            zh_cn: "旅行者处于对应辉映状态时，队伍触发的超导/冰元素扩散转为星超导/星扩散；每100点旅行者攻击力使对应反应基础伤害提升0.35%，至多7%。处于队伍后台也可生效。",
            en: "While the Traveler is in the corresponding Radiance state, party Superconduct/Cryo Swirl becomes Stellar Conduct/Stellar Swirl. Every 100 ATK increases the corresponding reaction's base DMG by 0.35%, up to 7%. Works while off-field."
        )),
        from: BuffFrom::Character(CharacterName::AetherCryo),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig { name: "atk", title: locale!(zh_cn: "旅行者攻击力", en: "Traveler ATK"), config: ItemConfigType::Float { min: 0.0, max: 2000.0, default: 2000.0 } },
        ItemConfig { name: "radiance_mode", title: locale!(zh_cn: "辉映状态", en: "Radiance State"), config: ItemConfigType::Option { options: "无,星超导,星扩散", default: 1 } },
    ]);

    fn create<A: Attribute>(b: &BuffConfig) -> Box<dyn Buff<A>> {
        let (atk, radiance_mode) = match *b {
            BuffConfig::AetherCryoTalent1 { atk, radiance_mode } => (atk, radiance_mode),
            _ => (2000.0, 1),
        };
        Box::new(BuffAetherCryoTalent1 { atk, radiance_mode: radiance_mode.min(2) })
    }
}

pub struct BuffAetherCryoC2 {
    pub stellar_triggered: bool,
}

impl<A: Attribute> Buff<A> for BuffAetherCryoC2 {
    fn change_attribute(&self, attribute: &mut A) {
        attribute.set_value_by(
            AttributeName::ElementalMastery,
            "BUFF: 冰旅行者二命「嗡鸣的陨冰」",
            if self.stellar_triggered { 120.0 } else { 60.0 },
        );
    }
}

impl BuffMeta for BuffAetherCryoC2 {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::AetherCryoC2,
        name_locale: locale!(zh_cn: "冰旅行者-二命「嗡鸣的陨冰」", en: "Cryo Traveler C2 - Humming Meteoric Ice"),
        image: BuffImage::Avatar(CharacterName::AetherCryo),
        genre: BuffGenre::Character,
        description: Some(locale!(zh_cn: "冰晶命中后，当前场上角色元素精通提升60点；若其触发或造成星烁反应伤害，则改为提升120点，持续5秒。", en: "After an Ice Crystal hits, the active character gains 60 EM, increased to 120 after triggering or dealing Stellar reaction DMG, for 5s.")),
        from: BuffFrom::Character(CharacterName::AetherCryo),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig { name: "stellar_triggered", title: locale!(zh_cn: "已触发/造成星烁反应伤害", en: "Stellar Reaction Triggered/Dealt"), config: ItemConfigType::Bool { default: true } },
    ]);

    fn create<A: Attribute>(b: &BuffConfig) -> Box<dyn Buff<A>> {
        let stellar_triggered = match *b {
            BuffConfig::AetherCryoC2 { stellar_triggered } => stellar_triggered,
            _ => false,
        };
        Box::new(BuffAetherCryoC2 { stellar_triggered })
    }
}

pub struct BuffAetherCryoC6 {
    pub cold_glow_consumed: usize,
}

impl<A: Attribute> Buff<A> for BuffAetherCryoC6 {
    fn change_attribute(&self, attribute: &mut A) {
        let stacks = self.cold_glow_consumed.min(8);
        if stacks > 0 {
            attribute.set_value_by(
                AttributeName::EnhanceStellarGlimmerReaction,
                "BUFF: 冰旅行者六命「肃杀的熙冰」",
                0.05 * stacks as f64,
            );
        }
    }
}

impl BuffMeta for BuffAetherCryoC6 {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::AetherCryoC6,
        name_locale: locale!(zh_cn: "冰旅行者-六命「肃杀的熙冰」", en: "Cryo Traveler C6 - Grim Radiant Ice"),
        image: BuffImage::Avatar(CharacterName::AetherCryo),
        genre: BuffGenre::Character,
        description: Some(locale!(zh_cn: "施放聚冰成锋时，每消耗1层寒辉，使队伍中其他角色造成的星烁反应伤害提升5%，至多40%，持续15秒。", en: "When casting Glacial Spear, each Cold Glow stack consumed increases other party members' Stellar reaction DMG by 5%, up to 40%, for 15s.")),
        from: BuffFrom::Character(CharacterName::AetherCryo),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig { name: "cold_glow_consumed", title: locale!(zh_cn: "消耗寒辉层数", en: "Cold Glow Stacks Consumed"), config: ItemConfigType::Int { min: 0, max: 8, default: 8 } },
    ]);

    fn create<A: Attribute>(b: &BuffConfig) -> Box<dyn Buff<A>> {
        let cold_glow_consumed = match *b {
            BuffConfig::AetherCryoC6 { cold_glow_consumed } => cold_glow_consumed,
            _ => 8,
        };
        Box::new(BuffAetherCryoC6 { cold_glow_consumed: cold_glow_consumed.min(8) })
    }
}
