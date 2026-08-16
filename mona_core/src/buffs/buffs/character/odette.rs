use crate::attribute::{Attribute, AttributeCommon, AttributeName};
use crate::buffs::buff::BuffMeta;
use crate::buffs::buff_meta::{BuffFrom, BuffGenre, BuffImage, BuffMetaData};
use crate::buffs::buff_name::BuffName;
use crate::buffs::{Buff, BuffConfig};
use crate::character::characters::cryo::odette::ODETTE_SKILL;
use crate::character::CharacterName;
use crate::common::i18n::locale;
use crate::common::item_config_type::{ItemConfig, ItemConfigType};

pub struct BuffOdetteSupport {
    pub atk: f64,
    pub radiance_mode: usize,
    pub marvelous_splendor_stacks: usize,
    pub constellation: usize,
    pub burst_level: usize,
    pub snow_swan_dream: bool,
    pub solo_dance_double: bool,
}

impl<A: Attribute> Buff<A> for BuffOdetteSupport {
    fn change_attribute(&self, attribute: &mut A) {
        let base_bonus = (self.atk / 100.0 * 0.007).min(0.14);
        match self.radiance_mode {
            1 => attribute.set_value_by(
                AttributeName::EnhanceStellarConductBase,
                "BUFF: 奥黛塔「星耀祝礼·银晓之舞」",
                base_bonus,
            ),
            2 => attribute.set_value_by(
                AttributeName::EnhanceStellarSwirlBase,
                "BUFF: 奥黛塔「星耀祝礼·银晓之舞」",
                base_bonus,
            ),
            _ => {}
        }

        let max_stacks = if self.constellation >= 1 { 6 } else { 4 };
        let stacks = self.marvelous_splendor_stacks.min(max_stacks);
        if stacks > 0 {
            attribute.set_value_by(
                AttributeName::EnhanceStellarGlimmerReaction,
                "BUFF: 奥黛塔「华彩」",
                0.15 * stacks as f64,
            );
            if self.constellation >= 2 {
                attribute.add_atk_percentage("BUFF: 奥黛塔二命「华彩」", 0.07 * stacks as f64);
            }
            if self.constellation >= 6 {
                attribute.set_value_by(
                    AttributeName::ElevateStellarGlimmerReaction,
                    "BUFF: 奥黛塔六命「华彩」",
                    0.25,
                );
            }
        }

        // 四命仅将雪鹄之梦数值的50%赋予其他角色。
        if self.constellation >= 4 && self.snow_swan_dream {
            let level = self.burst_level.clamp(1, 15) - 1;
            attribute.set_value_by(
                AttributeName::EnhanceStellarGlimmerReaction,
                "BUFF: 奥黛塔四命「雪鹄之梦」",
                ODETTE_SKILL.snow_swan_dream_bonus[level] * 0.5,
            );
        }

        if self.constellation >= 2 && self.solo_dance_double {
            match self.radiance_mode {
                1 => {
                    attribute.set_value_by(AttributeName::ResMinusCryo, "BUFF: 奥黛塔二命「独舞倒影」", 0.20);
                    attribute.set_value_by(AttributeName::ResMinusElectro, "BUFF: 奥黛塔二命「独舞倒影」", 0.20);
                }
                2 => {
                    attribute.set_value_by(AttributeName::ResMinusCryo, "BUFF: 奥黛塔二命「独舞倒影」", 0.20);
                    attribute.set_value_by(AttributeName::ResMinusAnemo, "BUFF: 奥黛塔二命「独舞倒影」", 0.20);
                }
                _ => {}
            }
        }
    }
}

impl BuffMeta for BuffOdetteSupport {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::OdetteSupport,
        name_locale: locale!(zh_cn: "奥黛塔-星烁支援", en: "Odette - Stellar Glimmer Support"),
        image: BuffImage::Avatar(CharacterName::Odette),
        genre: BuffGenre::Character,
        description: Some(locale!(
            zh_cn: "配置奥黛塔的辉映、华彩、雪鹄之梦与命座效果。可提供对应星烁反应基础伤害提升、华彩增伤/攻击力、二命减抗、四命队友雪鹄之梦增伤及六命擢升。",
            en: "Configures Odette's Radiance, Marvelous Splendor, Snow Swan's Dream, and Constellation effects for party members."
        )),
        from: BuffFrom::Character(CharacterName::Odette),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "atk",
            title: locale!(zh_cn: "奥黛塔攻击力", en: "Odette's ATK"),
            config: ItemConfigType::Float { min: 0.0, max: 5000.0, default: 2000.0 },
        },
        ItemConfig {
            name: "radiance_mode",
            title: locale!(zh_cn: "辉映状态", en: "Radiance State"),
            config: ItemConfigType::Option { options: "无,星超导,星扩散", default: 1 },
        },
        ItemConfig {
            name: "marvelous_splendor_stacks",
            title: locale!(zh_cn: "队友华彩层数", en: "Ally Marvelous Splendor Stacks"),
            config: ItemConfigType::Int { min: 0, max: 6, default: 4 },
        },
        ItemConfig {
            name: "constellation",
            title: locale!(zh_cn: "奥黛塔命座", en: "Odette's Constellation"),
            config: ItemConfigType::Int { min: 0, max: 6, default: 0 },
        },
        ItemConfig {
            name: "burst_level",
            title: locale!(zh_cn: "元素爆发等级", en: "Elemental Burst Level"),
            config: ItemConfigType::Int { min: 1, max: 15, default: 10 },
        },
        ItemConfig {
            name: "snow_swan_dream",
            title: locale!(zh_cn: "四命：雪鹄之梦赋予队友", en: "C4: Snow Swan's Dream Granted to Allies"),
            config: ItemConfigType::Bool { default: true },
        },
        ItemConfig {
            name: "solo_dance_double",
            title: locale!(zh_cn: "独舞倒影在场", en: "Solo Dance Double on Field"),
            config: ItemConfigType::Bool { default: true },
        },
    ]);

    fn create<A: Attribute>(b: &BuffConfig) -> Box<dyn Buff<A>> {
        let (atk, radiance_mode, marvelous_splendor_stacks, constellation, burst_level, snow_swan_dream, solo_dance_double) = match *b {
            BuffConfig::OdetteSupport {
                atk,
                radiance_mode,
                marvelous_splendor_stacks,
                constellation,
                burst_level,
                snow_swan_dream,
                solo_dance_double,
            } => (atk, radiance_mode, marvelous_splendor_stacks, constellation, burst_level, snow_swan_dream, solo_dance_double),
            _ => (2000.0, 1, 4, 0, 10, true, true),
        };
        Box::new(BuffOdetteSupport {
            atk,
            radiance_mode: radiance_mode.min(2),
            marvelous_splendor_stacks,
            constellation,
            burst_level,
            snow_swan_dream,
            solo_dance_double,
        })
    }
}
