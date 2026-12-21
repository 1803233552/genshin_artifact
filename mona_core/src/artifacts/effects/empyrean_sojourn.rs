use crate::artifacts::artifact_trait::{ArtifactMetaData, ArtifactTrait};
use crate::artifacts::{ArtifactSetName, effect_config::ArtifactEffectConfig};
use crate::artifacts::effect::ArtifactEffect;
use crate::attribute::{Attribute, AttributeName};
use crate::character::character_common_data::CharacterCommonData;
use crate::common::item_config_type::{ItemConfig, ItemConfigType};

pub struct EmpyreanSojournEffect {
    pub rate: f64,
    pub qixuan: bool,
}

impl<A: Attribute> ArtifactEffect<A> for EmpyreanSojournEffect {
    fn effect2(&self, attribute: &mut A) {
        attribute.set_value_by(AttributeName::Recharge, "遥天奉翠华引2", 0.20);
    }

    fn effect4(&self, attribute: &mut A) {
        attribute.set_value_by(AttributeName::BonusElementalSkill, "遥天奉翠华引4（元素战技）", 0.25);
        attribute.set_value_by(AttributeName::BonusElementalBurst, "遥天奉翠华引4（元素爆发）", 0.25);
        if self.qixuan {
            // 队伍中附近的启玄角色所有元素伤害加成提高 30%，持续 10 秒。
            let bonus = 0.30 * self.rate;
            attribute.set_value_by(AttributeName::BonusElectro, "遥天奉翠华引4：启玄（雷）", bonus);
            attribute.set_value_by(AttributeName::BonusPyro, "遥天奉翠华引4：启玄（火）", bonus);
            attribute.set_value_by(AttributeName::BonusHydro, "遥天奉翠华引4：启玄（水）", bonus);
            attribute.set_value_by(AttributeName::BonusAnemo, "遥天奉翠华引4：启玄（风）", bonus);
            attribute.set_value_by(AttributeName::BonusCryo, "遥天奉翠华引4：启玄（冰）", bonus);
            attribute.set_value_by(AttributeName::BonusGeo, "遥天奉翠华引4：启玄（岩）", bonus);
            attribute.set_value_by(AttributeName::BonusDendro, "遥天奉翠华引4：启玄（草）", bonus);
        }
    }
}

pub struct EmpyreanSojourn;

impl ArtifactTrait for EmpyreanSojourn {
    fn create_effect<A: Attribute>(config: &ArtifactEffectConfig, _common: &CharacterCommonData) -> Box<dyn ArtifactEffect<A>> {
        Box::new(EmpyreanSojournEffect {
            rate: config.config_empyrean_sojourn.rate,
            qixuan: config.config_empyrean_sojourn.qixuan,
        })
    }

    #[cfg(not(target_family = "wasm"))]
    const META_DATA: ArtifactMetaData = ArtifactMetaData {
        name: ArtifactSetName::EmpyreanSojourn,
        name_mona: "EmpyreanSojourn",
        name_locale: crate::common::i18n::locale!(zh_cn: "遥天奉翠华引", en: "Empyrean Sojourn"),
        flower: Some(crate::common::i18n::locale!(zh_cn: "尘露一捻", en: "Blossom of the Ephemeral Dawn")),
        feather: Some(crate::common::i18n::locale!(zh_cn: "清溪拾羽", en: "Plume of the Crystal Rill")),
        sand: Some(crate::common::i18n::locale!(zh_cn: "玉漏眠迟", en: "Sundial of the Lingering Hours")),
        goblet: Some(crate::common::i18n::locale!(zh_cn: "韶景倾杯", en: "Goblet of Vernal Splendor")),
        head: Some(crate::common::i18n::locale!(zh_cn: "晴云选冠", en: "Circlet of the Sunlit Firmament")),
        star: (5, 5),
        effect1: None,
        effect2: Some(crate::common::i18n::locale!(zh_cn: "元素充能效率提高20%。", en: "Energy Recharge +20%.")),
        effect3: None,
        effect4: Some(crate::common::i18n::locale!(
            zh_cn: "装备者的元素战技与元素爆发造成的伤害提升25%。装备者的元素战技或元素爆发命中敌人时，队伍中附近的启玄角色所有元素伤害加成提高30%，持续10秒；装备者处于队伍后台时，依然能触发该效果。同名圣遗物套装产生的伤害加成效果无法叠加。",
            en: "Increases the equipping character's Elemental Skill and Elemental Burst DMG by 25%. Nearby Enlightened party members gain a 30% All Elemental DMG Bonus for 10s when the equipping character's Elemental Skill or Elemental Burst hits an opponent. This effect can trigger even when the equipping character is off-field. DMG bonuses from Artifact Sets with the same name do not stack."
        )),
        effect5: None,
        internal_id: 15050,
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG4: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "qixuan",
            title: crate::common::i18n::locale!(zh_cn: "装备者为启玄角色（获得30%全元素加成）", en: "Equipping Character is Enlightened (30% All Elemental DMG Bonus)"),
            config: ItemConfigType::Bool { default: false },
        },
        ItemConfig {
            name: "rate",
            title: crate::common::i18n::locale!(zh_cn: "启玄加成应用比例", en: "Enlightened Bonus Apply Ratio"),
            config: ItemConfigType::Float { min: 0.0, max: 1.0, default: 1.0 },
        },
    ]);
}
