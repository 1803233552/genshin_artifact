use crate::attribute::{Attribute, AttributeName};
use crate::buffs::{Buff, BuffConfig};
use crate::buffs::buff::BuffMeta;
use crate::buffs::buff_meta::{BuffFrom, BuffGenre, BuffImage, BuffMetaData};
use crate::buffs::buff_name::BuffName;
use crate::character::CharacterName;
use crate::common::i18n::locale;
use crate::common::item_config_type::{ItemConfig, ItemConfigType};

// 米提亚的团队辅助：
// 星耀祝礼·极密协议：基于元素精通提升队伍星超导基础伤害（每点 +0.028%，上限 14%，不要求辉映状态）。
// 基准承压测验（突破 1）：稳态炉心存在时，每枚递变信标使附近角色元素精通 +30。
// 一命：侦测炉心存在期间，当前场上角色暴击伤害 +40%。
// 二命：侦测炉心存在期间，极星辉域内敌人雷/冰抗性 -20%，并额外提升元素精通。
// 六命：队伍星超导反应伤害擢升 20%。
pub struct BuffMityaTalent {
    pub em: f64,
    pub core_mode: usize,
    pub beacons: usize,
    pub c1: bool,
    pub c2: bool,
    pub c6: bool,
    pub rate: f64,
}

impl<A: Attribute> Buff<A> for BuffMityaTalent {
    fn change_attribute(&self, attribute: &mut A) {
        // 星耀祝礼·极密协议：不依赖辉映状态。
        let bonus = (self.em * 0.00028).min(0.14) * self.rate;
        attribute.set_value_by(AttributeName::EnhanceStellarConductBase, "BUFF: 米提亚-「星耀祝礼·极密协议」", bonus);

        // 递变信标携带上限：未解锁一命时为 4 枚，一命提升至 5 枚。
        let max_beacons = if self.c1 { 5 } else { 4 };
        let beacons = self.beacons.min(max_beacons);
        if self.core_mode == 1 && beacons > 0 {
            attribute.set_value_by(
                AttributeName::ElementalMastery,
                "BUFF: 米提亚-「基准承压测验」（稳态）",
                30.0 * beacons as f64,
            );
        }
        if self.c1 && self.core_mode != 0 {
            // 一命：侦测炉心存在期间，当前场上角色暴击伤害提升 40%。
            attribute.set_value_by(AttributeName::CriticalDamageBase, "BUFF: 米提亚一命「缺位寻踪的观察者」", 0.40);
        }
        if self.c2 && self.core_mode != 0 {
            attribute.set_value_by(AttributeName::ResMinusElectro, "BUFF: 米提亚二命", 0.20);
            attribute.set_value_by(AttributeName::ResMinusCryo, "BUFF: 米提亚二命", 0.20);
            if self.core_mode == 1 {
                attribute.set_value_by(AttributeName::ElementalMastery, "BUFF: 米提亚二命（稳态）", 123.0);
            } else if self.core_mode == 2 {
                attribute.set_value_by(AttributeName::ElementalMastery, "BUFF: 米提亚二命（过载）", 234.0);
            }
        }
        if self.c6 {
            attribute.set_value_by(AttributeName::ElevateStellarConduct, "BUFF: 米提亚六命", 0.20);
        }
    }
}

impl BuffMeta for BuffMityaTalent {
    #[cfg(not(target_family = "wasm"))]
    const META_DATA: BuffMetaData = BuffMetaData {
        name: BuffName::MityaTalent,
        name_locale: locale!(zh_cn: "米提亚-星超导辅助", en: "Mitya - Stellar-Conduct Support"),
        image: BuffImage::Avatar(CharacterName::Mitya),
        genre: BuffGenre::Character,
        description: Some(locale!(
            zh_cn: "基于米提亚元素精通，每点提升队伍星超导反应基础伤害0.028%，至多14%；稳态炉心每枚信标使附近角色元素精通提升30点（未解锁一命时信标上限4，一命提升至5）；一命在侦测炉心存在期间使当前场上角色暴击伤害提升40%；二命在炉心存在期间降低敌人雷/冰抗性20%并额外提升精通；六命使星超导反应伤害擢升20%。",
            en: "Every point of Mitya's EM increases party Stellar-Conduct base DMG by 0.028%, up to 14%. With a Steady Core, each Beacon grants nearby characters 30 EM (max 4 Beacons, or 5 with C1). C1 grants the active character +40% CRIT DMG while the Core exists. C2 reduces enemies' Electro/Cryo RES by 20% while the Core exists and grants additional EM; C6 elevates Stellar-Conduct reaction DMG by 20%."
        )),
        from: BuffFrom::Character(CharacterName::Mitya),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "em",
            title: locale!(zh_cn: "米提亚的元素精通", en: "Mitya's Elemental Mastery"),
            config: ItemConfigType::Float { min: 0.0, max: 2000.0, default: 1000.0 },
        },
        ItemConfig {
            name: "core_mode",
            title: locale!(zh_cn: "侦测炉心状态", en: "Detection Core Mode"),
            config: ItemConfigType::Option { options: "无,稳态,过载", default: 1 },
        },
        ItemConfig {
            name: "beacons",
            title: locale!(zh_cn: "递变信标数量（0-5，未勾选一命时上限4）", en: "Gradient Beacons (0-5, max 4 without C1)"),
            config: ItemConfigType::Int { min: 0, max: 5, default: 3 },
        },
        ItemConfig {
            name: "c1",
            title: locale!(zh_cn: "一命效果生效", en: "C1 Effect Active"),
            config: ItemConfigType::Bool { default: false },
        },
        ItemConfig {
            name: "c2",
            title: locale!(zh_cn: "二命效果生效", en: "C2 Effect Active"),
            config: ItemConfigType::Bool { default: false },
        },
        ItemConfig {
            name: "c6",
            title: locale!(zh_cn: "六命效果生效", en: "C6 Effect Active"),
            config: ItemConfigType::Bool { default: false },
        },
        ItemConfig {
            name: "rate",
            title: locale!(zh_cn: "基础伤害提升应用比例", en: "Base DMG Bonus Apply Ratio"),
            config: ItemConfigType::Float { min: 0.0, max: 1.0, default: 1.0 },
        },
    ]);

    fn create<A: Attribute>(config: &BuffConfig) -> Box<dyn Buff<A>> {
        let (em, core_mode, beacons, c1, c2, c6, rate) = match *config {
            BuffConfig::MityaTalent { em, core_mode, beacons, c1, c2, c6, rate } => (em, core_mode, beacons, c1, c2, c6, rate),
            _ => (1000.0, 1, 3, false, false, false, 1.0),
        };
        Box::new(BuffMityaTalent { em, core_mode, beacons, c1, c2, c6, rate })
    }
}
