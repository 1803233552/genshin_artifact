use crate::attribute::{Attribute, AttributeCommon, AttributeName};
use crate::buffs::{Buff, BuffConfig};
use crate::buffs::buff::BuffMeta;
use crate::buffs::buff_meta::{BuffFrom, BuffGenre, BuffImage, BuffMetaData};
use crate::buffs::buff_name::BuffName;
use crate::character::CharacterName;
use crate::character::characters::electro::danica::DANICA_SKILL;
use crate::common::i18n::locale;
use crate::common::item_config_type::{ItemConfig, ItemConfigType};

// 固有天赋「古海浪的咏歌」：准雷定锚使附近敌人雷元素抗性降低 15%；
// 辉映·星超导状态下，还会额外降低 15% 雷元素抗性与 30% 冰元素抗性。
pub struct BuffDanicaTalent {
    pub radiance: bool,
}

impl<A: Attribute> Buff<A> for BuffDanicaTalent {
    fn change_attribute(&self, attribute: &mut A) {
        attribute.set_value_by(AttributeName::ResMinusElectro, "BUFF: 达妮卡-「古海浪的咏歌」", 0.15);
        if self.radiance {
            attribute.set_value_by(AttributeName::ResMinusElectro, "BUFF: 达妮卡-「古海浪的咏歌」（辉映）", 0.15);
            attribute.set_value_by(AttributeName::ResMinusCryo, "BUFF: 达妮卡-「古海浪的咏歌」（辉映）", 0.30);
        }
    }
}

impl BuffMeta for BuffDanicaTalent {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::DanicaTalent,
        name_locale: locale!(zh_cn: "达妮卡-「古海浪的咏歌」", en: "Danica - Hymn of Ancient Waves"),
        image: BuffImage::Avatar(CharacterName::Danica),
        genre: BuffGenre::Character,
        description: Some(locale!(
            zh_cn: "准雷定锚使附近敌人的雷元素抗性降低15%；辉映·星超导状态下，还会额外降低15%雷元素抗性与30%冰元素抗性。",
            en: "The Thunder Anchor reduces nearby enemies' Electro RES by 15%; in Radiance: Stellar-Conduct, it additionally reduces Electro RES by 15% and Cryo RES by 30%."
        )),
        from: BuffFrom::Character(CharacterName::Danica),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "radiance",
            title: locale!(zh_cn: "辉映·星超导状态", en: "Radiance: Stellar-Conduct"),
            config: ItemConfigType::Bool { default: true },
        },
    ]);

    fn create<A: Attribute>(config: &BuffConfig) -> Box<dyn Buff<A>> {
        let radiance = match *config {
            BuffConfig::DanicaTalent { radiance } => radiance,
            _ => true,
        };
        Box::new(BuffDanicaTalent { radiance })
    }
}

// 星耀祝礼「星耀祝礼·纤毫不遗」：队伍中的角色触发超导反应时，将转为触发星超导反应；
// 基于达妮卡攻击力，每 100 点攻击力提升队伍星超导反应基础伤害 0.7%，至多 14%。
pub struct BuffDanicaJubilee {
    pub atk: f64,
    pub rate: f64,
}

impl<A: Attribute> Buff<A> for BuffDanicaJubilee {
    fn change_attribute(&self, attribute: &mut A) {
        let bonus = (self.atk / 100.0 * 0.007).min(0.14) * self.rate;
        attribute.set_value_by(AttributeName::EnhanceStellarConductBase, "BUFF: 达妮卡-「星耀祝礼·纤毫不遗」", bonus);
    }
}

impl BuffMeta for BuffDanicaJubilee {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::DanicaJubilee,
        name_locale: locale!(zh_cn: "达妮卡-「星耀祝礼·纤毫不遗」", en: "Danica - Stellar Jubilee: Nothing Overlooked"),
        image: BuffImage::Avatar(CharacterName::Danica),
        genre: BuffGenre::Character,
        description: Some(locale!(
            zh_cn: "队伍中的角色触发超导反应时，将转为触发星超导反应；基于达妮卡的攻击力，每100点攻击力提升队伍星超导反应基础伤害0.7%，至多提升14%。",
            en: "Party members trigger Stellar-Conduct instead of Superconduct. Every 100 ATK of Danica increases party Stellar-Conduct reaction base DMG by 0.7%, up to 14%."
        )),
        from: BuffFrom::Character(CharacterName::Danica),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "atk",
            title: locale!(zh_cn: "达妮卡的攻击力", en: "Danica's ATK"),
            config: ItemConfigType::Float { min: 0.0, max: 5000.0, default: 2000.0 },
        },
        ItemConfig {
            name: "rate",
            title: locale!(zh_cn: "基础伤害提升应用比例", en: "Base DMG Bonus Apply Ratio"),
            config: ItemConfigType::Float { min: 0.0, max: 1.0, default: 1.0 },
        },
    ]);

    fn create<A: Attribute>(config: &BuffConfig) -> Box<dyn Buff<A>> {
        let (atk, rate) = match *config {
            BuffConfig::DanicaJubilee { atk, rate } => (atk, rate),
            _ => (2000.0, 1.0),
        };
        Box::new(BuffDanicaJubilee { atk, rate })
    }
}

// 元素爆发「净世卫仪」：御前护卫形态→队伍攻击力提升（基于达妮卡攻击力，上限随技能等级）；
// 清扫者形态→荡除之志伤害提升。
pub struct BuffDanicaQ {
    pub atk: f64,
    pub burst_level: usize,
    pub c1: bool,
    pub guard_stance: bool,
}

impl<A: Attribute> Buff<A> for BuffDanicaQ {
    fn change_attribute(&self, attribute: &mut A) {
        let idx = self.burst_level.clamp(1, 15) - 1;
        if self.guard_stance {
            let c1_mult = if self.c1 { 2.0 } else { 1.0 };
            let bonus = (self.atk * DANICA_SKILL.burst_atk_ratio[idx] * c1_mult)
                .min(DANICA_SKILL.burst_atk_cap[idx] * c1_mult);
            attribute.set_value_by(AttributeName::ATKFixed, "BUFF: 达妮卡-「净世卫仪」（御前护卫）", bonus);
        } else {
            let c1_mult = if self.c1 { 2.2 } else { 1.0 };
            let sweep = DANICA_SKILL.burst_sweep_bonus[idx] * c1_mult;
            attribute.set_value_by(AttributeName::EnhanceStellarConduct, "BUFF: 达妮卡-「净世卫仪」（清扫者）", sweep);
        }
    }
}

impl BuffMeta for BuffDanicaQ {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::DanicaQ,
        name_locale: locale!(zh_cn: "达妮卡-「净世卫仪」", en: "Danica - Rite to Cleanse the World"),
        image: BuffImage::Avatar(CharacterName::Danica),
        genre: BuffGenre::Character,
        description: Some(locale!(
            zh_cn: "御前护卫形态：队伍中所有角色攻击力提升，提升值基于达妮卡攻击力（5.5%~13%，上限220~520）；清扫者形态：使特殊元素战技荡除之志造成的星超导伤害提升（39.04%~92.72%）。一命使御前护卫强化提升100%、清扫者强化提升120%。",
            en: "Guard stance: all party members gain ATK based on Danica's ATK (5.5%~13%, cap 220~520). Sweeper stance: Scouring Will Stellar-Conduct DMG is increased (39.04%~92.72%). C1 increases the Guard enhancement by 100% and the Sweeper enhancement by 120%."
        )),
        from: BuffFrom::Character(CharacterName::Danica),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "atk",
            title: locale!(zh_cn: "达妮卡的攻击力", en: "Danica's ATK"),
            config: ItemConfigType::Float { min: 0.0, max: 5000.0, default: 2000.0 },
        },
        ItemConfig {
            name: "burst_level",
            title: locale!(zh_cn: "元素爆发技能等级", en: "Elemental Burst Talent Level"),
            config: ItemConfigType::Int { min: 1, max: 15, default: 10 },
        },
        ItemConfig {
            name: "c1",
            title: locale!(zh_cn: "一命效果生效（强化翻倍）", en: "C1 Effect Active (Double Enhancement)"),
            config: ItemConfigType::Bool { default: false },
        },
        ItemConfig {
            name: "guard_stance",
            title: locale!(zh_cn: "御前护卫形态（否则为清扫者）", en: "Guard Stance (Otherwise Sweeper)"),
            config: ItemConfigType::Bool { default: true },
        },
    ]);

    fn create<A: Attribute>(config: &BuffConfig) -> Box<dyn Buff<A>> {
        let (atk, burst_level, c1, guard_stance) = match *config {
            BuffConfig::DanicaQ { atk, burst_level, c1, guard_stance } => (atk, burst_level, c1, guard_stance),
            _ => (2000.0, 10, false, true),
        };
        Box::new(BuffDanicaQ { atk, burst_level, c1, guard_stance })
    }
}

// 二命「炽流砂的静心」：召唤准雷定锚时为队伍中附近所有角色赋予 10 层祝歌：
// 持有者造成星超导反应伤害时消耗 1 层，提升值相当于达妮卡攻击力的 80%；
// 达妮卡在女仆·清扫者形态下造成星超导反应伤害时，可消耗至多 2 层，每层提升值相当于达妮卡攻击力的 500%。
pub struct BuffDanicaC2 {
    pub atk: f64,
    pub sweeper: bool,
    pub stacks: usize,
}

impl<A: Attribute> Buff<A> for BuffDanicaC2 {
    fn change_attribute(&self, attribute: &mut A) {
        if self.stacks == 0 {
            return;
        }
        let rate = if self.sweeper {
            5.0 * self.stacks.min(2) as f64
        } else {
            0.80
        };
        attribute.set_value_by(
            AttributeName::StellarConductExtraFixedDmg,
            "BUFF: 达妮卡二命（祝歌）",
            self.atk * rate,
        );
    }
}

impl BuffMeta for BuffDanicaC2 {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::DanicaC2,
        name_locale: locale!(zh_cn: "达妮卡-二命「炽流砂的静心」", en: "Danica - C2 Quiet Heart of Flowing Sand"),
        image: BuffImage::Avatar(CharacterName::Danica),
        genre: BuffGenre::Character,
        description: Some(locale!(
            zh_cn: "召唤准雷定锚时，为队伍中附近的所有角色赋予10层祝歌：持有该效果的角色造成星超导反应伤害时消耗1层，提升造成的伤害，提升值相当于达妮卡攻击力的80%；达妮卡在女仆·清扫者形态下造成星超导反应伤害时，可以消耗至多2层祝歌，每层提升值相当于达妮卡攻击力的500%。",
            en: "When the Thunder Anchor is summoned, nearby party members gain 10 stacks of Hymn. When a character with Hymn deals Stellar-Conduct reaction DMG, 1 stack is consumed to increase the DMG by 80% of Danica's ATK; in Attendant: Sweeper stance Danica can consume up to 2 stacks, each increasing the DMG by 500% of Danica's ATK."
        )),
        from: BuffFrom::Character(CharacterName::Danica),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "atk",
            title: locale!(zh_cn: "达妮卡的攻击力", en: "Danica's ATK"),
            config: ItemConfigType::Float { min: 0.0, max: 5000.0, default: 2000.0 },
        },
        ItemConfig {
            name: "sweeper",
            title: locale!(zh_cn: "清扫者形态（每层 500%）", en: "Sweeper Stance (500% per stack)"),
            config: ItemConfigType::Bool { default: false },
        },
        ItemConfig {
            name: "stacks",
            title: locale!(zh_cn: "祝歌层数（0-10）", en: "Hymn Stacks (0-10)"),
            config: ItemConfigType::Int { min: 0, max: 10, default: 10 },
        },
    ]);

    fn create<A: Attribute>(config: &BuffConfig) -> Box<dyn Buff<A>> {
        let (atk, sweeper, stacks) = match *config {
            BuffConfig::DanicaC2 { atk, sweeper, stacks } => (atk, sweeper, stacks.min(10)),
            _ => (2000.0, false, 10),
        };
        Box::new(BuffDanicaC2 { atk, sweeper, stacks })
    }
}

// 六命「醒于晨前之星」：准雷定锚存在期间，队伍星超导反应伤害擢升 15%；
// 御前护卫形态：基于达妮卡攻击力，每 1000 点使当前场上角色星超导伤害提升 10%，上限 40%。
pub struct BuffDanicaC6 {
    pub atk: f64,
    pub guard_stance: bool,
}

impl<A: Attribute> Buff<A> for BuffDanicaC6 {
    fn change_attribute(&self, attribute: &mut A) {
        attribute.set_value_by(AttributeName::ElevateStellarConduct, "BUFF: 达妮卡-「醒于晨前之星」（星超导擢升）", 0.15);
        if self.guard_stance {
            let bonus = (self.atk / 1000.0 * 0.10).min(0.40);
            attribute.set_value_by(AttributeName::EnhanceStellarConduct, "BUFF: 达妮卡-「醒于晨前之星」（御前护卫）", bonus);
        }
    }
}

impl BuffMeta for BuffDanicaC6 {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::DanicaC6,
        name_locale: locale!(zh_cn: "达妮卡-「醒于晨前之星」", en: "Danica - The Star That Wakes Ere Dawn Breaks"),
        image: BuffImage::Avatar(CharacterName::Danica),
        genre: BuffGenre::Character,
        description: Some(locale!(
            zh_cn: "准雷定锚存在期间，队伍中附近的角色造成的星超导反应伤害擢升15%；御前护卫形态下，基于达妮卡攻击力，每1000点攻击力使当前场上角色星超导反应伤害提升10%，至多提升40%。",
            en: "While the Thunder Anchor exists, nearby party members' Stellar-Conduct reaction DMG is elevated by 15%. In Guard stance, every 1000 ATK of Danica increases the active character's Stellar-Conduct reaction DMG by 10%, up to 40%."
        )),
        from: BuffFrom::Character(CharacterName::Danica),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "atk",
            title: locale!(zh_cn: "达妮卡的攻击力", en: "Danica's ATK"),
            config: ItemConfigType::Float { min: 0.0, max: 5000.0, default: 2000.0 },
        },
        ItemConfig {
            name: "guard_stance",
            title: locale!(zh_cn: "御前护卫形态", en: "Guard Stance"),
            config: ItemConfigType::Bool { default: true },
        },
    ]);

    fn create<A: Attribute>(config: &BuffConfig) -> Box<dyn Buff<A>> {
        let (atk, guard_stance) = match *config {
            BuffConfig::DanicaC6 { atk, guard_stance } => (atk, guard_stance),
            _ => (2000.0, true),
        };
        Box::new(BuffDanicaC6 { atk, guard_stance })
    }
}
