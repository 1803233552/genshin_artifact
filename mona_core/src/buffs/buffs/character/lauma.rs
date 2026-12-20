use crate::attribute::{Attribute, AttributeName, AttributeCommon};
use crate::buffs::{Buff, BuffConfig};
use crate::buffs::buff::BuffMeta;
use crate::buffs::buff_meta::{BuffFrom, BuffGenre, BuffImage, BuffMetaData};
use crate::buffs::buff_name::BuffName;
use crate::character::CharacterName;
use crate::common::item_config_type::{ItemConfig, ItemConfigType};
use crate::enemies::Enemy;

pub struct BuffLaumaTalent2 {
    /// mode: 0 = disabled, 1 = 初辉, 2 = 满辉
    pub mode: usize,
}

pub struct BuffLaumaSkillResMinus {
    /// p: fraction to reduce enemy Dendro/Hydro RES (e.g. 0.1 = -10%)
    pub p: f64,
}

impl<A: Attribute> Buff<A> for BuffLaumaSkillResMinus {
    fn change_attribute(&self, attribute: &mut A) {
        // Apply RES minus to Dendro and Hydro on the enemy side
        attribute.set_value_by(AttributeName::ResMinusDendro, "霜林圣域(被动)", self.p);
        attribute.set_value_by(AttributeName::ResMinusHydro, "霜林圣域(被动)", self.p);
    }
}

impl BuffMeta for BuffLaumaSkillResMinus {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::LaumaSkillResMinus,
        name_locale: crate::common::i18n::locale!(
            zh_cn: "菈乌玛-霜林圣域抗性降低",
            en: "Lauma- Frostgrove Sanctuary Res Minus",
        ),
        image: BuffImage::Avatar(CharacterName::Lauma),
        genre: BuffGenre::Character,
        description: Some(crate::common::i18n::locale!(
            zh_cn: "当菈乌玛的元素战技或霜林圣域攻击命中敌人时，该敌人的草元素抗性和水元素抗性降低。",
            en: "When Lauma's Elemental Skill or Frostgrove Sanctuary hits an enemy, reduce that enemy's Dendro and Hydro RES.",
        )),
        from: BuffFrom::Character(CharacterName::Lauma),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "skill_level",
            title: crate::common::i18n::locale!(
                zh_cn: "元素战技等级",
                en: "Elemental Skill Level",
            ),
            config: ItemConfigType::Int { min: 1, max: 15, default: 10 },
        }
    ]);

    fn create<A: Attribute>(b: &BuffConfig) -> Box<dyn Buff<A>> {
        // derive p from Lauma skill table
        let skill_level = match *b {
            BuffConfig::LaumaSkillResMinus { skill_level } => skill_level,
            _ => 10_usize
        };
    // skill_level is 1..15, internal index 0..14
    let idx = (skill_level - 1).min(14);
    // skill_res_minus table (E skill: 2.5% ~ 40%)
    let skill_res_minus = [0.025, 0.05, 0.075, 0.10, 0.125, 0.15, 0.175, 0.20, 0.225, 0.25, 0.28, 0.31, 0.34, 0.37, 0.40];
    let p = skill_res_minus[idx];

        Box::new(BuffLaumaSkillResMinus { p })
    }
}

impl<A: Attribute> Buff<A> for BuffLaumaTalent2 {
    fn change_attribute(&self, attribute: &mut A) {
        match self.mode {
            1 => {
                // 月兆·初辉：队伍中附近的所有角色触发的绽放/超绽放/烈绽放可造成暴击
                // 暴击率固定为15%，暴击伤害固定为100%
                attribute.set_value_by(AttributeName::CriticalBloom, "菈乌玛-奉向霜夜的明光·初辉", 0.15);
                attribute.set_value_by(AttributeName::CriticalDamageBloom, "菈乌玛-奉向霜夜的明光·初辉", 1.00);
            }
            2 => {
                // 月兆·满辉：队伍中附近的所有角色造成的月绽放反应伤害，暴击率提升10%，暴击伤害提升20%
                attribute.set_value_by(AttributeName::CriticalMoonbloom, "菈乌玛-奉向霜夜的明光·满辉", 0.10);
                attribute.set_value_by(AttributeName::CriticalDamageMoonbloom, "菈乌玛-奉向霜夜的明光·满辉", 0.20);
            }
            _ => {}
        }
    }
}

impl BuffMeta for BuffLaumaTalent2 {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::LaumaTalent2,
        name_locale: crate::common::i18n::locale!(
            zh_cn: "菈乌玛-「奉向霜夜的明光」",
            en: "Lauma-「Light for the Frosty Night」",
        ),
        image: BuffImage::Avatar(CharacterName::Lauma),
        genre: BuffGenre::Character,
        description: Some(crate::common::i18n::locale!(
            zh_cn: "菈乌玛天赋2：奉向霜夜的明光\n\n月兆·初辉：队伍中附近的所有角色触发的绽放、超绽放、烈绽放反应造成的伤害能够造成暴击，暴击率固定为15%，暴击伤害固定为100%。该效果提供的暴击率可以与使对应元素反应能够造成暴击的同类效果提供的暴击率叠加。\n\n月兆·满辉：队伍中附近的所有角色造成的月绽放反应伤害，暴击率提升10%，暴击伤害提升20%。",
            en: "Lauma Talent 2: Light for the Frosty Night\n\nFirst Radiance (初辉): Nearby party members' Bloom/Hyperbloom/Burgeon reactions can CRIT with fixed CRIT Rate 15% and CRIT DMG 100%. This crit rate can stack with other effects that enable reaction CRIT.\n\nFull Radiance (满辉): Nearby party members' Moonbloom reaction DMG has CRIT Rate +10% and CRIT DMG +20%.",
        )),
        from: BuffFrom::Character(CharacterName::Lauma),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "mode",
            title: crate::common::i18n::locale!(
                zh_cn: "月兆等级",
                en: "Moon Radiance Mode",
            ),
            // 0 = 关闭, 1 = 初辉, 2 = 满辉 (默认 2 保持向后兼容)
            config: ItemConfigType::Option { options: "关闭,初辉,满辉", default: 2 },
        }
    ]);

    fn create<A: Attribute>(b: &BuffConfig) -> Box<dyn Buff<A>> {
        let mode = match *b {
            BuffConfig::LaumaTalent2 { mode } => mode,
            _ => 2_usize  // 默认满辉
        };

        Box::new(BuffLaumaTalent2 {
            mode
        })
    }
}

pub struct BuffLaumaBurst {
    pub em: f64,
    pub skill_level: usize,
    pub constellation: usize,
    pub full_moon: bool,
}

impl<A: Attribute> Buff<A> for BuffLaumaBurst {
    fn change_attribute(&self, attribute: &mut A) {
        // 大招等级对应的倍率数组
        let bloom_ratios = [2.7776, 2.9859, 3.1942, 3.472, 3.6803, 3.8886, 4.1664, 4.4442, 4.7219, 4.9997, 5.2774, 5.5552, 5.9024, 6.2496, 6.5968];
        let moonbloom_ratios = [2.2224, 2.3891, 2.5558, 2.778, 2.9447, 3.1114, 3.3336, 3.5558, 3.7781, 4.0003, 4.2226, 4.4448, 4.7226, 5.0004, 5.2782];
        
        let skill_index = (self.skill_level - 1).min(14);
        let base_bloom_ratio = bloom_ratios[skill_index];
        let base_moonbloom_ratio = moonbloom_ratios[skill_index];
        
        // 二命：苍色祷歌额外提升（也应用于队友）
        let (c2_bloom_extra, c2_moonbloom_extra, c2_moonbloom_dmg_bonus) = if self.constellation >= 2 {
            // C2: 绽放额外 500% EM, 月绽放额外 400% EM, 满辉月绽放 +40%
            (5.0, 4.0, 0.40)
        } else {
            (0.0, 0.0, 0.0)
        };
        
        // 总倍率 = 基础倍率 + 命座额外倍率
        let total_bloom_ratio = base_bloom_ratio + c2_bloom_extra;
        let total_moonbloom_ratio = base_moonbloom_ratio + c2_moonbloom_extra;
        
        // 计算固定伤害加成（基于菈乌玛的EM）
        let bloom_extra = self.em * total_bloom_ratio;
        let moonbloom_extra = self.em * total_moonbloom_ratio;
        
        // 苍色祷歌：为队伍提供固定伤害加成
        // 绽放/超绽放/烈绽放：使用固定伤害加成（进入乘法区之前）
        attribute.set_value_by(AttributeName::BloomExtraDmg, "苍色祷歌", bloom_extra);
        attribute.set_value_by(AttributeName::HyperbloomExtraDmg, "苍色祷歌", bloom_extra);
        attribute.set_value_by(AttributeName::BurgeonExtraDmg, "苍色祷歌", bloom_extra);
        
        // 月绽放：使用固定额外伤害（在额外提升区域，乘法区之外）
        attribute.set_value_by(AttributeName::MoonbloomExtraFixedDmg, "苍色祷歌", moonbloom_extra);
        
        // 二命满辉：月绽放反应增伤40%（仅在月兆·满辉状态下生效）
        if self.full_moon && c2_moonbloom_dmg_bonus > 0.0 {
            attribute.set_value_by(AttributeName::EnhanceMoonbloom, "苍色祷歌·满辉", c2_moonbloom_dmg_bonus);
        }
    }
}

impl BuffMeta for BuffLaumaBurst {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::LaumaBurst,
        name_locale: crate::common::i18n::locale!(
            zh_cn: "菈乌玛-「苍色祷歌」",
            en: "Lauma-「Pale Hymn」",
        ),
        image: BuffImage::Avatar(CharacterName::Lauma),
        genre: BuffGenre::Character,
        description: Some(crate::common::i18n::locale!(
            zh_cn: "菈乌玛元素爆发：苍色祷歌<br>队伍中附近的角色造成绽放、超绽放、烈绽放、月绽放反应伤害时，提升造成的伤害，提升值基于菈乌玛的元素精通。<br><br>提升效果（10级）：<br>· 绽放/超绽放/烈绽放：EM × 499.97%<br>· 月绽放：EM × 400.03%<br><br>二命额外提升：<br>· 绽放/超绽放/烈绽放：额外 EM × 500%<br>· 月绽放：额外 EM × 400%，满辉月绽放伤害 +40%",
            en: "Lauma Elemental Burst: Pale Hymn<br>When nearby party members deal Bloom, Hyperbloom, Burgeon, or Moonbloom reaction DMG, increases the DMG dealt based on Lauma's Elemental Mastery.<br><br>Bonus (Lv.10):<br>· Bloom/Hyperbloom/Burgeon: EM × 499.97%<br>· Moonbloom: EM × 400.03%<br><br>C2 Extra Bonus:<br>· Bloom/Hyperbloom/Burgeon: Extra EM × 500%<br>· Moonbloom: Extra EM × 400%, Full Radiance Moonbloom DMG +40%",
        )),
        from: BuffFrom::Character(CharacterName::Lauma),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "em",
            title: crate::common::i18n::locale!(
                zh_cn: "菈乌玛元素精通",
                en: "Lauma's Elemental Mastery",
            ),
            config: ItemConfigType::Float { min: 0.0, max: 20000.0, default: 800.0 },
        },
        ItemConfig {
            name: "skill_level",
            title: crate::common::i18n::locale!(
                zh_cn: "元素爆发等级",
                en: "Elemental Burst Level",
            ),
            config: ItemConfigType::Int { min: 1, max: 15, default: 10 },
        },
        ItemConfig {
            name: "constellation",
            title: crate::common::i18n::locale!(
                zh_cn: "命座数",
                en: "Constellation",
            ),
            config: ItemConfigType::Int { min: 0, max: 2, default: 0 },
        },
        ItemConfig {
            name: "full_moon",
            title: crate::common::i18n::locale!(
                zh_cn: "月兆·满辉",
                en: "Moonsign: Ascendant Gleam",
            ),
            config: ItemConfigType::Bool { default: true },
        }
    ]);

    fn create<A: Attribute>(b: &BuffConfig) -> Box<dyn Buff<A>> {
        let (em, skill_level, constellation, full_moon) = match *b {
            BuffConfig::LaumaBurst { em, skill_level, constellation, full_moon } => (em, skill_level, constellation, full_moon),
            _ => (800.0, 10, 0, true)
        };

        Box::new(BuffLaumaBurst {
            em,
            skill_level,
            constellation,
            full_moon
        })
    }
}

pub struct BuffLaumaTalent1 {
    pub em: f64,
}

impl<A: Attribute> Buff<A> for BuffLaumaTalent1 {
    fn change_attribute(&self, attribute: &mut A) {
        // 月兆祝赐·千籁恩宠
        // 队伍中的角色触发绽放反应时，将转为触发月绽放反应
        // 每点元素精通提升0.0175%月绽放基础伤害，至多14%
        let bonus = (self.em * 0.000175).min(0.14);
        attribute.set_value_by(AttributeName::EnhanceMoonbloomBase, "月兆祝赐·千籁恩宠", bonus);
    }
}

impl BuffMeta for BuffLaumaTalent1 {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::LaumaTalent1,
        name_locale: crate::common::i18n::locale!(
            zh_cn: "菈乌玛-「月兆祝赐·千籁恩宠」",
            en: "Lauma-「Moonlit Blessing: Myriad Graces」",
        ),
        image: BuffImage::Avatar(CharacterName::Lauma),
        genre: BuffGenre::Character,
        description: Some(crate::common::i18n::locale!(
            zh_cn: "菈乌玛天赋1：月兆祝赐·千籁恩宠<br>队伍中的角色触发绽放反应时，将转为触发月绽放反应，且基于菈乌玛的元素精通，提升队伍中角色造成的月绽放反应的基础伤害：每点元素精通都将提升0.0175%月绽放反应的基础伤害，至多通过这种方式提升14%伤害。<br><br>提升效果：min(EM × 0.0175%, 14%)",
            en: "Lauma Talent 1: Moonlit Blessing: Myriad Graces<br>When characters in the party trigger Bloom reactions, these will instead trigger Moonbloom reactions. Based on Lauma's Elemental Mastery, increases the base DMG of Moonbloom reactions dealt by party members: each point of Elemental Mastery increases Moonbloom base DMG by 0.0175%, up to a maximum of 14%.<br><br>Bonus: min(EM × 0.0175%, 14%)",
        )),
        from: BuffFrom::Character(CharacterName::Lauma),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "em",
            title: crate::common::i18n::locale!(
                zh_cn: "菈乌玛元素精通",
                en: "Lauma's Elemental Mastery",
            ),
            config: ItemConfigType::Float { min: 0.0, max: 800.0, default: 800.0 },
        }
    ]);

    fn create<A: Attribute>(b: &BuffConfig) -> Box<dyn Buff<A>> {
        let em = match *b {
            BuffConfig::LaumaTalent1 { em } => em,
            _ => 800.0
        };

        Box::new(BuffLaumaTalent1 {
            em
        })
    }
}

pub struct BuffLaumaC6;

impl<A: Attribute> Buff<A> for BuffLaumaC6 {
    fn change_attribute(&self, attribute: &mut A) {
        // 六命满辉：队伍中附近的所有角色造成的月绽放反应伤害擢升25%
        attribute.set_value_by(AttributeName::ElevateMoonbloom, "我愿将这血与泪奉予月明·满辉", 0.25);
    }
}

impl BuffMeta for BuffLaumaC6 {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::LaumaC6,
        name_locale: crate::common::i18n::locale!(
            zh_cn: "菈乌玛-「我愿将这血与泪奉予月明」",
            en: "Lauma - I Offer Blood and Tears to the Moonlight",
        ),
        image: BuffImage::Avatar(CharacterName::Lauma),
        genre: BuffGenre::Character,
        description: Some(crate::common::i18n::locale!(
            zh_cn: "菈乌玛六命：我愿将这血与泪奉予月明\n\n月兆·满辉：队伍中附近的所有角色造成的月绽放反应伤害擢升25%。",
            en: "Lauma C6: I Offer Blood and Tears to the Moonlight\n\nFull Moon Radiance: Nearby party members' Moonbloom reaction DMG elevation +25%.\n\nNote: C6 includes other effects (Frostgrove Sanctuary deals Moonbloom DMG, Normal Attack converts to Moonbloom DMG), but those are implemented by the character itself. This buff only provides the elevation bonus during Full Radiance.",
        )),
        from: BuffFrom::Character(CharacterName::Lauma),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = None;

    fn create<A: Attribute>(_b: &crate::buffs::BuffConfig) -> Box<dyn Buff<A>> {
        Box::new(BuffLaumaC6)
    }
}
