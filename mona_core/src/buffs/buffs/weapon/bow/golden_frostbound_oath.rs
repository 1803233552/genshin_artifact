use crate::attribute::{Attribute, AttributeName};
use crate::buffs::{Buff, BuffConfig};
use crate::buffs::buff::BuffMeta;
use crate::buffs::buff_meta::{BuffFrom, BuffGenre, BuffImage, BuffMetaData};
use crate::buffs::buff_name::BuffName;
use crate::common::i18n::locale;
use crate::common::item_config_type::{ItemConfig, ItemConfigType};
use crate::enemies::Enemy;
use crate::weapon::WeaponName;

pub struct BuffGoldenFrostboundOath {
    pub refine: usize,
    pub rate: f64,
}

impl<A: Attribute> Buff<A> for BuffGoldenFrostboundOath {
    fn change_attribute(&self, attribute: &mut A) {
        let refine = self.refine as f64;
        // 队伍岩元素伤害加成: 20/25/30/35/40%
        let geo_bonus = (0.15 + 0.05 * refine) * self.rate;
        attribute.set_value_by(AttributeName::BonusGeo, "BUFF: 霜结的誓金枝", geo_bonus);

        // 队伍月结晶反应伤害提升: 20/25/30/35/40%
        let mooncrystallize_bonus = (0.15 + 0.05 * refine) * self.rate;
        attribute.set_value_by(AttributeName::EnhanceMoonCrystallize, "BUFF: 霜结的誓金枝", mooncrystallize_bonus);
    }
}

impl BuffMeta for BuffGoldenFrostboundOath {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::GoldenFrostboundOath,
        name_locale: crate::common::i18n::locale!(
            zh_cn: "霜结的誓金枝-「月笼」",
            en: "Golden Frostbound Oath-「Mooncage」",
        ),
        image: BuffImage::Weapon(WeaponName::GoldenFrostboundOath),
        genre: BuffGenre::Weapon,
        description: Some(crate::common::i18n::locale!(
            zh_cn: "附近存在月笼时，队伍中附近的角色的岩元素伤害加成提升20%/25%/30%/35%/40%，月结晶反应伤害提升20%/25%/30%/35%/40%。",
            en: "When a Mooncage is nearby, nearby party members gain 20%/25%/30%/35%/40% Geo DMG Bonus and 20%/25%/30%/35%/40% MoonCrystallize DMG Bonus.",
        )),
        from: BuffFrom::Weapon(WeaponName::GoldenFrostboundOath)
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
            BuffConfig::GoldenFrostboundOath { refine, rate } => (refine, rate),
            _ => (1, 0.0)
        };

        Box::new(BuffGoldenFrostboundOath {
            refine, rate
        })
    }
}
