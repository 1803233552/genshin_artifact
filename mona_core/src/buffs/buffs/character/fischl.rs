use crate::attribute::{Attribute, AttributeName, AttributeCommon};
use crate::buffs::{Buff, BuffConfig};
use crate::buffs::buff::BuffMeta;
use crate::buffs::buff_meta::{BuffFrom, BuffGenre, BuffImage, BuffMetaData};
use crate::buffs::buff_name::BuffName;
use crate::common::item_config_type::{ItemConfig, ItemConfigType};
use crate::character::CharacterName;

pub struct BuffFischlWitchEve {
    pub is_magical_secret_rite_active: bool,
    pub overload_rate: f64,
    pub electro_charged_rate: f64,
    pub coordinated_attack_rate: f64,
}

impl<A: Attribute> Buff<A> for BuffFischlWitchEve {
    fn change_attribute(&self, attribute: &mut A) {
        if self.is_magical_secret_rite_active {
            let multiplier = 1.0 + self.coordinated_attack_rate;
            
            if self.overload_rate > 0.0 {
                attribute.add_atk_percentage("BUFF: 菲谢尔-「魔女的前夜礼·宵世幻奏」-超载", 0.225 * self.overload_rate * multiplier);
            }
            
            if self.electro_charged_rate > 0.0 {
                attribute.set_value_by(AttributeName::ElementalMastery, "BUFF: 菲谢尔-「魔女的前夜礼·宵世幻奏」-感电", 90.0 * self.electro_charged_rate * multiplier);
            }
        }
    }
}

impl BuffMeta for BuffFischlWitchEve {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::FischlWitchEve,
        name_locale: crate::common::i18n::locale!(
            zh_cn: "菲谢尔-「魔女的前夜礼·宵世幻奏」",
            en: "Fischl - Witch's Eve: Evernight Phantasmal Symphony",
        ),
        image: BuffImage::Avatar(CharacterName::Fischl),
        genre: BuffGenre::Character,
        description: Some(crate::common::i18n::locale!(
            zh_cn: "此外，奥兹在场上时，队伍中的角色还会获得额外的强化效果：·队伍中附近的角色触发超载反应后的10秒内，菲谢尔与队伍中附近的当前场上其他角色的攻击力提升22.5%；·队伍中附近的角色触发感电或月感电反应后的10秒内，菲谢尔与队伍中附近的当前场上其他角色元素精通提升90点。奥兹进行协同攻击后，该效果提高100%，持续10秒。",
            en: "Additionally, while Oz is on the field, characters in the party will receive additional strengthening effects: Within 10s after a nearby character in the party triggers an Overloaded reaction, the ATK of Fischl and other nearby active characters in the party is increased by 22.5%; Within 10s after a nearby character in the party triggers an Electro-Charged or Moon Electro-Charged reaction, the Elemental Mastery of Fischl and other nearby active characters in the party is increased by 90. After Oz performs a coordinated attack, the ATK and Elemental Mastery increasing effects are increased by 100% for 10s.",
        )),
        from: BuffFrom::Character(CharacterName::Fischl),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "is_magical_secret_rite_active",
            title: crate::common::i18n::locale!(zh_cn: "魔导·秘仪激活", en: "Magical Secret Rite Active"),
            config: ItemConfigType::Bool { default: true }
        },
        ItemConfig {
            name: "overload_rate",
            title: crate::common::i18n::locale!(zh_cn: "超载触发比例", en: "Overload Trigger Ratio"),
            config: ItemConfigType::Float { min: 0.0, max: 1.0, default: 0.0 }
        },
        ItemConfig {
            name: "electro_charged_rate",
            title: crate::common::i18n::locale!(zh_cn: "感电/月感电触发比例", en: "Electro-Charged/Moon Electro-Charged Trigger Ratio"),
            config: ItemConfigType::Float { min: 0.0, max: 1.0, default: 0.0 }
        },
        ItemConfig {
            name: "coordinated_attack_rate",
            title: crate::common::i18n::locale!(zh_cn: "奥兹协同攻击比例", en: "Oz Coordinated Attack Ratio"),
            config: ItemConfigType::Float { min: 0.0, max: 1.0, default: 0.0 }
        },
    ]);

    fn create<A: Attribute>(b: &BuffConfig) -> Box<dyn Buff<A>> {
        match *b {
            BuffConfig::FischlWitchEve { is_magical_secret_rite_active, overload_rate, electro_charged_rate, coordinated_attack_rate, .. } => 
                Box::new(BuffFischlWitchEve { is_magical_secret_rite_active, overload_rate, electro_charged_rate, coordinated_attack_rate }),
            _ => Box::new(BuffFischlWitchEve {
                is_magical_secret_rite_active: false,
                overload_rate: 0.0,
                electro_charged_rate: 0.0,
                coordinated_attack_rate: 0.0,
            })
        }
    }
}
