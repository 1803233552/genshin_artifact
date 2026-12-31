use crate::attribute::{Attribute, AttributeName};
use crate::buffs::{Buff, BuffConfig};
use crate::buffs::buff::BuffMeta;
use crate::buffs::buff_meta::{BuffFrom, BuffGenre, BuffImage, BuffMetaData};
use crate::buffs::buff_name::BuffName;
use crate::character::CharacterName;
use crate::character::characters::geo::illuga::ILLUGA_SKILL;
use crate::common::i18n::locale;
use crate::common::item_config_type::{ItemConfig, ItemConfigType};

pub struct BuffIllugaP2 {
    pub is_c6: bool,
    pub full_moon: bool,
}

impl<A: Attribute> Buff<A> for BuffIllugaP2 {
    fn change_attribute(&self, attribute: &mut A) {
        let cr = if self.is_c6 { 0.10 } else { 0.05 };
        let cd = if self.is_c6 { 0.30 } else { 0.10 };
        attribute.set_value_by(AttributeName::CriticalGeo, "叶洛亚-「铸灯者的盟约」", cr);
        attribute.set_value_by(AttributeName::CriticalDamageGeo, "叶洛亚-「铸灯者的盟约」", cd);

        if self.full_moon {
            let em = if self.is_c6 { 80.0 } else { 50.0 };
            attribute.set_value_by(AttributeName::ElementalMastery, "叶洛亚-「铸灯者的盟约」(满辉)", em);
        }
    }
}

impl BuffMeta for BuffIllugaP2 {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::IllugaP2,
        name_locale: locale!(
            zh_cn: "叶洛亚-「铸灯者的盟约」",
            en: "Illuga-「The Lightbringer's Covenant」"
        ),
        image: BuffImage::Avatar(CharacterName::Illuga),
        genre: BuffGenre::Character,
        description: Some(locale!(
            zh_cn: "释放战技或爆发后，队伍中附近的其他角色岩元素伤害暴击率提升5%，暴击伤害提升10%。六命强化为10%/30%。满辉状态下元素精通提升50点（六命80点）。",
            en: "After using Skill or Burst, increases Geo CRIT Rate by 5% and CRIT DMG by 10% for other nearby party members. C6 increases to 10%/30%. Under Full Moon, increases EM by 50 (80 at C6)."
        )),
        from: BuffFrom::Character(CharacterName::Illuga),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "is_c6",
            title: locale!(zh_cn: "六命", en: "C6"),
            config: ItemConfigType::Bool { default: false }
        },
        ItemConfig {
            name: "full_moon",
            title: locale!(zh_cn: "月兆·满辉", en: "Full Moon"),
            config: ItemConfigType::Bool { default: false }
        }
    ]);

    fn create<A: Attribute>(b: &BuffConfig) -> Box<dyn Buff<A>> {
        let (is_c6, full_moon) = match *b {
            BuffConfig::IllugaP2 { is_c6, full_moon } => (is_c6, full_moon),
            _ => (false, false)
        };
        Box::new(BuffIllugaP2 { is_c6, full_moon })
    }
}

pub struct BuffIllugaQ {
    pub em: f64,
    pub skill_level: usize,
    pub team_hydro_geo_count: usize,
}

impl<A: Attribute> Buff<A> for BuffIllugaQ {
    fn change_attribute(&self, attribute: &mut A) {
        let skill_level = self.skill_level.clamp(1, 15);
        let ratio_geo = ILLUGA_SKILL.q_geo_bonus_em[skill_level - 1];
        let ratio_moon = ILLUGA_SKILL.q_moon_bonus_em[skill_level - 1];

        let (p3_geo, p3_moon) = match self.team_hydro_geo_count {
            1 => (0.07, 0.48),
            2 => (0.14, 0.96),
            3 => (0.24, 1.60),
            _ => (0.0, 0.0),
        };

        let bonus_geo = self.em * (ratio_geo + p3_geo);
        let bonus_moon = self.em * (ratio_moon + p3_moon);

        attribute.set_value_by(AttributeName::ExtraDmgGeo, "叶洛亚-「魇夜的莺歌」", bonus_geo);
        attribute.set_value_by(AttributeName::MoonCrystallizeExtraFixedDmg, "叶洛亚-「魇夜的莺歌」(月结晶)", bonus_moon);
    }
}

impl BuffMeta for BuffIllugaQ {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::IllugaQ,
        name_locale: locale!(
            zh_cn: "叶洛亚-「魇夜的莺歌」",
            en: "Illuga-「Nightingale's Chant」"
        ),
        image: BuffImage::Avatar(CharacterName::Illuga),
        genre: BuffGenre::Character,
        description: Some(locale!(
            zh_cn: "基于叶洛亚的元素精通，提升队伍中角色的岩元素伤害与月结晶反应伤害。",
            en: "Based on Illuga's EM, increases Geo DMG and Moon Crystallization DMG for party members."
        )),
        from: BuffFrom::Character(CharacterName::Illuga),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "em",
            title: locale!(zh_cn: "叶洛亚的元素精通", en: "Illuga's EM"),
            config: ItemConfigType::Float { default: 2000.0, min: 0.0, max: 20000.0 }
        },
        ItemConfig {
            name: "skill_level",
            title: locale!(zh_cn: "技能等级", en: "Skill Level"),
            config: ItemConfigType::Int { default: 10, min: 1, max: 15 }
        },
        ItemConfig {
            name: "team_hydro_geo_count",
            title: locale!(zh_cn: "队伍中水/岩角色的数量", en: "Hydro/Geo Count"),
            config: ItemConfigType::Int { default: 1, min: 0, max: 3 }
        }
    ]);

    fn create<A: Attribute>(b: &BuffConfig) -> Box<dyn Buff<A>> {
        let (em, skill_level, team_hydro_geo_count) = match *b {
            BuffConfig::IllugaQ { em, skill_level, team_hydro_geo_count } => (em, skill_level, team_hydro_geo_count),
            _ => (0.0, 10, 0)
        };
        Box::new(BuffIllugaQ { em, skill_level, team_hydro_geo_count })
    }
}

pub struct BuffIllugaC4;

impl<A: Attribute> Buff<A> for BuffIllugaC4 {
    fn change_attribute(&self, attribute: &mut A) {
        attribute.set_value_by(AttributeName::DEFFixed, "叶洛亚-「逐日之狼」", 200.0);
    }
}

impl BuffMeta for BuffIllugaC4 {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::IllugaC4,
        name_locale: locale!(
            zh_cn: "叶洛亚-「逐日之狼」",
            en: "Illuga-「Wolf that Chases the Sun」"
        ),
        image: BuffImage::Avatar(CharacterName::Illuga),
        genre: BuffGenre::Character,
        description: Some(locale!(
            zh_cn: "处于「魇夜的莺歌」影响下时，当前场上角色防御力提升200点。",
            en: "When under Nightingale's Chant, increases the current active character's DEF by 200."
        )),
        from: BuffFrom::Character(CharacterName::Illuga),
    };

    fn create<A: Attribute>(_b: &BuffConfig) -> Box<dyn Buff<A>> {
        Box::new(BuffIllugaC4)
    }
}
