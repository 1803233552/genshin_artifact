use crate::attribute::{Attribute, AttributeName};
use crate::buffs::{Buff, BuffConfig};
use crate::buffs::buff::BuffMeta;
use crate::buffs::buff_meta::{BuffFrom, BuffGenre, BuffImage, BuffMetaData};
use crate::buffs::buff_name::BuffName;
use crate::common::i18n::locale;
use crate::common::item_config_type::{ItemConfig, ItemConfigType};
use crate::enemies::Enemy;
use crate::weapon::WeaponName;

pub struct BuffCranesEchoingCall {
    pub refine: usize,
    pub rate: f64,
}

impl<A: Attribute> Buff<A> for BuffCranesEchoingCall {
    fn change_attribute(&self, attribute: &mut A) {
        let refine = self.refine as f64;
        // 队伍下落攻击伤害加成: 28/41/54/67/80%
        let bonus = (0.13 * refine + 0.15) * self.rate;
        attribute.set_value_by(AttributeName::BonusPlungingAttack, "BUFF: 鹤鸣余音", bonus);
    }
}

impl BuffMeta for BuffCranesEchoingCall {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::CranesEchoingCall,
        name_locale: crate::common::i18n::locale!(
            zh_cn: "鹤鸣余音-「永续韵声」",
            en: "Crane's Echoing Call-「Eternal Resonance」",
        ),
        image: BuffImage::Weapon(WeaponName::CranesEchoingCall),
        genre: BuffGenre::Weapon,
        description: Some(crate::common::i18n::locale!(
            zh_cn: "队伍中的角色造成下落攻击伤害后，附近的队伍中所有角色下落攻击伤害提升28%/41%/54%/67%/80%，持续20秒。",
            en: "When a party member hits an opponent with a Plunging Attack, all nearby party members gain 28%/41%/54%/67%/80% increased Plunging Attack DMG for 20s.",
        )),
        from: BuffFrom::Weapon(WeaponName::CranesEchoingCall)
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig::REFINE,
        ItemConfig {
            name: "rate",
            title: locale!(
                zh_cn: "效果比例",
                en: "Effect Rate"
            ),
            config: ItemConfigType::Float { min: 0.0, max: 1.0, default: 1.0 }
        }
    ]);

    fn create<A: Attribute>(b: &BuffConfig) -> Box<dyn Buff<A>> {
        let (refine, rate) = match *b {
            BuffConfig::CranesEchoingCall { refine, rate } => (refine, rate),
            _ => (1, 0.0)
        };

        Box::new(BuffCranesEchoingCall {
            refine, rate
        })
    }
}
