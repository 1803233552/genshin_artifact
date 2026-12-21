use crate::attribute::{Attribute, AttributeCommon, AttributeName};
use crate::character::character_common_data::CharacterCommonData;
use crate::character::character_sub_stat::CharacterSubStatFamily;
use crate::character::macros::{damage_enum, skill_map};
use crate::character::skill_config::CharacterSkillConfig;
use crate::character::traits::{CharacterSkillMap, CharacterSkillMapItem, CharacterTrait};
use crate::character::{CharacterConfig, CharacterName, CharacterStaticData};
use crate::common::i18n::{charged_dmg, hit_n_dmg, locale, plunging_dmg};
use crate::common::item_config_type::{ItemConfig, ItemConfigType};
use crate::common::{ChangeAttribute, Element, SkillType, WeaponType};
use crate::damage::damage_builder::DamageBuilder;
use crate::damage::DamageContext;
use crate::target_functions::target_functions::cryo::AnastasyaDefaultTargetFunction;
use crate::target_functions::TargetFunction;
use crate::team::TeamQuantization;
use crate::weapon::weapon_common_data::WeaponCommonData;

pub struct AnastasyaSkillType {
    pub normal_dmg1: [f64; 15],
    pub normal_dmg2: [f64; 15],
    pub normal_dmg3: [f64; 15],
    pub normal_dmg4: [f64; 15],
    pub normal_dmg5: [f64; 15],
    pub charged_aimed: [f64; 15],
    pub charged_full: [f64; 15],
    pub plunging_dmg: [f64; 15],
    pub plunging_low: [f64; 15],
    pub plunging_high: [f64; 15],
    pub skill_tap: [f64; 15],
    pub skill_hold: [f64; 15],
    pub crown_dmg: [f64; 15],
    pub crown_conduct: [f64; 15],
    pub crown_swirl: [f64; 15],
    pub spear1: [f64; 15],
    pub spear2: [f64; 15],
    pub spear3: [f64; 15],
    pub spear4: [f64; 15],
    pub spear5: [f64; 15],
    pub spear1_conduct: [f64; 15],
    pub spear1_swirl: [f64; 15],
    pub spear2_conduct: [f64; 15],
    pub spear2_swirl: [f64; 15],
    pub spear3_conduct: [f64; 15],
    pub spear3_swirl: [f64; 15],
    pub spear4_conduct: [f64; 15],
    pub spear4_swirl: [f64; 15],
    pub spear5_conduct: [f64; 15],
    pub spear5_swirl: [f64; 15],
    pub burst_mercy: [f64; 15],
    pub burst_mercy_buff: [f64; 15],
    pub mercy_crown_conduct: [f64; 15],
    pub mercy_crown_swirl: [f64; 15],
    pub release_conduct: [f64; 15],
    pub release_swirl: [f64; 15],
    pub burst_glory_conduct: [f64; 15],
    pub burst_glory_swirl: [f64; 15],
    pub slam_dmg: [f64; 15],
    pub slam1_conduct: [f64; 15],
    pub slam1_swirl: [f64; 15],
    pub slam2_conduct: [f64; 15],
    pub slam2_swirl: [f64; 15],
    pub slam3_conduct: [f64; 15],
    pub slam3_swirl: [f64; 15],
}

pub const ANASTASYA_SKILL: AnastasyaSkillType = AnastasyaSkillType {
    normal_dmg1: [0.396193, 0.428442, 0.46069, 0.506759, 0.539007, 0.575862, 0.626538, 0.677214, 0.72789, 0.783173, 0.838456, 0.893739, 0.949021, 1.004304, 1.059587],
    normal_dmg2: [0.402936, 0.435733, 0.46853, 0.515383, 0.54818, 0.585662, 0.637201, 0.688739, 0.740277, 0.796501, 0.852725, 0.908948, 0.965172, 1.021395, 1.077619],
    normal_dmg3: [0.25247, 0.27302, 0.29357, 0.322927, 0.343477, 0.366962, 0.399255, 0.431548, 0.463841, 0.499069, 0.534297, 0.569526, 0.604754, 0.639983, 0.675211],
    normal_dmg4: [0.18318, 0.19809, 0.213, 0.2343, 0.24921, 0.26625, 0.28968, 0.31311, 0.33654, 0.3621, 0.38766, 0.41322, 0.43878, 0.46434, 0.4899],
    normal_dmg5: [0.657135, 0.710622, 0.76411, 0.840521, 0.894009, 0.955137, 1.03919, 1.123242, 1.207294, 1.298987, 1.39068, 1.482373, 1.574067, 1.66576, 1.757453],
    charged_aimed: [0.4386, 0.4743, 0.51, 0.561, 0.5967, 0.6375, 0.6936, 0.7497, 0.8058, 0.867, 0.9282, 0.9894, 1.0506, 1.1118, 1.173],
    charged_full: [1.24, 1.333, 1.426, 1.55, 1.643, 1.736, 1.86, 1.984, 2.108, 2.232, 2.356, 2.48, 2.635, 2.79, 2.945],
    plunging_dmg: [0.568288, 0.614544, 0.6608, 0.72688, 0.773136, 0.826, 0.898688, 0.971376, 1.044064, 1.12336, 1.202656, 1.281952, 1.361248, 1.440544, 1.51984],
    plunging_low: [1.136335, 1.228828, 1.32132, 1.453452, 1.545944, 1.65165, 1.796995, 1.94234, 2.087686, 2.246244, 2.404802, 2.563361, 2.721919, 2.880478, 3.039036],
    plunging_high: [1.419344, 1.534872, 1.6504, 1.81544, 1.930968, 2.063, 2.244544, 2.426088, 2.607632, 2.80568, 3.003728, 3.201776, 3.399824, 3.597872, 3.79592],
    skill_tap: [1.182, 1.27065, 1.3593, 1.4775, 1.56615, 1.6548, 1.773, 1.8912, 2.0094, 2.1276, 2.2458, 2.364, 2.51175, 2.6595, 2.80725],
    skill_hold: [1.576, 1.6942, 1.8124, 1.97, 2.0882, 2.2064, 2.364, 2.5216, 2.6792, 2.8368, 2.9944, 3.152, 3.349, 3.546, 3.743],
    crown_dmg: [0.64, 0.688, 0.736, 0.8, 0.848, 0.896, 0.96, 1.024, 1.088, 1.152, 1.216, 1.28, 1.36, 1.44, 1.52],
    crown_conduct: [0.336, 0.3612, 0.3864, 0.42, 0.4452, 0.4704, 0.504, 0.5376, 0.5712, 0.6048, 0.6384, 0.672, 0.714, 0.756, 0.798],
    crown_swirl: [0.504, 0.5418, 0.5796, 0.63, 0.6678, 0.7056, 0.756, 0.8064, 0.8568, 0.9072, 0.9576, 1.008, 1.071, 1.134, 1.197],
    spear1: [0.626984, 0.674008, 0.721032, 0.78373, 0.830754, 0.877778, 0.940476, 1.003174, 1.065873, 1.128571, 1.19127, 1.253968, 1.332341, 1.410714, 1.489087],
    spear2: [0.328488, 0.353125, 0.377761, 0.41061, 0.435247, 0.459883, 0.492732, 0.525581, 0.55843, 0.591278, 0.624127, 0.656976, 0.698037, 0.739098, 0.780159],
    spear3: [0.797496, 0.857308, 0.91712, 0.99687, 1.056682, 1.116494, 1.196244, 1.275994, 1.355743, 1.435493, 1.515242, 1.594992, 1.694679, 1.794366, 1.894053],
    spear4: [0.294176, 0.316239, 0.338302, 0.36772, 0.389783, 0.411846, 0.441264, 0.470682, 0.500099, 0.529517, 0.558934, 0.588352, 0.625124, 0.661896, 0.698668],
    spear5: [0.354328, 0.380903, 0.407477, 0.44291, 0.469485, 0.496059, 0.531492, 0.566925, 0.602358, 0.63779, 0.673223, 0.708656, 0.752947, 0.797238, 0.841529],
    spear1_conduct: [0.433362, 0.465864, 0.498366, 0.541702, 0.574204, 0.606706, 0.650042, 0.693379, 0.736715, 0.780051, 0.823387, 0.866723, 0.920893, 0.975064, 1.029234],
    spear1_swirl: [0.650042, 0.698796, 0.747549, 0.812553, 0.861306, 0.910059, 0.975064, 1.040068, 1.105072, 1.170076, 1.235081, 1.300085, 1.38134, 1.462595, 1.543851],
    spear2_conduct: [0.454093, 0.48815, 0.522207, 0.567616, 0.601673, 0.63573, 0.681139, 0.726548, 0.771958, 0.817367, 0.862776, 0.908186, 0.964947, 1.021709, 1.07847],
    spear2_swirl: [0.681139, 0.732225, 0.78331, 0.851424, 0.902509, 0.953595, 1.021709, 1.089823, 1.157937, 1.226051, 1.294164, 1.362278, 1.447421, 1.532563, 1.617706],
    spear3_conduct: [0.551219, 0.592561, 0.633902, 0.689024, 0.730365, 0.771707, 0.826829, 0.881951, 0.937073, 0.992195, 1.047316, 1.102438, 1.171341, 1.240243, 1.309146],
    spear3_swirl: [0.826829, 0.888841, 0.950853, 1.033536, 1.095548, 1.15756, 1.240243, 1.322926, 1.405609, 1.488292, 1.570975, 1.653658, 1.757011, 1.860365, 1.963718],
    spear4_conduct: [0.630021, 0.677273, 0.724525, 0.787527, 0.834778, 0.88203, 0.945032, 1.008034, 1.071036, 1.134038, 1.197041, 1.260043, 1.338795, 1.417548, 1.496301],
    spear4_swirl: [0.945032, 1.015909, 1.086787, 1.18129, 1.252167, 1.323045, 1.417548, 1.512051, 1.606554, 1.701058, 1.795561, 1.890064, 2.008193, 2.126322, 2.244451],
    spear5_conduct: [0.768709, 0.826363, 0.884016, 0.960887, 1.01854, 1.076193, 1.153064, 1.229935, 1.306806, 1.383677, 1.460548, 1.537419, 1.633507, 1.729596, 1.825685],
    spear5_swirl: [1.153064, 1.239544, 1.326024, 1.44133, 1.52781, 1.61429, 1.729596, 1.844902, 1.960209, 2.075515, 2.190822, 2.306128, 2.450261, 2.594394, 2.738527],
    burst_mercy: [2.004, 2.1543, 2.3046, 2.505, 2.6553, 2.8056, 3.006, 3.2064, 3.4068, 3.6072, 3.8076, 4.008, 4.2585, 4.509, 4.7595],
    burst_mercy_buff: [0.165, 0.18, 0.195, 0.21, 0.225, 0.24, 0.255, 0.27, 0.285, 0.3, 0.318, 0.336, 0.354, 0.372, 0.39],
    mercy_crown_conduct: [0.112, 0.1204, 0.1288, 0.14, 0.1484, 0.1568, 0.168, 0.1792, 0.1904, 0.2016, 0.2128, 0.224, 0.238, 0.252, 0.266],
    mercy_crown_swirl: [0.168, 0.1806, 0.1932, 0.21, 0.2226, 0.2352, 0.252, 0.2688, 0.2856, 0.3024, 0.3192, 0.336, 0.357, 0.378, 0.399],
    release_conduct: [2.226667, 2.393667, 2.560667, 2.783333, 2.950333, 3.117333, 3.34, 3.562667, 3.785333, 4.008, 4.230667, 4.453333, 4.731667, 5.01, 5.288333],
    release_swirl: [3.34, 3.5905, 3.841, 4.175, 4.4255, 4.676, 5.01, 5.344, 5.678, 6.012, 6.346, 6.68, 7.0975, 7.515, 7.9325],
    burst_glory_conduct: [3.117333, 3.351133, 3.584933, 3.896667, 4.130467, 4.364267, 4.676, 4.987733, 5.299467, 5.6112, 5.922933, 6.234667, 6.624333, 7.014, 7.403667],
    burst_glory_swirl: [4.676, 5.0267, 5.3774, 5.845, 6.1957, 6.5464, 7.014, 7.4816, 7.9492, 8.4168, 8.8844, 9.352, 9.9365, 10.521, 11.1055],
    slam_dmg: [0.2672, 0.28724, 0.30728, 0.334, 0.35404, 0.37408, 0.4008, 0.42752, 0.45424, 0.48096, 0.50768, 0.5344, 0.5678, 0.6012, 0.6346],
    slam1_conduct: [0.668, 0.7181, 0.7682, 0.835, 0.8851, 0.9352, 1.002, 1.0688, 1.1356, 1.2024, 1.2692, 1.336, 1.4195, 1.503, 1.5865],
    slam1_swirl: [1.002, 1.07715, 1.1523, 1.2525, 1.32765, 1.4028, 1.503, 1.6032, 1.7034, 1.8036, 1.9038, 2.004, 2.12925, 2.2545, 2.37975],
    slam2_conduct: [1.113333, 1.196833, 1.280333, 1.391667, 1.475167, 1.558667, 1.67, 1.781333, 1.892667, 2.004, 2.115333, 2.226667, 2.365833, 2.505, 2.644167],
    slam2_swirl: [1.67, 1.79525, 1.9205, 2.0875, 2.21275, 2.338, 2.505, 2.672, 2.839, 3.006, 3.173, 3.34, 3.54875, 3.7575, 3.96625],
    slam3_conduct: [1.558667, 1.675567, 1.792467, 1.948333, 2.065233, 2.182133, 2.338, 2.493867, 2.649733, 2.8056, 2.961467, 3.117333, 3.312167, 3.507, 3.701833],
    slam3_swirl: [2.338, 2.51335, 2.6887, 2.9225, 3.09785, 3.2732, 3.507, 3.7408, 3.9746, 4.2084, 4.4422, 4.676, 4.96825, 5.2605, 5.55275],
};

damage_enum!(
    AnastasyaDamageEnum
    Normal1
    Normal2
    Normal3
    Normal4
    Normal5
    ChargedAimed
    ChargedFull
    Plunging
    PlungingLow
    PlungingHigh
    SkillTap
    SkillHold
    Crown
    CrownStellarConduct
    CrownStellarSwirl
    Spear1
    Spear2
    Spear3
    Spear4
    Spear5
    Spear1StellarConduct
    Spear1StellarSwirl
    Spear2StellarConduct
    Spear2StellarSwirl
    Spear3StellarConduct
    Spear3StellarSwirl
    Spear4StellarConduct
    Spear4StellarSwirl
    Spear5StellarConduct
    Spear5StellarSwirl
    BurstMercy
    MercyCrownStellarConduct
    MercyCrownStellarSwirl
    ReleaseStellarConduct
    ReleaseStellarSwirl
    BurstGloryStellarConduct
    BurstGloryStellarSwirl
    Slam
    Slam1StellarConduct
    Slam1StellarSwirl
    Slam2StellarConduct
    Slam2StellarSwirl
    Slam3StellarConduct
    Slam3StellarSwirl
    C6ReleaseStellarConduct
    C6ReleaseStellarSwirl
    C6Slam3StellarConduct
    C6Slam3StellarSwirl
);

impl AnastasyaDamageEnum {
    pub fn get_skill_type(&self) -> SkillType {
        use AnastasyaDamageEnum::*;
        match *self {
            Normal1 | Normal2 | Normal3 | Normal4 | Normal5 => SkillType::NormalAttack,
            ChargedAimed | ChargedFull => SkillType::ChargedAttack,
            Plunging => SkillType::PlungingAttackInAction,
            PlungingLow | PlungingHigh => SkillType::PlungingAttackOnGround,
            Spear1 | Spear2 | Spear3 | Spear4 | Spear5
            | Spear1StellarConduct | Spear1StellarSwirl
            | Spear2StellarConduct | Spear2StellarSwirl
            | Spear3StellarConduct | Spear3StellarSwirl
            | Spear4StellarConduct | Spear4StellarSwirl
            | Spear5StellarConduct | Spear5StellarSwirl => SkillType::NormalAttack,
            SkillTap | SkillHold | Crown | CrownStellarConduct | CrownStellarSwirl
            | ReleaseStellarConduct | ReleaseStellarSwirl
            | Slam | Slam1StellarConduct | Slam1StellarSwirl
            | Slam2StellarConduct | Slam2StellarSwirl
            | Slam3StellarConduct | Slam3StellarSwirl
            | C6ReleaseStellarConduct | C6ReleaseStellarSwirl
            | C6Slam3StellarConduct | C6Slam3StellarSwirl => SkillType::ElementalSkill,
            _ => SkillType::ElementalBurst,
        }
    }

    pub fn get_element(&self) -> Element {
        use AnastasyaDamageEnum::*;
        match *self {
            Normal1 | Normal2 | Normal3 | Normal4 | Normal5 | ChargedAimed
            | Plunging | PlungingLow | PlungingHigh => Element::Physical,
            _ => Element::Cryo,
        }
    }
}

pub struct AnastasyaEffect {
    pub e_mode: usize,
    pub radiance_mode: usize,
    pub q_active: bool,
    pub seal_active: bool,
    pub team_cryo_count: usize,
    pub team_other_count: usize,
    pub constellation: usize,
    pub element: Element,
    pub burst_level: usize,
    pub has_talent1: bool,
    pub has_talent2: bool,
}

impl<A: Attribute> ChangeAttribute<A> for AnastasyaEffect {
    fn change_attribute(&self, attribute: &mut A) {
        let glory_mode = self.e_mode == 2;
        attribute.set_value_by(
            AttributeName::AnastasyaGloryMode,
            "安娜丝塔夏荣耀加护状态",
            if glory_mode { 1.0 } else { 0.0 },
        );
        // 荣勋与元素战技绑定：无论点按E还是长按E，只要施放了E就会获得荣勋。
        let e_active = self.e_mode > 0;

        // 星耀祝礼·无染复临：辉映·星超导状态下超导转为星超导并提升星超导基础伤害；
        // 辉映·星扩散状态下冰扩散转为星扩散并提升星扩散基础伤害；无辉映状态时不生效。
        // 每 100 ATK +0.7%，上限 14%。
        let stellar_base_target = match self.radiance_mode {
            1 => Some(AttributeName::EnhanceStellarConductBase),
            2 => Some(AttributeName::EnhanceStellarSwirlBase),
            _ => None,
        };
        if let Some(target) = stellar_base_target {
            attribute.add_edge1(
                AttributeName::ATK,
                target,
                Box::new(|atk, _| (atk / 100.0 * 0.007).min(0.14)),
                Box::new(|grad, atk, _| {
                    let g = if atk / 100.0 * 0.007 >= 0.14 { 0.0 } else { grad * 0.007 / 100.0 };
                    (g, 0.0)
                }),
                "安娜丝塔夏天赋：星耀祝礼·无染复临",
            );
        }

        if self.has_talent2 {
            // 未挽的悼亡：星扩散反应的基础反应系数提升 10%（直伤星扩散与反应星扩散·风/冰均生效）。
            attribute.set_value_by(AttributeName::StellarSwirlBaseMultiplier, "安娜丝塔夏天赋：未挽的悼亡", 0.10);
        }

        if self.has_talent1 && e_active {
            // 煌夜的明威：荣勋使队伍暴击伤害提升 12%；四命提升至 130%。
            // 一命：持有者若为冰元素，攻击力 +15%，其他元素 +60 精通；四命同样提升至 130%。
            let cd_mult = if self.constellation >= 4 { 1.3 } else { 1.0 };
            let cryo_total = self.team_cryo_count.clamp(1, 5);
            let other_total = self.team_other_count.min(4).min(5usize.saturating_sub(cryo_total));
            let cryo_allies = cryo_total - 1;
            let other_allies = other_total;

            // 荣耀加护 + 元素爆发封存队友（永夜将明）：女皇获得被封印队友荣勋的复制值。
            let (copy_cryo, copy_other) = if self.seal_active && glory_mode {
                (cryo_allies, other_allies)
            } else {
                (0, 0)
            };

            // 慈爱加护 + 元素爆发封存自己（致新世界）：0命女皇自身荣勋被均分出去，暴伤归 0；
            // 1命女皇保留自身荣勋（暴伤 12% + 攻击 15%），均分份 ×300% 由队友获得。
            let self_sealed_c0 = self.seal_active && !glory_mode && self.constellation == 0;
            let own_cd_multiplier = if self_sealed_c0 {
                0.0
            } else {
                1.0 + (copy_cryo + copy_other) as f64
            };
            attribute.set_value_by(
                AttributeName::CriticalDamageBase,
                "安娜丝塔夏天赋：煌夜的明威（荣勋）",
                0.12 * cd_mult * own_cd_multiplier,
            );
            if self.constellation >= 1 {
                // 自身作为冰元素角色持有荣勋：攻击力 +15%；被封存的冰元素队友各再提供一份 +15%。
                attribute.add_atk_percentage(
                    "安娜丝塔夏一命：致往年，致未曾止熄的心",
                    0.15 * cd_mult * (1 + copy_cryo) as f64,
                );
                if copy_other > 0 {
                    attribute.set_value_by(
                        AttributeName::ElementalMastery,
                        "安娜丝塔夏一命：致往年，致未曾止熄的心（封存队友精通）",
                        60.0 * cd_mult * copy_other as f64,
                    );
                }
            }
        }

        if self.q_active && !glory_mode {
            // 致新世界：队伍中附近所有角色造成的星烁反应伤害提升。
            let idx = self.burst_level.clamp(1, 15) - 1;
            attribute.set_value_by(
                AttributeName::EnhanceStellarGlimmerReaction,
                "安娜丝塔夏元素爆发：致新世界",
                ANASTASYA_SKILL.burst_mercy_buff[idx],
            );
        }

        if self.constellation >= 2 && e_active {
            if !glory_mode {
                attribute.set_value_by(AttributeName::CriticalDamageStellarConduct, "安娜丝塔夏二命：致严冬，致同饮苦寒的人", 0.50);
                attribute.set_value_by(AttributeName::CriticalDamageStellarSwirl, "安娜丝塔夏二命：致严冬，致同饮苦寒的人", 0.50);
            }
            attribute.set_value_by(AttributeName::ElevateStellarGlimmerReaction, "安娜丝塔夏二命：致严冬，致同饮苦寒的人", 0.05);
        }

        if self.constellation >= 6 && e_active {
            // 六命：慈爱 → 全队星烁反应伤害擢升 10%；荣耀 → 自身造成的星烁反应伤害擢升 20%。
            let v = if glory_mode { 0.20 } else { 0.10 };
            attribute.set_value_by(AttributeName::ElevateStellarGlimmerReaction, "安娜丝塔夏六命：仰望吧，无垢的黎明将升", v);
        }
    }
}

pub struct Anastasya;

impl CharacterTrait for Anastasya {
    const STATIC_DATA: CharacterStaticData = CharacterStaticData {
        name: CharacterName::Anastasya,
        internal_name: "Anastasya",
        name_locale: locale!(zh_cn: "安娜丝塔夏", en: "Anastasya"),
        element: Element::Cryo,
        hp: [991.0, 2572.0, 3422.0, 5120.0, 5724.0, 6586.0, 7391.0, 8262.0, 8866.0, 9744.0, 10348.0, 11236.0, 11840.0, 12736.0, 13641.0],
        atk: [27.74, 71.96, 95.75, 143.28, 160.18, 184.29, 206.82, 231.18, 248.08, 272.66, 289.56, 314.42, 331.32, 356.37, 436.56],
        def: [61.0, 157.0, 209.0, 313.0, 350.0, 403.0, 452.0, 505.0, 542.0, 596.0, 633.0, 687.0, 724.0, 779.0, 834.0],
        sub_stat: CharacterSubStatFamily::CriticalDamage384,
        weapon_type: WeaponType::Bow,
        star: 5,
        skill_name1: locale!(zh_cn: "普通攻击·长冬破晓", en: "Normal Attack: The Dawn Beyond the Everwinter"),
        skill_name2: locale!(zh_cn: "极星圣裁", en: "Polestar's Divine Judgment"),
        skill_name3: locale!(zh_cn: "致新世界", en: "To the New World"),
    };
    type SkillType = AnastasyaSkillType;
    const SKILL: Self::SkillType = ANASTASYA_SKILL;
    type DamageEnumType = AnastasyaDamageEnum;
    type RoleEnum = ();

    #[cfg(not(target_family = "wasm"))]
    const SKILL_MAP: CharacterSkillMap = CharacterSkillMap {
        skill1: skill_map!(
            AnastasyaDamageEnum
            Normal1 hit_n_dmg!(1)
            Normal2 hit_n_dmg!(2)
            Normal3 hit_n_dmg!(3)
            Normal4 hit_n_dmg!(4)
            Normal5 hit_n_dmg!(5)
            ChargedAimed charged_dmg!("shoot1")
            ChargedFull charged_dmg!("shoot2")
            Plunging plunging_dmg!(1)
            PlungingLow plunging_dmg!(2)
            PlungingHigh plunging_dmg!(3)
        ),
        skill2: skill_map!(
            AnastasyaDamageEnum
            SkillTap locale!(zh_cn: "点按技能伤害", en: "Tap Skill DMG")
            SkillHold locale!(zh_cn: "长按技能伤害", en: "Hold Skill DMG")
            Crown locale!(zh_cn: "苍星圣冕冰元素伤害", en: "Star Crown Cryo DMG")
            CrownStellarConduct locale!(zh_cn: "苍星圣冕·星超导伤害", en: "Star Crown Stellar-Conduct DMG")
            CrownStellarSwirl locale!(zh_cn: "苍星圣冕·星扩散伤害", en: "Star Crown Stellar Swirl DMG")
            Spear1 locale!(zh_cn: "圣佑之枪一段冰元素伤害", en: "Sanctified Lance 1-Hit Cryo DMG")
            Spear2 locale!(zh_cn: "圣佑之枪二段冰元素伤害 (2段)", en: "Sanctified Lance 2-Hit Cryo DMG (2 hits)")
            Spear3 locale!(zh_cn: "圣佑之枪三段冰元素伤害", en: "Sanctified Lance 3-Hit Cryo DMG")
            Spear4 locale!(zh_cn: "圣佑之枪四段冰元素伤害 (3段)", en: "Sanctified Lance 4-Hit Cryo DMG (3 hits)")
            Spear5 locale!(zh_cn: "圣佑之枪五段冰元素伤害 (3段)", en: "Sanctified Lance 5-Hit Cryo DMG (3 hits)")
            Spear1StellarConduct locale!(zh_cn: "圣佑之枪一段·星超导伤害", en: "Sanctified Lance 1-Hit Stellar-Conduct DMG")
            Spear1StellarSwirl locale!(zh_cn: "圣佑之枪一段·星扩散伤害", en: "Sanctified Lance 1-Hit Stellar Swirl DMG")
            Spear2StellarConduct locale!(zh_cn: "圣佑之枪二段·星超导伤害", en: "Sanctified Lance 2-Hit Stellar-Conduct DMG")
            Spear2StellarSwirl locale!(zh_cn: "圣佑之枪二段·星扩散伤害", en: "Sanctified Lance 2-Hit Stellar Swirl DMG")
            Spear3StellarConduct locale!(zh_cn: "圣佑之枪三段·星超导伤害", en: "Sanctified Lance 3-Hit Stellar-Conduct DMG")
            Spear3StellarSwirl locale!(zh_cn: "圣佑之枪三段·星扩散伤害", en: "Sanctified Lance 3-Hit Stellar Swirl DMG")
            Spear4StellarConduct locale!(zh_cn: "圣佑之枪四段·星超导伤害", en: "Sanctified Lance 4-Hit Stellar-Conduct DMG")
            Spear4StellarSwirl locale!(zh_cn: "圣佑之枪四段·星扩散伤害", en: "Sanctified Lance 4-Hit Stellar Swirl DMG")
            Spear5StellarConduct locale!(zh_cn: "圣佑之枪五段·星超导伤害", en: "Sanctified Lance 5-Hit Stellar-Conduct DMG")
            Spear5StellarSwirl locale!(zh_cn: "圣佑之枪五段·星扩散伤害", en: "Sanctified Lance 5-Hit Stellar Swirl DMG")
        ),
        skill3: skill_map!(
            AnastasyaDamageEnum
            BurstMercy locale!(zh_cn: "致新世界技能伤害", en: "To the New World Skill DMG")
            MercyCrownStellarConduct locale!(zh_cn: "致新世界·苍星圣冕额外星超导伤害", en: "To the New World Star Crown Extra Stellar-Conduct DMG")
            MercyCrownStellarSwirl locale!(zh_cn: "致新世界·苍星圣冕额外星扩散伤害", en: "To the New World Star Crown Extra Stellar Swirl DMG")
            ReleaseStellarConduct locale!(zh_cn: "苍星圣敕·凯旋星超导伤害", en: "Star Edict: Triumph Stellar-Conduct DMG")
            ReleaseStellarSwirl locale!(zh_cn: "苍星圣敕·凯旋星扩散伤害", en: "Star Edict: Triumph Stellar Swirl DMG")
            BurstGloryStellarConduct locale!(zh_cn: "永夜将明星超导伤害", en: "Everdark Shall Dawn Stellar-Conduct DMG")
            BurstGloryStellarSwirl locale!(zh_cn: "永夜将明星扩散伤害", en: "Everdark Shall Dawn Stellar Swirl DMG")
            Slam locale!(zh_cn: "裁灭一段冰元素伤害 (5段)", en: "Judgment Cryo DMG (5 hits)")
            Slam1StellarConduct locale!(zh_cn: "裁灭一段·星超导伤害", en: "Judgment 1-Hit Stellar-Conduct DMG")
            Slam1StellarSwirl locale!(zh_cn: "裁灭一段·星扩散伤害", en: "Judgment 1-Hit Stellar Swirl DMG")
            Slam2StellarConduct locale!(zh_cn: "裁灭二段·星超导伤害", en: "Judgment 2-Hit Stellar-Conduct DMG")
            Slam2StellarSwirl locale!(zh_cn: "裁灭二段·星扩散伤害", en: "Judgment 2-Hit Stellar Swirl DMG")
            Slam3StellarConduct locale!(zh_cn: "裁灭三段·星超导伤害", en: "Judgment 3-Hit Stellar-Conduct DMG")
            Slam3StellarSwirl locale!(zh_cn: "裁灭三段·星扩散伤害", en: "Judgment 3-Hit Stellar Swirl DMG")
            C6ReleaseStellarConduct locale!(zh_cn: "六命：苍星圣敕·凯旋星超导伤害（200%）", en: "C6: Star Edict: Triumph Stellar-Conduct DMG (200%)")
            C6ReleaseStellarSwirl locale!(zh_cn: "六命：苍星圣敕·凯旋星扩散伤害（200%）", en: "C6: Star Edict: Triumph Stellar Swirl DMG (200%)")
            C6Slam3StellarConduct locale!(zh_cn: "六命：苍星圣敕·裁灭第三段星超导伤害（250%）", en: "C6: Star Edict: Judgment 3rd Hit Stellar-Conduct DMG (250%)")
            C6Slam3StellarSwirl locale!(zh_cn: "六命：苍星圣敕·裁灭第三段星扩散伤害（250%）", en: "C6: Star Edict: Judgment 3rd Hit Stellar Swirl DMG (250%)")
        ),
    };

    #[cfg(not(target_family = "wasm"))]
    const CONFIG_DATA: Option<&'static [ItemConfig]> = Some(&[
        ItemConfig {
            name: "e_mode",
            title: locale!(zh_cn: "元素战技", en: "Elemental Skill"),
            config: ItemConfigType::Option { options: "无,点按,长按", default: 2 },
        },
        ItemConfig {
            name: "seal_active",
            title: locale!(zh_cn: "元素爆发封存生效", en: "Burst Seal Active"),
            config: ItemConfigType::Bool { default: true },
        },
        ItemConfig {
            name: "team_cryo_count",
            title: locale!(zh_cn: "队伍冰元素角色数量（含自己）", en: "Team Cryo Characters (Including Self)"),
            config: ItemConfigType::Int { min: 1, max: 5, default: 2 },
        },
        ItemConfig {
            name: "team_other_count",
            title: locale!(zh_cn: "队伍其他元素角色数量", en: "Team Other-Element Characters"),
            config: ItemConfigType::Int { min: 0, max: 4, default: 2 },
        },
        ItemConfig {
            name: "radiance_mode",
            title: locale!(zh_cn: "辉映·星烁状态", en: "Radiance: Stellar Glimmer"),
            config: ItemConfigType::Option { options: "无,星超导,星扩散", default: 1 },
        },
        ItemConfig {
            name: "q_active",
            title: locale!(zh_cn: "致新世界星烁增伤生效", en: "To the New World Stellar Glimmer Bonus Active"),
            config: ItemConfigType::Bool { default: false },
        },
    ]);

    #[cfg(not(target_family = "wasm"))]
    const CONFIG_SKILL: Option<&'static [ItemConfig]> = None;

    fn damage_internal<D: DamageBuilder>(context: &DamageContext<'_, D::AttributeType>, s: usize, _config: &CharacterSkillConfig, fumo: Option<Element>) -> D::Result {
        let s: AnastasyaDamageEnum = num::FromPrimitive::from_usize(s).unwrap();
        let (s1, s2, s3) = context.character_common_data.get_3_skill();
        let constellation = context.character_common_data.constellation.max(0) as usize;
        let glory_mode = context.attribute.get_value(AttributeName::AnastasyaGloryMode) > 0.5;
        use AnastasyaDamageEnum::*;

        let mut builder = D::new();
        let c2_glory_mult = if constellation >= 2 && glory_mode { 1.3 } else { 1.0 };

        match s {
            Normal1 => builder.add_atk_ratio("一段伤害", ANASTASYA_SKILL.normal_dmg1[s1]),
            Normal2 => builder.add_atk_ratio("二段伤害", ANASTASYA_SKILL.normal_dmg2[s1]),
            Normal3 => builder.add_atk_ratio("三段伤害 (1/2)", ANASTASYA_SKILL.normal_dmg3[s1]),
            Normal4 => builder.add_atk_ratio("四段伤害 (1/3)", ANASTASYA_SKILL.normal_dmg4[s1]),
            Normal5 => builder.add_atk_ratio("五段伤害", ANASTASYA_SKILL.normal_dmg5[s1]),
            ChargedAimed => builder.add_atk_ratio("瞄准射击", ANASTASYA_SKILL.charged_aimed[s1]),
            ChargedFull => builder.add_atk_ratio("满蓄力瞄准射击", ANASTASYA_SKILL.charged_full[s1]),
            Plunging => builder.add_atk_ratio("下坠期间伤害", ANASTASYA_SKILL.plunging_dmg[s1]),
            PlungingLow => builder.add_atk_ratio("低空坠地冲击伤害", ANASTASYA_SKILL.plunging_low[s1]),
            PlungingHigh => builder.add_atk_ratio("高空坠地冲击伤害", ANASTASYA_SKILL.plunging_high[s1]),
            SkillTap => builder.add_atk_ratio("点按技能伤害", ANASTASYA_SKILL.skill_tap[s2]),
            SkillHold => builder.add_atk_ratio("长按技能伤害", ANASTASYA_SKILL.skill_hold[s2]),
            Crown => builder.add_atk_ratio("苍星圣冕冰元素伤害", ANASTASYA_SKILL.crown_dmg[s2]),
            CrownStellarConduct => builder.add_direct_stellarconduct_ratio("苍星圣冕·星超导", ANASTASYA_SKILL.crown_conduct[s2]),
            CrownStellarSwirl => builder.add_direct_stellarswirl_ratio("苍星圣冕·星扩散", ANASTASYA_SKILL.crown_swirl[s2]),
            Spear1 => builder.add_atk_ratio("圣佑之枪一段", ANASTASYA_SKILL.spear1[s2] * c2_glory_mult),
            Spear2 => builder.add_atk_ratio("圣佑之枪二段 (1/2)", ANASTASYA_SKILL.spear2[s2] * c2_glory_mult),
            Spear3 => builder.add_atk_ratio("圣佑之枪三段", ANASTASYA_SKILL.spear3[s2] * c2_glory_mult),
            Spear4 => builder.add_atk_ratio("圣佑之枪四段 (1/3)", ANASTASYA_SKILL.spear4[s2] * c2_glory_mult),
            Spear5 => builder.add_atk_ratio("圣佑之枪五段 (1/3)", ANASTASYA_SKILL.spear5[s2] * c2_glory_mult),
            Spear1StellarConduct => builder.add_direct_stellarconduct_ratio("圣佑之枪一段·星超导", ANASTASYA_SKILL.spear1_conduct[s2] * c2_glory_mult),
            Spear1StellarSwirl => builder.add_direct_stellarswirl_ratio("圣佑之枪一段·星扩散", ANASTASYA_SKILL.spear1_swirl[s2] * c2_glory_mult),
            Spear2StellarConduct => builder.add_direct_stellarconduct_ratio("圣佑之枪二段·星超导", ANASTASYA_SKILL.spear2_conduct[s2] * c2_glory_mult),
            Spear2StellarSwirl => builder.add_direct_stellarswirl_ratio("圣佑之枪二段·星扩散", ANASTASYA_SKILL.spear2_swirl[s2] * c2_glory_mult),
            Spear3StellarConduct => builder.add_direct_stellarconduct_ratio("圣佑之枪三段·星超导", ANASTASYA_SKILL.spear3_conduct[s2] * c2_glory_mult),
            Spear3StellarSwirl => builder.add_direct_stellarswirl_ratio("圣佑之枪三段·星扩散", ANASTASYA_SKILL.spear3_swirl[s2] * c2_glory_mult),
            Spear4StellarConduct => builder.add_direct_stellarconduct_ratio("圣佑之枪四段·星超导", ANASTASYA_SKILL.spear4_conduct[s2] * c2_glory_mult),
            Spear4StellarSwirl => builder.add_direct_stellarswirl_ratio("圣佑之枪四段·星扩散", ANASTASYA_SKILL.spear4_swirl[s2] * c2_glory_mult),
            Spear5StellarConduct => builder.add_direct_stellarconduct_ratio("圣佑之枪五段·星超导", ANASTASYA_SKILL.spear5_conduct[s2] * c2_glory_mult),
            Spear5StellarSwirl => builder.add_direct_stellarswirl_ratio("圣佑之枪五段·星扩散", ANASTASYA_SKILL.spear5_swirl[s2] * c2_glory_mult),
            BurstMercy => builder.add_atk_ratio("致新世界技能伤害", ANASTASYA_SKILL.burst_mercy[s3]),
            MercyCrownStellarConduct => builder.add_direct_stellarconduct_ratio("苍星圣冕额外星超导", ANASTASYA_SKILL.mercy_crown_conduct[s3]),
            MercyCrownStellarSwirl => builder.add_direct_stellarswirl_ratio("苍星圣冕额外星扩散", ANASTASYA_SKILL.mercy_crown_swirl[s3]),
            ReleaseStellarConduct => builder.add_direct_stellarconduct_ratio("苍星圣敕·凯旋星超导", ANASTASYA_SKILL.release_conduct[s3]),
            ReleaseStellarSwirl => builder.add_direct_stellarswirl_ratio("苍星圣敕·凯旋星扩散", ANASTASYA_SKILL.release_swirl[s3]),
            BurstGloryStellarConduct => builder.add_direct_stellarconduct_ratio("永夜将明星超导", ANASTASYA_SKILL.burst_glory_conduct[s3] * c2_glory_mult),
            BurstGloryStellarSwirl => builder.add_direct_stellarswirl_ratio("永夜将明星扩散", ANASTASYA_SKILL.burst_glory_swirl[s3] * c2_glory_mult),
            Slam => builder.add_atk_ratio("裁灭一段 (1/5)", ANASTASYA_SKILL.slam_dmg[s3] * c2_glory_mult),
            Slam1StellarConduct => builder.add_direct_stellarconduct_ratio("裁灭一段星超导", ANASTASYA_SKILL.slam1_conduct[s3] * c2_glory_mult),
            Slam1StellarSwirl => builder.add_direct_stellarswirl_ratio("裁灭一段星扩散", ANASTASYA_SKILL.slam1_swirl[s3] * c2_glory_mult),
            Slam2StellarConduct => builder.add_direct_stellarconduct_ratio("裁灭二段星超导", ANASTASYA_SKILL.slam2_conduct[s3] * c2_glory_mult),
            Slam2StellarSwirl => builder.add_direct_stellarswirl_ratio("裁灭二段星扩散", ANASTASYA_SKILL.slam2_swirl[s3] * c2_glory_mult),
            Slam3StellarConduct => builder.add_direct_stellarconduct_ratio("裁灭三段星超导", ANASTASYA_SKILL.slam3_conduct[s3] * c2_glory_mult),
            Slam3StellarSwirl => builder.add_direct_stellarswirl_ratio("裁灭三段星扩散", ANASTASYA_SKILL.slam3_swirl[s3] * c2_glory_mult),
            C6ReleaseStellarConduct => builder.add_direct_stellarconduct_ratio("六命：苍星圣敕·凯旋星超导（200%）", ANASTASYA_SKILL.release_conduct[s3] * 2.0),
            C6ReleaseStellarSwirl => builder.add_direct_stellarswirl_ratio("六命：苍星圣敕·凯旋星扩散（200%）", ANASTASYA_SKILL.release_swirl[s3] * 2.0),
            C6Slam3StellarConduct => builder.add_direct_stellarconduct_ratio("六命：苍星圣敕·裁灭第三段星超导（250%）", ANASTASYA_SKILL.slam3_conduct[s3] * 2.5 * c2_glory_mult),
            C6Slam3StellarSwirl => builder.add_direct_stellarswirl_ratio("六命：苍星圣敕·裁灭第三段星扩散（250%）", ANASTASYA_SKILL.slam3_swirl[s3] * 2.5 * c2_glory_mult),
        }

        builder.damage(
            &context.attribute,
            &context.enemy,
            s.get_element(),
            s.get_skill_type(),
            context.character_common_data.level,
            fumo,
        )
    }

    fn new_effect<A: Attribute>(common_data: &CharacterCommonData, config: &CharacterConfig) -> Option<Box<dyn ChangeAttribute<A>>> {
        let (e_mode, radiance_mode, q_active, seal_active, team_cryo_count, team_other_count) = match config {
            CharacterConfig::Anastasya {
                e_mode,
                seal_active,
                team_cryo_count,
                team_other_count,
                radiance_mode,
                q_active,
            } => (
                *e_mode,
                *radiance_mode,
                *q_active,
                *seal_active,
                *team_cryo_count,
                *team_other_count,
            ),
            _ => (2, 1, false, true, 2, 2),
        };
        Some(Box::new(AnastasyaEffect {
            e_mode: e_mode.min(2),
            radiance_mode: radiance_mode.min(2),
            q_active,
            seal_active,
            team_cryo_count: team_cryo_count.clamp(1, 5),
            team_other_count: team_other_count.min(4),
            constellation: common_data.constellation.max(0) as usize,
            element: common_data.static_data.element,
            burst_level: common_data.skill3,
            has_talent1: common_data.has_talent1,
            has_talent2: common_data.has_talent2,
        }))
    }

    fn get_target_function_by_role(_role_index: usize, _team: &TeamQuantization, _c: &CharacterCommonData, _w: &WeaponCommonData) -> Box<dyn TargetFunction> {
        Box::new(AnastasyaDefaultTargetFunction::default())
    }
}
