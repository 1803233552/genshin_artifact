use crate::attribute::{Attribute, AttributeName};
use crate::character::character_common_data::CharacterCommonData;
use crate::common::i18n::locale;
use crate::common::item_config_type::{ItemConfig, ItemConfigType};
use crate::common::WeaponType;
use crate::weapon::weapon_common_data::WeaponCommonData;
use crate::weapon::weapon_effect::WeaponEffect;
use crate::weapon::weapon_static_data::WeaponStaticData;
use crate::weapon::weapon_trait::WeaponTrait;
use crate::weapon::{WeaponConfig, WeaponName};
use crate::weapon::weapon_base_atk::WeaponBaseATKFamily;
use crate::weapon::weapon_sub_stat::WeaponSubStatFamily;

pub struct NightweaversLookingGlassEffect {
    pub northernmost_runo_active: bool,  // 终北圣言激活
    pub crescent_verse_active: bool,     // 朔月诗篇激活
}

impl<A: Attribute> WeaponEffect<A> for NightweaversLookingGlassEffect {
    fn apply(&self, data: &WeaponCommonData, attribute: &mut A) {
        let refine = data.refine as f64;

        // 单独激活终北圣言或朔月诗篇:元素精通+60/75/90/105/120
        if self.northernmost_runo_active || self.crescent_verse_active {
            let em_bonus = refine * 15.0 + 45.0;
            
            if self.northernmost_runo_active {
                attribute.set_value_by(AttributeName::ElementalMastery, "终北圣言", em_bonus);
            }
            if self.crescent_verse_active {
                attribute.set_value_by(AttributeName::ElementalMastery, "朔月诗篇", em_bonus);
            }
        }

        // 两个效果同时激活时:反应伤害提升
        if self.northernmost_runo_active && self.crescent_verse_active {
            // 绽放反应伤害提升: 120%/150%/180%/210%/240%
            let bloom_bonus = refine * 0.30 + 0.90;
            attribute.set_value_by(AttributeName::EnhanceBloom, "千年的祷咏歌", bloom_bonus);
            
            // 超绽放、烈绽放反应伤害提升: 80%/100%/120%/140%/160%
            let hyperbloom_burgeon_bonus = refine * 0.20 + 0.60;
            attribute.set_value_by(AttributeName::EnhanceHyperbloom, "千年的祷咏歌", hyperbloom_burgeon_bonus);
            attribute.set_value_by(AttributeName::EnhanceBurgeon, "千年的祷咏歌", hyperbloom_burgeon_bonus);
            
            // 月绽放反应伤害提升: 40%/50%/60%/70%/80%
            let moonbloom_bonus = refine * 0.10 + 0.30;
            attribute.set_value_by(AttributeName::EnhanceMoonbloom, "千年的祷咏歌", moonbloom_bonus);
        }
    }
}

pub struct NightweaversLookingGlass;

impl WeaponTrait for NightweaversLookingGlass {
    const META_DATA: WeaponStaticData = WeaponStaticData {
        name: WeaponName::NightweaversLookingGlass,
        internal_name: "Catalyst_Linnunrata",
        weapon_type: WeaponType::Catalyst,
        weapon_sub_stat: Some(WeaponSubStatFamily::EM58),
        weapon_base: WeaponBaseATKFamily::ATK542,
        star: 5,
        #[cfg(not(target_family = "wasm"))]
        effect: Some(crate::common::i18n::locale!(
            zh_cn: "元素战技造成水元素或草元素伤害时，装备者获得「终北圣言」效果：元素精通提升<span style=\"color: #409EFF;\">60-75-90-105-120</span>点，持续4.5秒；队伍中附近的角色触发月绽放反应时，装备者获得「朔月诗篇」效果：元素精通提升<span style=\"color: #409EFF;\">60-75-90-105-120</span>点，持续10秒；「终北圣言」效果与「朔月诗篇」效果同时存在时，队伍中附近的所有角色触发的绽放反应造成的伤害提升<span style=\"color: #409EFF;\">120%-150%-180%-210%-240%</span>，超绽放、烈绽放反应造成的伤害提升<span style=\"color: #409EFF;\">80%-100%-120%-140%-160%</span>，月绽放反应伤害提升<span style=\"color: #409EFF;\">40%-50%-60%-70%-80%</span>，该效果无法叠加。装备者处于队伍后台时也能触发效果。",
            en: "When the equipping character deals Hydro or Dendro DMG with their Elemental Skill, they will gain the Northernmost Runo effect: Elemental Mastery is increased by <span style=\"color: #409EFF;\">60-75-90-105-120</span> for 4.5s. When a character in the party triggers a Lunar-Bloom reaction, the equipping character will gain the Crescent Verse effect: Elemental Mastery is increased by <span style=\"color: #409EFF;\">60-75-90-105-120</span> for 10s. When the Northernmost Runo and Crescent Verse effects are both active, all characters in the party's nearby will have the DMG dealt by the Bloom reaction they trigger increased by <span style=\"color: #409EFF;\">120%-150%-180%-210%-240%</span>, the DMG dealt by Hyperbloom and Burgeon reactions increased by <span style=\"color: #409EFF;\">80%-100%-120%-140%-160%</span>, and the DMG dealt by Lunar-Bloom reactions increased by <span style=\"color: #409EFF;\">40%-50%-60%-70%-80%</span>. This effect cannot stack. This effect can be triggered when the equipping character is not the active character."
        )),
        #[cfg(not(target_family = "wasm"))]
        name_locale: crate::common::i18n::locale!(
            zh_cn: "纺夜天镜",
            en: "Nightweaver's Looking Glass"
        )
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG_DATA: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "northernmost_runo_active",
            title: locale!(
                zh_cn: "「终北圣言」激活",
                en: "Northernmost Runo Active",
            ),
            config: ItemConfigType::Bool { default: true },
        },
        ItemConfig {
            name: "crescent_verse_active",
            title: locale!(
                zh_cn: "「朔月诗篇」激活",
                en: "Crescent Verse Active"
            ),
            config: ItemConfigType::Bool { default: true },
        }
    ]);

    fn get_effect<A: Attribute>(character: &CharacterCommonData, config: &WeaponConfig) -> Option<Box<dyn WeaponEffect<A>>> {
        let (northernmost_runo_active, crescent_verse_active) = match *config {
            WeaponConfig::NightweaversLookingGlass { northernmost_runo_active, crescent_verse_active } => (northernmost_runo_active, crescent_verse_active),
            _ => (false, false)
        };

        Some(Box::new(NightweaversLookingGlassEffect {
            northernmost_runo_active,
            crescent_verse_active,
        }))
    }
}
