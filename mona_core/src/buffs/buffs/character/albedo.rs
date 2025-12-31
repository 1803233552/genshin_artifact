use crate::attribute::{Attribute, AttributeName};
use crate::attribute::attribute::AttributeCommon;
use crate::buffs::{Buff, BuffConfig};
use crate::buffs::buff::BuffMeta;
use crate::buffs::buff_meta::{BuffFrom, BuffGenre, BuffImage, BuffMetaData};
use crate::buffs::buff_name::BuffName;
use crate::common::item_config_type::{ItemConfig, ItemConfigType};
use crate::character::CharacterName;
use crate::enemies::Enemy;

pub struct BuffAlbedoTalent2;

impl<A: Attribute> Buff<A> for BuffAlbedoTalent2 {
    fn change_attribute(&self, attribute: &mut A) {
        attribute.set_value_by(AttributeName::ElementalMastery, "BUFF: 阿贝多天赋「瓶中人的天慧」", 125.0);
    }
}

impl BuffMeta for BuffAlbedoTalent2 {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::AlbedoTalent2,
        name_locale: crate::common::i18n::locale!(
            zh_cn: "阿贝多-「瓶中人的天慧」",
            en: "Albedo-「Homuncular Nature」",
        ),
        image: BuffImage::Avatar(CharacterName::Albedo),
        genre: BuffGenre::Character,
        description: Some(crate::common::i18n::locale!(
            zh_cn: "阿贝多天赋2：释放诞生式·大地之潮时,使附近的队伍中角色的元素精通提高125点，持续10秒",
            en: "Albedo Talent2: Using Rite of Progeniture: Tectonic Tide increases the Elemental Mastery of nearby party members by 125 for 10s.",
        )),
        from: BuffFrom::Character(CharacterName::Albedo),
    };

    fn create<A: Attribute>(_b: &BuffConfig) -> Box<dyn Buff<A>> {
        Box::new(BuffAlbedoTalent2)
    }
}

pub struct BuffAlbedoC4 {
    pub rate_plunging: f64,
    pub rate_impact: f64,
}

impl<A: Attribute> Buff<A> for BuffAlbedoC4 {
    fn change_attribute(&self, attribute: &mut A) {
        // 原本作用于下落攻击的 30%（按滑条A缩放）
        attribute.set_value_by(AttributeName::BonusPlungingAttack, "BUFF：阿贝多命座「神性之陨」", 0.3 * self.rate_plunging);
        // 坠地冲击也复用同一属性（按滑条B缩放），使用不同 key 以便累加
        attribute.set_value_by(AttributeName::BonusPlungingAttack, "BUFF：阿贝多命座「神性之陨」-坠地冲击", 0.3 * self.rate_impact);
    }
}

impl BuffMeta for BuffAlbedoC4 {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::AlbedoC4,
        name_locale: crate::common::i18n::locale!(
            zh_cn: "阿贝多-「神性之陨」",
            en: "Albedo-「Descent of Divinity」",
        ),
        image: BuffImage::Avatar(CharacterName::Albedo),
        genre: BuffGenre::Character,
        description: Some(crate::common::i18n::locale!(
            zh_cn: "阿贝多命座4：处于阳华的领域中的队伍中当前场上角色，造成的下落攻击伤害提高30%。<br>此外，队伍中附近的当前场上角色在瑰银附近跳跃时，将会摧毁瑰银，大幅提升本次跳跃的高度，并在接下来的3秒内，使该角色的下落攻击坠地冲击造成的伤害提升30%。该效果将在下落攻击坠地冲击造成伤害后的0.1秒后解除。<br>",
            en: "Albedo C4: Active party members within the Solar Isotoma field have their Plunging Attack DMG increased by 30%.\nAdditionally, when a nearby active party member jumps near a Fumo, the Fumo is destroyed and the jump's height is greatly increased; for the next 3s the landing shockwave of that Plunging Attack will deal 30% increased DMG. This effect ends 0.1s after the landing shockwave deals damage.",
        )),
        from: BuffFrom::Character(CharacterName::Albedo),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "rate_plunging",
            title: crate::common::i18n::locale!(zh_cn: "下落应用比例", en: "Plunging Apply Ratio"),
            config: ItemConfigType::Float { min: 0.0, max: 1.0, default: 1.0 }
        },
        ItemConfig {
            name: "rate_impact",
            title: crate::common::i18n::locale!(zh_cn: "坠地冲击应用比例", en: "Plunging Impact Apply Ratio"),
            config: ItemConfigType::Float { min: 0.0, max: 1.0, default: 0.0 }
        }
    ]);

    fn create<A: Attribute>(b: &BuffConfig) -> Box<dyn Buff<A>> {
        match *b {
            BuffConfig::AlbedoC4 { rate_plunging, rate_impact } => Box::new(BuffAlbedoC4 { rate_plunging, rate_impact }),
            _ => Box::new(BuffAlbedoC4 { rate_plunging: 1.0, rate_impact: 1.0 })
        }
    }
}

pub struct BuffAlbedoC6;

impl<A: Attribute> Buff<A> for BuffAlbedoC6 {
    fn change_attribute(&self, attribute: &mut A) {
        attribute.set_value_by(AttributeName::BonusBase, "BUFF：阿贝多命座「无垢之土」", 0.17);
    }
}

impl BuffMeta for BuffAlbedoC6 {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::AlbedoC6,
        name_locale: crate::common::i18n::locale!(
            zh_cn: "阿贝多-「无垢之土」",
            en: "Albedo-「Dust of Purification」",
        ),
        image: BuffImage::Avatar(CharacterName::Albedo),
        genre: BuffGenre::Character,
        description: Some(crate::common::i18n::locale!(
            zh_cn: "阿贝多命座6：处在阳华的领域中的队伍中当前场上角色，若处于结晶反应产生的护盾庇护下，造成的伤害提高17%。",
            en: "Albedo C6: Active party members within the Solar Isotoma field who are protected by a shield created by Crystallize have their DMG increased by 17%.",
        )),
        from: BuffFrom::Character(CharacterName::Albedo),
    };

    fn create<A: Attribute>(_b: &BuffConfig) -> Box<dyn Buff<A>> {
        Box::new(BuffAlbedoC6)
    }
}

pub struct BuffAlbedoWitchEve {
    pub isotoma_team_rate: f64,
    pub fumo_team_rate: f64,
    pub def: f64,
}

impl<A: Attribute> Buff<A> for BuffAlbedoWitchEve {
    fn change_attribute(&self, attribute: &mut A) {
        // 阳华：每1000点防御提高4%，最多12%，再乘以 isotoma_team_rate
        if self.isotoma_team_rate > 0.0 {
            let isotoma_rate = self.isotoma_team_rate;
            if self.def > 0.0 {
                let mut v = self.def / 1000.0 * 0.04;
                if v > 0.12 { v = 0.12; }
                v *= isotoma_rate;
                attribute.set_value_by(AttributeName::BonusNormalAttack, "阿贝多-魔女的前夜礼·白芒之书-阳华-普攻", v);
                attribute.set_value_by(AttributeName::BonusChargedAttack, "阿贝多-魔女的前夜礼·白芒之书-阳华-重击", v);
                attribute.set_value_by(AttributeName::BonusPlungingAttack, "阿贝多-魔女的前夜礼·白芒之书-阳华-下落攻击", v);
                attribute.set_value_by(AttributeName::BonusElementalSkill, "阿贝多-魔女的前夜礼·白芒之书-阳华-元素战技", v);
                attribute.set_value_by(AttributeName::BonusElementalBurst, "阿贝多-魔女的前夜礼·白芒之书-阳华-元素爆发", v);
            } else {
                let fwd = Box::new(move |def_val: f64, _| {
                    let mut v = def_val / 1000.0 * 0.04;
                    if v > 0.12 { v = 0.12; }
                    v * isotoma_rate
                });
                let bwd = Box::new(move |grad: f64, _x1: f64, _x2: f64| (grad * (1.0/1000.0 * 0.04 * isotoma_rate), 0.0));

                attribute.add_edge1(AttributeName::DEF, AttributeName::BonusNormalAttack, fwd.clone(), bwd.clone(), "阿贝多-魔女的前夜礼·白芒之书-阳华-普攻");
                attribute.add_edge1(AttributeName::DEF, AttributeName::BonusChargedAttack, fwd.clone(), bwd.clone(), "阿贝多-魔女的前夜礼·白芒之书-阳华-重击");
                attribute.add_edge1(AttributeName::DEF, AttributeName::BonusPlungingAttack, fwd.clone(), bwd.clone(), "阿贝多-魔女的前夜礼·白芒之书-阳华-下落攻击");
                attribute.add_edge1(AttributeName::DEF, AttributeName::BonusElementalSkill, fwd.clone(), bwd.clone(), "阿贝多-魔女的前夜礼·白芒之书-阳华-元素战技");
                attribute.add_edge1(AttributeName::DEF, AttributeName::BonusElementalBurst, fwd, bwd, "阿贝多-魔女的前夜礼·白芒之书-阳华-元素爆发");
            }
        }

        // 瑰银：每1000点防御提高10%，最多30%，再乘以 fumo_team_rate
        if self.fumo_team_rate > 0.0 {
            let fumo_rate = self.fumo_team_rate;
            if self.def > 0.0 {
                let mut v = self.def / 1000.0 * 0.10;
                if v > 0.30 { v = 0.30; }
                v *= fumo_rate;
                attribute.set_value_by(AttributeName::BonusNormalAttack, "阿贝多-魔女的前夜礼·白芒之书-瑰银-普攻", v);
                attribute.set_value_by(AttributeName::BonusChargedAttack, "阿贝多-魔女的前夜礼·白芒之书-瑰银-重击", v);
                attribute.set_value_by(AttributeName::BonusPlungingAttack, "阿贝多-魔女的前夜礼·白芒之书-瑰银-下落攻击", v);
                attribute.set_value_by(AttributeName::BonusElementalSkill, "阿贝多-魔女的前夜礼·白芒之书-瑰银-元素战技", v);
                attribute.set_value_by(AttributeName::BonusElementalBurst, "阿贝多-魔女的前夜礼·白芒之书-瑰银-元素爆发", v);
            } else {
                let fwd2 = Box::new(move |def_val: f64, _| {
                    let mut v = def_val / 1000.0 * 0.10;
                    if v > 0.30 { v = 0.30; }
                    v * fumo_rate
                });
                let bwd2 = Box::new(move |grad: f64, _x1: f64, _x2: f64| (grad * (1.0/1000.0 * 0.10 * fumo_rate), 0.0));

                attribute.add_edge1(AttributeName::DEF, AttributeName::BonusNormalAttack, fwd2.clone(), bwd2.clone(), "阿贝多-魔女的前夜礼·白芒之书-瑰银-普攻");
                attribute.add_edge1(AttributeName::DEF, AttributeName::BonusChargedAttack, fwd2.clone(), bwd2.clone(), "阿贝多-魔女的前夜礼·白芒之书-瑰银-重击");
                attribute.add_edge1(AttributeName::DEF, AttributeName::BonusPlungingAttack, fwd2.clone(), bwd2.clone(), "阿贝多-魔女的前夜礼·白芒之书-瑰银-下落攻击");
                attribute.add_edge1(AttributeName::DEF, AttributeName::BonusElementalSkill, fwd2.clone(), bwd2.clone(), "阿贝多-魔女的前夜礼·白芒之书-瑰银-元素战技");
                attribute.add_edge1(AttributeName::DEF, AttributeName::BonusElementalBurst, fwd2, bwd2, "阿贝多-魔女的前夜礼·白芒之书-瑰银-元素爆发");
            }
        }
    }
}

impl BuffMeta for BuffAlbedoWitchEve {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::AlbedoWitchEve,
        name_locale: crate::common::i18n::locale!(
            zh_cn: "阿贝多-「魔女的前夜礼·白芒之书」",
            en: "Albedo - Witch's Eve: White Radiance Book",
        ),
        image: BuffImage::Avatar(CharacterName::Albedo),
        genre: BuffGenre::Character,
        description: Some(crate::common::i18n::locale!(
            zh_cn: "·炼成阳华后的20秒内，基于阿贝多的防御力，提升队伍中附近的角色的普通攻击、重击、下落攻击、元素战技和元素爆发造成的伤害：每1000点防御力都将提升4%伤害，至多通过这种方式提升12%伤害。<br>·炼成瑰银后的20秒内，基于阿贝多的防御力，提升队伍中附近的魔导角色的普通攻击、重击、下落攻击、元素战技和元素爆发造成的伤害：每1000点防御力都将提升10%伤害，至多通过这种方式提升30%伤害。<br>",
            en: "For 20s after Solar Isotoma is created, increases nearby party members' Normal, Charged and Plunging Attack DMG, Elemental Skill DMG and Elemental Burst DMG based on Albedo's DEF: every 1,000 DEF increases DMG by 4%, up to 12%.\nFor 20s after Fumo is created, increases nearby party Magus characters' Normal, Charged and Plunging Attack DMG, Elemental Skill DMG and Elemental Burst DMG based on Albedo's DEF: every 1,000 DEF increases DMG by 10%, up to 30%.",
        )),
        from: BuffFrom::Character(CharacterName::Albedo),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "isotoma_team_rate",
            title: crate::common::i18n::locale!(zh_cn: "炼成阳华 增伤比例", en: "Isotoma Team DEF->DMG Rate"),
            config: ItemConfigType::Float { min: 0.0, max: 1.0, default: 0.0 }
        },
        ItemConfig {
            name: "fumo_team_rate",
            title: crate::common::i18n::locale!(zh_cn: "炼成瑰银 增伤比例", en: "Fumo Team DEF->DMG Rate (Magus)"),
            config: ItemConfigType::Float { min: 0.0, max: 1.0, default: 0.0 }
        },
        ItemConfig {
            name: "def",
            title: crate::common::i18n::locale!(zh_cn: "阿贝多的防御力", en: "Albedo DEF"),
            config: ItemConfigType::Float { min: 0.0, max: 5000.0, default: 3000.0 }
        },
    ]);

    fn create<A: Attribute>(b: &BuffConfig) -> Box<dyn Buff<A>> {
        match *b {
            BuffConfig::AlbedoWitchEve { isotoma_team_rate, fumo_team_rate, def } => Box::new(BuffAlbedoWitchEve { isotoma_team_rate, fumo_team_rate, def }),
            _ => Box::new(BuffAlbedoWitchEve { isotoma_team_rate: 0.0, fumo_team_rate: 0.0, def: 0.0 }),
        }
    }
}
