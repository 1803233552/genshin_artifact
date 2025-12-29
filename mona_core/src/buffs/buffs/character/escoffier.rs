use crate::attribute::{Attribute, AttributeName};
use crate::buffs::{Buff, BuffConfig};
use crate::buffs::buff::BuffMeta;
use crate::buffs::buff_meta::{BuffFrom, BuffGenre, BuffImage, BuffMetaData};
use crate::buffs::buff_name::BuffName;
use crate::character::CharacterName;
use crate::common::item_config_type::{ItemConfig, ItemConfigType};

pub struct BuffEscoffierTalent3 {
    pub hydro_cryo_count: usize,
}

impl<A: Attribute> Buff<A> for BuffEscoffierTalent3 {
    fn change_attribute(&self, attribute: &mut A) {
        let resistance_reduction = match self.hydro_cryo_count {
            1 => 0.05,
            2 => 0.10,
            3 => 0.15,
            4 => 0.55, // 特殊的4人满水/冰队伍加成
            _ => 0.0,
        };
        
        if resistance_reduction > 0.0 {
            attribute.set_value_by(AttributeName::ResMinusCryo, "灵感浸入调味", resistance_reduction);
            attribute.set_value_by(AttributeName::ResMinusHydro, "灵感浸入调味", resistance_reduction);
        }
    }
}

impl BuffMeta for BuffEscoffierTalent3 {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::EscoffierTalent3,
        name_locale: crate::common::i18n::locale!(
            zh_cn: "爱可菲-「灵感浸入调味」",
            en: "Escoffier - Inspired Seasoning",
        ),
        image: BuffImage::Avatar(CharacterName::Escoffier),
        genre: BuffGenre::Character,
        description: Some(crate::common::i18n::locale!(
            zh_cn: "爱可菲天赋3：灵感浸入调味\n\n当队伍中存在1/2/3/4名水元素或冰元素角色时，爱可菲的元素战技或元素爆发命中敌人时，将使该敌人的水元素抗性与冰元素抗性降低5%/10%/15%/55%，持续12秒。",
            en: "Escoffier Talent 3: Inspired Seasoning\n\nWhen there are 1/2/3/4 Hydro or Cryo characters in the party, when Escoffier's Elemental Skill or Elemental Burst hits an enemy, reduces their Hydro and Cryo RES by 5%/10%/15%/55% for 12s.",
        )),
        from: BuffFrom::Character(CharacterName::Escoffier),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "hydro_cryo_count",
            title: crate::common::i18n::locale!(
                zh_cn: "队伍中水/冰角色数量",
                en: "Hydro/Cryo Characters Count",
            ),
            config: ItemConfigType::Option {
                options: "1,2,3,4",
                default: 1,
            }
        }
    ]);

    fn create<A: Attribute>(b: &BuffConfig) -> Box<dyn Buff<A>> {
        let hydro_cryo_count = match *b {
            BuffConfig::EscoffierTalent3 { hydro_cryo_count } => hydro_cryo_count + 1, // 配置选项是索引(0-3)，需要+1转换为实际数量(1-4)
            _ => 0
        };

        Box::new(BuffEscoffierTalent3 {
            hydro_cryo_count,
        })
    }
}

pub struct BuffEscoffierC1;

impl<A: Attribute> Buff<A> for BuffEscoffierC1 {
    fn change_attribute(&self, attribute: &mut A) {
        attribute.set_value_by(AttributeName::CriticalDamageCryo, "味蕾绽放的餐前旋舞", 0.6);
    }
}

impl BuffMeta for BuffEscoffierC1 {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::EscoffierC1,
        name_locale: crate::common::i18n::locale!(
            zh_cn: "爱可菲-「味蕾绽放的餐前旋舞」",
            en: "Escoffier - Dance of Blossoming Flavors",
        ),
        image: BuffImage::Avatar(CharacterName::Escoffier),
        genre: BuffGenre::Character,
        description: Some(crate::common::i18n::locale!(
            zh_cn: "队伍中4名角色的元素类型均为水元素或冰元素时，爱可菲施放元素战技低温烹饪或元素爆发花刀技法后的15秒内，队伍中附近的所有角色造成冰元素伤害时的暴击伤害提升60%。",
            en: "When all 4 characters in the party are Hydro or Cryo, within 15s after Escoffier uses Elemental Skill or Elemental Burst, all nearby party members' Cryo CRIT DMG is increased by 60%.",
        )),
        from: BuffFrom::Character(CharacterName::Escoffier),
    };

    fn create<A: Attribute>(_b: &BuffConfig) -> Box<dyn Buff<A>> {
        Box::new(BuffEscoffierC1)
    }
}
