use crate::attribute::{Attribute, AttributeName};
use crate::buffs::{Buff, BuffConfig};
use crate::buffs::buff::BuffMeta;
use crate::buffs::buff_meta::{BuffFrom, BuffGenre, BuffImage, BuffMetaData};
use crate::buffs::buff_name::BuffName;
use crate::character::CharacterName;
use crate::character::characters::electro::valeriy::VALERIY_SKILL;
use crate::common::i18n::locale;
use crate::common::item_config_type::{ItemConfig, ItemConfigType};

// 二命「伴随冲阵的队型」：施放元素战技后 18 秒内，队伍中附近所有角色元素精通提升 100 点。
pub struct BuffValeriyC2 {
    pub rate: f64,
}

impl<A: Attribute> Buff<A> for BuffValeriyC2 {
    fn change_attribute(&self, attribute: &mut A) {
        attribute.set_value_by(AttributeName::ElementalMastery, "BUFF: 瓦列里二命：伴随冲阵的队型", 100.0 * self.rate);
    }
}

impl BuffMeta for BuffValeriyC2 {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::ValeriyC2,
        name_locale: locale!(zh_cn: "瓦列里-二命「伴随冲阵的队型」", en: "Valeriy - C2 Ranks That Charge as One"),
        image: BuffImage::Avatar(CharacterName::Valeriy),
        genre: BuffGenre::Character,
        description: Some(locale!(
            zh_cn: "施放元素战技攻势防御·堡垒骤进后的18秒内，队伍中附近的所有角色元素精通提升100点。",
            en: "For 18s after using Active Defense: Bastion Charge, nearby party members gain 100 Elemental Mastery."
        )),
        from: BuffFrom::Character(CharacterName::Valeriy),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[ItemConfig {
        name: "rate",
        title: locale!(zh_cn: "效果应用比例", en: "Effect Apply Ratio"),
        config: ItemConfigType::Float { min: 0.0, max: 1.0, default: 1.0 },
    }]);

    fn create<A: Attribute>(config: &BuffConfig) -> Box<dyn Buff<A>> {
        let rate = match *config {
            BuffConfig::ValeriyC2 { rate } => rate,
            _ => 1.0,
        };
        Box::new(BuffValeriyC2 { rate })
    }
}

// 攻斥指令：瓦列里进行特殊重击后获得的伤害加成，依据其攻击力提升当前场上角色的雷元素/星超导伤害。
// 依据特殊重击消耗的冲击势能，加成还会进一步提高（0.3% / 0.9% 攻击力每点）。
pub struct BuffValeriyAttackCommand {
    pub atk: f64,
    pub na_level: usize,
    pub impetus_consumed: usize,
    pub radiance: bool,
}

impl<A: Attribute> Buff<A> for BuffValeriyAttackCommand {
    fn change_attribute(&self, attribute: &mut A) {
        let idx = self.na_level.clamp(1, 15) - 1;
        let per_point = if self.radiance { 0.009 } else { 0.003 };
        let bonus = (VALERIY_SKILL.attack_command_electro_dmg[idx] + per_point * self.impetus_consumed as f64).max(0.0);
        attribute.set_value_by(AttributeName::ExtraDmgElectro, "BUFF: 瓦列里-攻斥指令（雷元素）", self.atk * bonus);
        attribute.set_value_by(
            AttributeName::StellarConductExtraFixedDmg,
            "BUFF: 瓦列里-攻斥指令（星超导）",
            self.atk * bonus * 3.0,
        );
    }
}

impl BuffMeta for BuffValeriyAttackCommand {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::ValeriyAttackCommand,
        name_locale: locale!(zh_cn: "瓦列里-攻斥指令", en: "Valeriy - Attack Command"),
        image: BuffImage::Avatar(CharacterName::Valeriy),
        genre: BuffGenre::Character,
        description: Some(locale!(
            zh_cn: "瓦列里进行特殊重击「臼炮直射·抵近轰击」后获得的攻斥指令：当前场上角色造成雷元素伤害时，消耗一层提升伤害（为瓦列里攻击力的24.32%~57.76%，技能等级越高越高）；辉映·星超导状态下，对星超导反应伤害的提升为3倍。每消耗一点冲击势能使加成进一步提高（0.3%/0.9%攻击力）。",
            en: "After Valeriy uses the Special Charged Attack Cannon Fire: Point-Blank Bombardment, he gains Attack Command: Electro DMG dealt by the active character is increased by a flat amount based on Valeriy's ATK (24.32%~57.76% by talent level). In Radiance: Stellar-Conduct, the bonus to Stellar-Conduct reaction DMG is tripled. Each Impetus point consumed further increases the bonus by 0.3%/0.9% ATK."
        )),
        from: BuffFrom::Character(CharacterName::Valeriy),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "atk",
            title: locale!(zh_cn: "瓦列里的攻击力", en: "Valeriy's ATK"),
            config: ItemConfigType::Float { min: 0.0, max: 5000.0, default: 2000.0 },
        },
        ItemConfig {
            name: "na_level",
            title: locale!(zh_cn: "普通攻击技能等级", en: "Normal Attack Talent Level"),
            config: ItemConfigType::Int { min: 1, max: 15, default: 10 },
        },
        ItemConfig {
            name: "impetus_consumed",
            title: locale!(zh_cn: "特殊重击消耗的冲击势能（0-130）", en: "Impetus Consumed by Special Charged Attack (0-130)"),
            config: ItemConfigType::Int { min: 0, max: 130, default: 40 },
        },
        ItemConfig {
            name: "radiance",
            title: locale!(zh_cn: "辉映·星超导状态", en: "Radiance: Stellar-Conduct"),
            config: ItemConfigType::Bool { default: false },
        },
    ]);

    fn create<A: Attribute>(config: &BuffConfig) -> Box<dyn Buff<A>> {
        let (atk, na_level, impetus_consumed, radiance) = match *config {
            BuffConfig::ValeriyAttackCommand { atk, na_level, impetus_consumed, radiance } => (atk, na_level, impetus_consumed, radiance),
            _ => (2000.0, 10, 40, false),
        };
        Box::new(BuffValeriyAttackCommand { atk, na_level, impetus_consumed: impetus_consumed.min(130), radiance })
    }
}

// 六命「穿透敌阵的威能」：命中敌人后的 7 秒内，使其受到的雷元素伤害暴击率提升 10%；
// 若受到的雷元素伤害为星超导反应伤害，则该伤害的暴击伤害也会提升 40%。
pub struct BuffValeriyC6;

impl<A: Attribute> Buff<A> for BuffValeriyC6 {
    fn change_attribute(&self, attribute: &mut A) {
        attribute.set_value_by(AttributeName::CriticalElectro, "BUFF: 瓦列里六命（雷元素暴击率）", 0.10);
        attribute.set_value_by(AttributeName::CriticalDamageStellarConduct, "BUFF: 瓦列里六命（星超导暴击伤害）", 0.40);
    }
}

impl BuffMeta for BuffValeriyC6 {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::ValeriyC6,
        name_locale: locale!(zh_cn: "瓦列里-六命「穿透敌阵的威能」", en: "Valeriy - C6 Might Piercing the Ranks"),
        image: BuffImage::Avatar(CharacterName::Valeriy),
        genre: BuffGenre::Character,
        description: Some(locale!(
            zh_cn: "特殊重击臼炮直射·抵近轰击与雷霰重弹命中敌人后的7秒内，使敌人受到的雷元素伤害暴击率提升10%；若为星超导反应伤害，则暴击伤害额外提升40%。",
            en: "For 7s after Cannon Fire: Point-Blank Bombardment or Lightning Salvo Bullets hit an enemy, its Electro DMG received has +10% CRIT Rate; if it is Stellar-Conduct reaction DMG, its CRIT DMG is further increased by 40%."
        )),
        from: BuffFrom::Character(CharacterName::Valeriy),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = None;

    fn create<A: Attribute>(_config: &BuffConfig) -> Box<dyn Buff<A>> {
        Box::new(BuffValeriyC6)
    }
}
