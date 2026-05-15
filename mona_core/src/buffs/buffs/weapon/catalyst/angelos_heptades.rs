use crate::attribute::{Attribute, AttributeName};
use crate::buffs::{Buff, BuffConfig};
use crate::buffs::buff::BuffMeta;
use crate::buffs::buff_meta::{BuffFrom, BuffGenre, BuffImage, BuffMetaData};
use crate::buffs::buff_name::BuffName;
use crate::common::i18n::locale;
use crate::common::item_config_type::{ItemConfig, ItemConfigType};
use crate::weapon::WeaponName;

pub struct BuffAngelosHeptades {
    pub refine: usize,
    pub atk: f64,
    pub secret_arts_offfield: bool,
}

impl<A: Attribute> Buff<A> for BuffAngelosHeptades {
    fn change_attribute(&self, attribute: &mut A) {
        let refine = self.refine as f64;
        let per_1000 = 0.07 + 0.03 * refine;
        let cap = 0.18 + 0.08 * refine;
        let raw = (self.atk / 1000.0 * per_1000).min(cap);
        let mult = if self.secret_arts_offfield { 0.5 } else { 1.0 };
        let bonus = raw * mult;
        attribute.set_value_by(AttributeName::BonusBase, "BUFF: 尘光七谕「先导之光」", bonus);
    }
}

impl BuffMeta for BuffAngelosHeptades {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::AngelosHeptades,
        name_locale: locale!(
            zh_cn: "尘光七谕-「先导之光」",
            en: "Angelos' Heptades - Vanguard's Light",
        ),
        image: BuffImage::Weapon(WeaponName::AngelosHeptades),
        genre: BuffGenre::Weapon,
        description: Some(locale!(
            zh_cn: "依据装备者的攻击力，每1000点攻击力都会使队伍中自己的当前场上角色造成的伤害提升10%-13%-16%-19%-22%，至多提升26%-34%-42%-50%-58%。魔导·秘仪：装备者位于队伍后台时，仅获得50%效果。",
            en: "Based on the wielder's ATK, each 1000 ATK increases the current on-field party member's DMG by 10%-13%-16%-19%-22%, up to a max of 26%-34%-42%-50%-58%. Arcane Mystery: When the wielder is off-field, only 50% of the bonus is gained.",
        )),
        from: BuffFrom::Weapon(WeaponName::AngelosHeptades),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig::REFINE,
        ItemConfig {
            name: "atk",
            title: locale!(zh_cn: "装备者攻击力", en: "Wielder's ATK"),
            config: ItemConfigType::Float { min: 0.0, max: 2600.0, default: 2600.0 },
        },
        ItemConfig {
            name: "secret_arts_offfield",
            title: locale!(zh_cn: "魔导·秘仪 后台 (50%)", en: "Arcane Mystery Off-Field (50%)"),
            config: ItemConfigType::Bool { default: false },
        },
    ]);

    fn create<A: Attribute>(b: &BuffConfig) -> Box<dyn Buff<A>> {
        let (refine, atk, secret_arts_offfield) = match *b {
            BuffConfig::AngelosHeptades { refine, atk, secret_arts_offfield } => (refine, atk, secret_arts_offfield),
            _ => (1, 2600.0, false),
        };
        Box::new(BuffAngelosHeptades { refine, atk, secret_arts_offfield })
    }
}
