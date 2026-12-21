use crate::attribute::{Attribute, AttributeCommon, AttributeName};
use crate::buffs::{Buff, BuffConfig};
use crate::buffs::buff::BuffMeta;
use crate::buffs::buff_meta::{BuffFrom, BuffGenre, BuffImage, BuffMetaData};
use crate::buffs::buff_name::BuffName;
use crate::character::CharacterName;
use crate::character::characters::cryo::anastasya::ANASTASYA_SKILL;
use crate::common::i18n::locale;
use crate::common::item_config_type::{ItemConfig, ItemConfigType};

// 固有天赋「煌夜的明威」：施放元素战技后，队伍中所有角色获得持续 20 秒的荣勋：暴击伤害提升 12%。
// 一命：荣勋额外使冰元素角色攻击力提升 15%，其他元素角色元素精通提升 60 点。
// 四命：荣勋的暴击伤害、攻击力与元素精通提升效果改为原本的 130%。
// 封存（元素爆发开关）：
// - 封存自己（慈爱·致新世界）：0命安娜丝塔夏的荣勋均分给 n-1 名队友；1命自身荣勋不消失且均分份 ×300%。
// - 封存队友（荣耀·永夜将明）：0命队友的荣勋归安娜丝塔夏所有；1命队友保留基础荣勋，女皇额外获得一份复制值。
pub struct BuffAnastasyaTalent {
    pub c1: bool,
    pub c4: bool,
    pub cryo_character: bool,
    pub seal_mode: usize,
    pub team_size: usize,
}

impl<A: Attribute> Buff<A> for BuffAnastasyaTalent {
    fn change_attribute(&self, attribute: &mut A) {
        let mult = if self.c4 { 1.3 } else { 1.0 };
        // 0命荣耀模式封存队友：队友的荣勋被安娜丝塔夏取走，队友自身不保留荣勋。
        // 1命荣耀模式封存队友：队友保留基础荣勋（暴伤/冰攻/非冰精通），女皇由自身 Effect 额外获得复制值。
        if self.seal_mode == 2 && !self.c1 {
            return;
        }
        attribute.set_value_by(AttributeName::CriticalDamageBase, "BUFF: 安娜丝塔夏-「煌夜的明威」（荣勋）", 0.12 * mult);
        if self.c1 {
            if self.cryo_character {
                attribute.add_atk_percentage("BUFF: 安娜丝塔夏一命（荣勋·冰元素角色）", 0.15 * mult);
            } else {
                attribute.set_value_by(AttributeName::ElementalMastery, "BUFF: 安娜丝塔夏一命（荣勋·其他元素角色）", 60.0 * mult);
            }
        }
        // 慈爱模式封存自己：她的荣勋均分给 n-1 名队友。
        // 0命：每人额外 12%/(n-1) 暴伤；1命：均分份 ×300%，每人额外 36%/(n-1) 暴伤 + 45%/(n-1) 攻击。
        if self.seal_mode == 1 {
            let n_minus_1 = (self.team_size.clamp(2, 5) as f64) - 1.0;
            let share_scale = if self.c1 { 3.0 } else { 1.0 } / n_minus_1;
            attribute.set_value_by(
                AttributeName::CriticalDamageBase,
                "BUFF: 安娜丝塔夏-「煌夜的明威」（封存均分荣勋）",
                0.12 * mult * share_scale,
            );
            if self.c1 {
                attribute.add_atk_percentage(
                    "BUFF: 安娜丝塔夏一命（封存均分荣勋·攻击力）",
                    0.15 * mult * share_scale,
                );
            }
        }
    }
}

impl BuffMeta for BuffAnastasyaTalent {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::AnastasyaTalent,
        name_locale: locale!(zh_cn: "安娜丝塔夏-「煌夜的明威」荣勋", en: "Anastasya - Radiant Chivalry"),
        image: BuffImage::Avatar(CharacterName::Anastasya),
        genre: BuffGenre::Character,
        description: Some(locale!(
            zh_cn: "施放元素战技极星圣裁后，队伍中所有角色获得持续20秒的荣勋：暴击伤害提升12%（四命130%）；一命额外使冰元素角色攻击力提升15%、其他元素角色元素精通提升60（四命130%）。短按E接元素爆发致新世界并切换角色时安娜丝塔夏封存自己，其荣勋由其余队友均分（0命女皇失去自身荣勋；1命女皇保留自身荣勋，均分份 ×300%）；长按E接永夜将明时封存队友（0命队友荣勋归女皇；1命队友保留基础荣勋，女皇额外获得复制值）。",
            en: "After casting Polestar's Divine Judgment, all party members gain Accolades for 20s: CRIT DMG +12% (C4: 130%); C1 additionally grants Cryo characters ATK +15% or other characters EM +60 (C4: 130%). With Mercy + To the New World and switching out, Anastasya seals herself: her Accolades are divided among the other n-1 allies (C0 she loses her own; C1 she keeps her own and the share is tripled). With Glory + Everdark Shall Dawn she seals her allies: at C0 their Accolades go to Anastasya; at C1 they keep their base Accolades and Anastasya additionally gains copies."
        )),
        from: BuffFrom::Character(CharacterName::Anastasya),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "c1",
            title: locale!(zh_cn: "一命效果生效", en: "C1 Effect Active"),
            config: ItemConfigType::Bool { default: false },
        },
        ItemConfig {
            name: "c4",
            title: locale!(zh_cn: "四命强化（130%）", en: "C4 Enhancement (130%)"),
            config: ItemConfigType::Bool { default: false },
        },
        ItemConfig {
            name: "cryo_character",
            title: locale!(zh_cn: "当前角色为冰元素角色", en: "Current Character is Cryo"),
            config: ItemConfigType::Bool { default: true },
        },
        ItemConfig {
            name: "seal_mode",
            title: locale!(zh_cn: "封存状态（元素爆发开关）", en: "Seal State (Burst Toggle)"),
            config: ItemConfigType::Option { options: "不封存,封存自己（致新世界）,封存队友（永夜将明）", default: 1 },
        },
        ItemConfig {
            name: "team_size",
            title: locale!(zh_cn: "队伍人数", en: "Party Size"),
            config: ItemConfigType::Int { min: 2, max: 5, default: 4 },
        },
    ]);

    fn create<A: Attribute>(config: &BuffConfig) -> Box<dyn Buff<A>> {
        let (c1, c4, cryo_character, seal_mode, team_size) = match *config {
            BuffConfig::AnastasyaTalent { c1, c4, cryo_character, seal_mode, team_size } => {
                (c1, c4, cryo_character, seal_mode.min(2), team_size)
            }
            _ => (false, false, true, 0, 4),
        };
        let team_size = if team_size == 0 { 4 } else { team_size.clamp(2, 5) };
        Box::new(BuffAnastasyaTalent {
            c1,
            c4,
            cryo_character,
            seal_mode,
            team_size,
        })
    }
}

// 元素爆发「致新世界」：期间队伍中附近的所有角色造成的星烁反应伤害提升。
pub struct BuffAnastasyaQ {
    pub burst_level: usize,
}

impl<A: Attribute> Buff<A> for BuffAnastasyaQ {
    fn change_attribute(&self, attribute: &mut A) {
        let idx = self.burst_level.clamp(1, 15) - 1;
        attribute.set_value_by(
            AttributeName::EnhanceStellarGlimmerReaction,
            "BUFF: 安娜丝塔夏-「致新世界」",
            ANASTASYA_SKILL.burst_mercy_buff[idx],
        );
    }
}

impl BuffMeta for BuffAnastasyaQ {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::AnastasyaQ,
        name_locale: locale!(zh_cn: "安娜丝塔夏-「致新世界」", en: "Anastasya - To the New World"),
        image: BuffImage::Avatar(CharacterName::Anastasya),
        genre: BuffGenre::Character,
        description: Some(locale!(
            zh_cn: "元素爆发「致新世界」持续期间，队伍中附近的所有角色造成的星烁反应伤害提升（依技能等级 16.5%~39%）。",
            en: "During To the New World, nearby party members' Stellar Glimmer reaction DMG is increased (16.5%~39% by talent level)."
        )),
        from: BuffFrom::Character(CharacterName::Anastasya),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[ItemConfig {
        name: "burst_level",
        title: locale!(zh_cn: "元素爆发技能等级", en: "Elemental Burst Talent Level"),
        config: ItemConfigType::Int { min: 1, max: 15, default: 10 },
    }]);

    fn create<A: Attribute>(config: &BuffConfig) -> Box<dyn Buff<A>> {
        let burst_level = match *config {
            BuffConfig::AnastasyaQ { burst_level } => burst_level,
            _ => 10,
        };
        Box::new(BuffAnastasyaQ { burst_level })
    }
}

// 二命「致严冬，致同饮苦寒的人」：慈爱：队伍中附近所有角色造成的星烁反应伤害暴击伤害提升 50%，持续 30 秒；
// 此外，队伍中附近所有角色造成的星烁反应伤害擢升 5%。
pub struct BuffAnastasyaC2;

impl<A: Attribute> Buff<A> for BuffAnastasyaC2 {
    fn change_attribute(&self, attribute: &mut A) {
        attribute.set_value_by(AttributeName::CriticalDamageStellarConduct, "BUFF: 安娜丝塔夏二命（星超导暴击伤害）", 0.50);
        attribute.set_value_by(AttributeName::CriticalDamageStellarSwirl, "BUFF: 安娜丝塔夏二命（星扩散暴击伤害）", 0.50);
        attribute.set_value_by(AttributeName::ElevateStellarGlimmerReaction, "BUFF: 安娜丝塔夏二命（星烁擢升）", 0.05);
    }
}

impl BuffMeta for BuffAnastasyaC2 {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::AnastasyaC2,
        name_locale: locale!(zh_cn: "安娜丝塔夏-「致严冬，致同饮苦寒的人」", en: "Anastasya - To the Bitter Winter, to Those Who Share the Cold"),
        image: BuffImage::Avatar(CharacterName::Anastasya),
        genre: BuffGenre::Character,
        description: Some(locale!(
            zh_cn: "施放元素战技极星圣裁后，依据安娜丝塔夏持有的加护：慈爱：队伍中附近的所有角色造成的星烁反应伤害的暴击伤害提升50%，持续30秒；此外，队伍中附近的所有角色造成的星烁反应伤害擢升5%。",
            en: "After casting Polestar's Divine Judgment, Mercy: nearby party members' Stellar Glimmer CRIT DMG is increased by 50% for 30s; additionally, nearby party members' Stellar Glimmer reaction DMG is elevated by 5%."
        )),
        from: BuffFrom::Character(CharacterName::Anastasya),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = None;

    fn create<A: Attribute>(_config: &BuffConfig) -> Box<dyn Buff<A>> {
        Box::new(BuffAnastasyaC2)
    }
}

// 六命「仰望吧，无垢的黎明将升」：慈爱：队伍中附近所有角色造成的星烁反应伤害擢升 10%。
pub struct BuffAnastasyaC6;

impl<A: Attribute> Buff<A> for BuffAnastasyaC6 {
    fn change_attribute(&self, attribute: &mut A) {
        attribute.set_value_by(AttributeName::ElevateStellarGlimmerReaction, "BUFF: 安娜丝塔夏六命（星烁擢升）", 0.10);
    }
}

impl BuffMeta for BuffAnastasyaC6 {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::AnastasyaC6,
        name_locale: locale!(zh_cn: "安娜丝塔夏-「仰望吧，无垢的黎明将升」", en: "Anastasya - Look Up, the Immaculate Dawn Shall Rise"),
        image: BuffImage::Avatar(CharacterName::Anastasya),
        genre: BuffGenre::Character,
        description: Some(locale!(
            zh_cn: "施放元素战技极星圣裁后，依据安娜丝塔夏持有的加护：慈爱：队伍中附近所有角色造成的星烁反应伤害擢升10%。",
            en: "After casting Polestar's Divine Judgment, Mercy: nearby party members' Stellar Glimmer reaction DMG is elevated by 10%."
        )),
        from: BuffFrom::Character(CharacterName::Anastasya),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = None;

    fn create<A: Attribute>(_config: &BuffConfig) -> Box<dyn Buff<A>> {
        Box::new(BuffAnastasyaC6)
    }
}

// 固有天赋「未挽的悼亡」：安娜丝塔夏在队伍中时，队伍中所有角色触发的星扩散反应基础反应系数提升 10%。
pub struct BuffAnastasyaP2;

impl<A: Attribute> Buff<A> for BuffAnastasyaP2 {
    fn change_attribute(&self, attribute: &mut A) {
        attribute.set_value_by(
            AttributeName::StellarSwirlBaseMultiplier,
            "BUFF: 安娜丝塔夏天赋「未挽的悼亡」",
            0.10,
        );
    }
}

impl BuffMeta for BuffAnastasyaP2 {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::AnastasyaP2,
        name_locale: locale!(zh_cn: "安娜丝塔夏-「未挽的悼亡」", en: "Anastasya - Lament for the Lost"),
        image: BuffImage::Avatar(CharacterName::Anastasya),
        genre: BuffGenre::Character,
        description: Some(locale!(
            zh_cn: "安娜丝塔夏在队伍中时，队伍中所有角色触发的星扩散反应基础反应系数提升10%（直伤星扩散与反应星扩散·风/冰均生效）。",
            en: "While Anastasya is in the party, Stellar Swirl's base reaction multiplier is increased by 10% (applies to direct Stellar Swirl and both Anemo/Cryo reaction Stellar Swirl)."
        )),
        from: BuffFrom::Character(CharacterName::Anastasya),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = None;

    fn create<A: Attribute>(_config: &BuffConfig) -> Box<dyn Buff<A>> {
        Box::new(BuffAnastasyaP2)
    }
}

// 固有天赋「星耀祝礼·无染复临」：依据安娜丝塔夏的辉映状态，基于攻击力提升对应星烁反应的基础伤害。
// 辉映·星超导（1）→ 星超导基础伤害；辉映·星扩散（2）→ 星扩散基础伤害；无辉映（0）→ 不生效。
pub struct BuffAnastasyaP3 {
    pub atk: f64,
    pub radiance_mode: usize,
}

impl<A: Attribute> Buff<A> for BuffAnastasyaP3 {
    fn change_attribute(&self, attribute: &mut A) {
        let base_bonus = (self.atk / 100.0 * 0.007).min(0.14);
        match self.radiance_mode {
            1 => attribute.set_value_by(
                AttributeName::EnhanceStellarConductBase,
                "BUFF: 安娜丝塔夏「星耀祝礼·无染复临」（星超导）",
                base_bonus,
            ),
            2 => attribute.set_value_by(
                AttributeName::EnhanceStellarSwirlBase,
                "BUFF: 安娜丝塔夏「星耀祝礼·无染复临」（星扩散）",
                base_bonus,
            ),
            _ => {}
        }
    }
}

impl BuffMeta for BuffAnastasyaP3 {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::AnastasyaP3,
        name_locale: locale!(zh_cn: "安娜丝塔夏-「星耀祝礼·无染复临」", en: "Anastasya - Stellar Jubilee: Immaculate Return"),
        image: BuffImage::Avatar(CharacterName::Anastasya),
        genre: BuffGenre::Character,
        description: Some(locale!(
            zh_cn: "依据安娜丝塔夏的辉映状态，基于其攻击力提升对应星烁反应的基础伤害：每100点攻击力提升0.7%，至多提升14%。辉映·星超导提升星超导基础伤害，辉映·星扩散提升星扩散基础伤害。",
            en: "Based on Anastasya's Radiance state, increases the corresponding Stellar reaction's base DMG by 0.7% per 100 ATK, up to 14%: Stellar-Conduct in Stellar-Conduct Radiance, Stellar Swirl in Stellar Swirl Radiance."
        )),
        from: BuffFrom::Character(CharacterName::Anastasya),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "atk",
            title: locale!(zh_cn: "安娜丝塔夏攻击力", en: "Anastasya ATK"),
            config: ItemConfigType::Float { min: 0.0, max: 2000.0, default: 2000.0 },
        },
        ItemConfig {
            name: "radiance_mode",
            title: locale!(zh_cn: "辉映状态", en: "Radiance State"),
            config: ItemConfigType::Option { options: "无,星超导,星扩散", default: 1 },
        },
    ]);

    fn create<A: Attribute>(config: &BuffConfig) -> Box<dyn Buff<A>> {
        let (atk, radiance_mode) = match *config {
            BuffConfig::AnastasyaP3 { atk, radiance_mode } => (atk, radiance_mode.min(2)),
            _ => (2000.0, 1),
        };
        Box::new(BuffAnastasyaP3 { atk, radiance_mode })
    }
}
