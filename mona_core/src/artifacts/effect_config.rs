use serde::{Deserialize, Serialize};
use smallvec::SmallVec;
use crate::common::Element;
use crate::common::item_config_type::ConfigElements8Multi;
use crate::common::max_trait::MaxValue;

#[derive(Serialize, Deserialize)]
#[derive(Debug, Clone)]
pub struct ConfigArchaicPetra {
    pub element: Element,
    pub rate: f64,
}

impl Default for ConfigArchaicPetra {
    fn default() -> Self {
        ConfigArchaicPetra {
            element: Element::Pyro,
            rate: 0.0,
        }
    }
}

#[derive(Serialize, Deserialize)]
#[derive(Debug, Clone)]
pub struct ConfigViridescentVenerer {
    pub element: Element,
    pub rate: f64,
}

impl Default for ConfigViridescentVenerer {
    fn default() -> Self {
        ConfigViridescentVenerer {
            element: Element::Electro,
            rate: 0.0,
        }
    }
}

#[derive(Serialize, Deserialize)]
#[derive(Debug, Clone)]
pub struct ConfigBlizzardStrayer {
    pub critical_bonus: f64,
}

impl Default for ConfigBlizzardStrayer {
    fn default() -> Self {
        ConfigBlizzardStrayer {
            critical_bonus: 0.0
        }
    }
}

impl MaxValue for ConfigBlizzardStrayer {
    fn max_value() -> Self {
        ConfigBlizzardStrayer {
            critical_bonus: 0.4
        }
    }
}

#[derive(Serialize, Deserialize)]
#[derive(Debug, Clone)]
pub struct ConfigPaleFlame {
    pub avg_level: f64,
    pub full_rate: f64,
}

impl Default for ConfigPaleFlame {
    fn default() -> Self {
        ConfigPaleFlame {
            avg_level: 0.0,
            full_rate: 0.0,
        }
    }
}

impl MaxValue for ConfigPaleFlame {
    fn max_value() -> Self {
        ConfigPaleFlame {
            avg_level: 2.0,
            full_rate: 1.0,
        }
    }
}

#[derive(Serialize, Deserialize)]
#[derive(Debug, Clone)]
pub struct ConfigRate {
    pub rate: f64,
}

impl MaxValue for ConfigRate {
    fn max_value() -> Self {
        ConfigRate {
            rate: 1.0
        }
    }
}

#[derive(Serialize, Deserialize)]
#[derive(Debug, Clone)]
pub struct ConfigLevel {
    pub level: f64,
}

impl Default for ConfigRate {
    fn default() -> Self {
        ConfigRate {
            rate: 0.0,
        }
    }
}

impl Default for ConfigLevel {
    fn default() -> Self {
        ConfigLevel {
            level: 0.0,
        }
    }
}

#[derive(Serialize, Deserialize)]
#[derive(Debug, Clone, Default)]
pub struct ConfigVermillionHereafter {
    pub rate_q: f64,
    pub stack: f64,
}

#[derive(Serialize, Deserialize)]
#[derive(Debug, Clone)]
pub struct ConfigEchoesOfAnOffering {
    pub rate: f64,
}

impl Default for ConfigEchoesOfAnOffering {
    fn default() -> Self {
        ConfigEchoesOfAnOffering {
            rate: 0.5053
        }
    }
}

#[derive(Serialize, Deserialize)]
#[derive(Debug, Clone, Default)]
pub struct ConfigGildedDreams {
    pub same_count: usize,
    pub diff_count: usize,
    pub rate: f64,
}

// #[derive(Serialize, Deserialize)]
// #[derive(Debug, Clone, Default)]
// pub struct ConfigDesertPavilionChronicle {
//     pub rate: f64,
// }

#[derive(Serialize, Deserialize)]
#[derive(Debug, Clone, Default)]
pub struct ConfigFlowerOfParadiseLost {
    pub stack: f64,
}

#[derive(Serialize, Deserialize)]
#[derive(Debug, Clone, Default)]
pub struct ConfigNymphsDream {
    pub w1: f64,
    pub w2: f64,
    pub w3: f64,
    pub rate: f64,
}

#[derive(Serialize, Deserialize)]
#[derive(Debug, Clone, Default)]
pub struct ConfigVourukashasGlow {
    pub stack: f64,
}

#[derive(Serialize, Deserialize)]
#[derive(Debug, Clone, Default)]
pub struct ConfigMarechausseeHunter {
    pub stack: f64,
}

#[derive(Serialize, Deserialize)]
#[derive(Debug, Clone, Default)]
pub struct ConfigSongOfDaysPast {
    pub regeneration: f64,
    pub rate: f64,
}

#[derive(Serialize, Deserialize)]
#[derive(Debug, Clone, Default)]
pub struct ConfigNighttimeWhispersInTheEchoingWoods {
    pub rate1: f64,
    pub rate2: f64,
}

#[derive(Serialize, Deserialize)]
#[derive(Debug, Clone, Default)]
pub struct ConfigScrollOfTheHeroOfCinder {
    pub elements: ConfigElements8Multi,
    pub rate1: f64,
    pub rate2: f64,
}

#[derive(Serialize, Deserialize)]
#[derive(Debug, Clone, Default)]
pub struct ConfigObsidianCodex {
    pub set2_rate: f64,
    pub set4_rate: f64,
}

#[derive(Serialize, Deserialize)]
#[derive(Debug, Clone, Default)]
pub struct ConfigFinaleOfTheDeepGalleries {
    pub rate1: f64,
    pub rate2: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct ConfigSpinMoonSerenade {
    pub moon_state: u8, // 0=无, 1=初辉, 2=满辉
    pub moon_reaction_bonus: u8, // 0-4
}

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct ConfigRealmMirrorNight {
    pub moon_state: u8, // 0=无, 1=初辉, 2=满辉
    pub moon_reaction_bonus: u8, // 0-4
}

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct ConfigAubadeOfMorningstarAndMoon {
    pub rate: f64,
    pub is_ascendant_gleam: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct ConfigADayCarvedFromRisingWinds {
    pub rate: f64,
    pub is_completed_witch_homework: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct ConfigHeavensGift {
    pub rate: f64,
    pub is_completed_witch_homework: bool,
    pub is_secret_arts: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct ConfigDisenchantmentInDeepShadow {
    pub rate: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct ConfigEpochalAdvent {
    pub rate: f64,
    pub active: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct ConfigEmpyreanSojourn {
    pub rate: f64,
    pub qixuan: bool,
}

#[derive(Default, Debug, Clone)]
#[derive(Serialize, Deserialize)]
pub struct ArtifactEffectConfig {
    pub config_aubade_of_morningstar_and_moon: ConfigAubadeOfMorningstarAndMoon,
    pub config_a_day_carved_from_rising_winds: ConfigADayCarvedFromRisingWinds,
    pub config_spin_moon_serenade: ConfigSpinMoonSerenade,
    pub config_realm_mirror_night: ConfigRealmMirrorNight,
    pub config_archaic_petra: ConfigArchaicPetra,
    pub config_viridescent_venerer: ConfigViridescentVenerer,
    pub config_berserker: ConfigRate,
    pub config_blizzard_strayer: ConfigBlizzardStrayer,
    pub config_bloodstained_chivalry: ConfigRate,
    pub config_brave_heart: ConfigRate,
    pub config_crimson_witch_of_flames: ConfigLevel,
    pub config_heart_of_depth: ConfigRate,
    pub config_husk_of_opulent_dreams: ConfigLevel,
    pub config_instructor: ConfigRate,
    pub config_lavawalker: ConfigRate,
    pub config_martial_artist: ConfigRate,
    pub config_noblesse_oblige: ConfigRate,
    pub config_pale_flame: ConfigPaleFlame,
    pub config_retracing_bolide: ConfigRate,
    pub config_shimenawas_reminiscence: ConfigRate,
    pub config_tenacity_of_the_millelith: ConfigRate,
    pub config_thundersoother: ConfigRate,
    pub config_vermillion_hereafter: ConfigVermillionHereafter,
    pub config_echoes_of_an_offering: ConfigEchoesOfAnOffering,
    pub config_deepwood_memories: ConfigRate,
    pub config_gilded_dreams: ConfigGildedDreams,
    pub config_desert_pavilion_chronicle: ConfigRate,
    pub config_flower_of_paradise_lost: ConfigFlowerOfParadiseLost,
    pub config_nymphs_dream: ConfigNymphsDream,
    pub config_vourukashas_glow: ConfigVourukashasGlow,
    pub config_marechaussee_hunter: ConfigMarechausseeHunter,
    pub config_golden_troupe: ConfigRate,
    pub config_song_of_days_past: ConfigSongOfDaysPast,
    pub config_nighttime_whispers_in_the_echoing_woods: ConfigNighttimeWhispersInTheEchoingWoods,
    pub config_fragment_of_harmonic_whimsy: ConfigLevel,
    pub config_unfinished_reverie: ConfigRate,
    pub config_scroll_of_the_hero_of_cinder_city: ConfigScrollOfTheHeroOfCinder,
    pub config_obsidian_codex: ConfigObsidianCodex,
    pub config_long_nights_oath: ConfigLevel,
    pub config_finale_of_the_deep_galleries: ConfigFinaleOfTheDeepGalleries,
    pub config_heavens_gift: ConfigHeavensGift,
    pub config_disenchantment_in_deep_shadow: ConfigDisenchantmentInDeepShadow,
    pub config_scarlet_proof: ConfigRate,
    pub config_heart_of_the_furnace: ConfigRate,
    pub config_epochal_advent: ConfigEpochalAdvent,
    pub config_empyrean_sojourn: ConfigEmpyreanSojourn,
}

#[derive(Serialize, Deserialize)]
#[derive(Clone)]
pub struct ArtifactConfigInterface {
    pub config_aubade_of_morningstar_and_moon: Option<ConfigAubadeOfMorningstarAndMoon>,
    pub config_a_day_carved_from_rising_winds: Option<ConfigADayCarvedFromRisingWinds>,
    pub config_spin_moon_serenade: Option<ConfigSpinMoonSerenade>,
    pub config_realm_mirror_night: Option<ConfigRealmMirrorNight>,
    pub config_archaic_petra: Option<ConfigArchaicPetra>,
    pub config_viridescent_venerer: Option<ConfigViridescentVenerer>,
    pub config_berserker: Option<ConfigRate>,
    pub config_blizzard_strayer: Option<ConfigBlizzardStrayer>,
    pub config_bloodstained_chivalry: Option<ConfigRate>,
    pub config_brave_heart: Option<ConfigRate>,
    pub config_crimson_witch_of_flames: Option<ConfigLevel>,
    pub config_heart_of_depth: Option<ConfigRate>,
    pub config_husk_of_opulent_dreams: Option<ConfigLevel>,
    pub config_instructor: Option<ConfigRate>,
    pub config_lavawalker: Option<ConfigRate>,
    pub config_martial_artist: Option<ConfigRate>,
    pub config_noblesse_oblige: Option<ConfigRate>,
    pub config_pale_flame: Option<ConfigPaleFlame>,
    pub config_retracing_bolide: Option<ConfigRate>,
    pub config_shimenawas_reminiscence: Option<ConfigRate>,
    pub config_tenacity_of_the_millelith: Option<ConfigRate>,
    pub config_thundersoother: Option<ConfigRate>,
    pub config_vermillion_hereafter: Option<ConfigVermillionHereafter>,
    pub config_echoes_of_an_offering: Option<ConfigEchoesOfAnOffering>,
    pub config_deepwood_memories: Option<ConfigRate>,
    pub config_gilded_dreams: Option<ConfigGildedDreams>,
    pub config_desert_pavilion_chronicle: Option<ConfigRate>,
    pub config_flower_of_paradise_lost: Option<ConfigFlowerOfParadiseLost>,
    pub config_nymphs_dream: Option<ConfigNymphsDream>,
    pub config_vourukashas_glow: Option<ConfigVourukashasGlow>,
    pub config_marechaussee_hunter: Option<ConfigMarechausseeHunter>,
    pub config_golden_troupe: Option<ConfigRate>,
    pub config_song_of_days_past: Option<ConfigSongOfDaysPast>,
    pub config_nighttime_whispers_in_the_echoing_woods: Option<ConfigNighttimeWhispersInTheEchoingWoods>,
    pub config_fragment_of_harmonic_whimsy: Option<ConfigLevel>,
    pub config_unfinished_reverie: Option<ConfigRate>,
    pub config_scroll_of_the_hero_of_cinder_city: Option<ConfigScrollOfTheHeroOfCinder>,
    pub config_obsidian_codex: Option<ConfigObsidianCodex>,
    pub config_long_nights_oath: Option<ConfigLevel>,
    pub config_finale_of_the_deep_galleries: Option<ConfigFinaleOfTheDeepGalleries>,
    pub config_heavens_gift: Option<ConfigHeavensGift>,
    pub config_disenchantment_in_deep_shadow: Option<ConfigDisenchantmentInDeepShadow>,
    pub config_scarlet_proof: Option<ConfigRate>,
    pub config_heart_of_the_furnace: Option<ConfigRate>,
    pub config_epochal_advent: Option<ConfigEpochalAdvent>,
    pub config_empyrean_sojourn: Option<ConfigEmpyreanSojourn>,
}

impl ArtifactConfigInterface {
    pub fn to_config(self) -> ArtifactEffectConfig {
        ArtifactEffectConfig {
            config_aubade_of_morningstar_and_moon: self.config_aubade_of_morningstar_and_moon.unwrap_or_default(),
            config_a_day_carved_from_rising_winds: self.config_a_day_carved_from_rising_winds.unwrap_or_default(),
            config_archaic_petra: self.config_archaic_petra.unwrap_or_default(),
            config_viridescent_venerer: self.config_viridescent_venerer.unwrap_or_default(),
            config_berserker: self.config_berserker.unwrap_or_default(),
            config_blizzard_strayer: self.config_blizzard_strayer.unwrap_or(Default::default()),
            config_bloodstained_chivalry: self.config_bloodstained_chivalry.unwrap_or(Default::default()),
            config_brave_heart: self.config_brave_heart.unwrap_or(Default::default()),
            config_crimson_witch_of_flames: self.config_crimson_witch_of_flames.unwrap_or(Default::default()),
            config_heart_of_depth: self.config_heart_of_depth.unwrap_or(Default::default()),
            config_husk_of_opulent_dreams: self.config_husk_of_opulent_dreams.unwrap_or(Default::default()),
            config_instructor: self.config_instructor.unwrap_or(Default::default()),
            config_lavawalker: self.config_lavawalker.unwrap_or(Default::default()),
            config_martial_artist: self.config_martial_artist.unwrap_or(Default::default()),
            config_noblesse_oblige: self.config_noblesse_oblige.unwrap_or(Default::default()),
            config_pale_flame: self.config_pale_flame.unwrap_or(Default::default()),
            config_retracing_bolide: self.config_retracing_bolide.unwrap_or(Default::default()),
            config_shimenawas_reminiscence: self.config_shimenawas_reminiscence.unwrap_or(Default::default()),
            config_tenacity_of_the_millelith: self.config_tenacity_of_the_millelith.unwrap_or(Default::default()),
            config_thundersoother: self.config_thundersoother.unwrap_or(Default::default()),
            config_vermillion_hereafter: self.config_vermillion_hereafter.unwrap_or(Default::default()),
            config_echoes_of_an_offering: self.config_echoes_of_an_offering.unwrap_or(Default::default()),
            config_deepwood_memories: self.config_deepwood_memories.unwrap_or(Default::default()),
            config_gilded_dreams: self.config_gilded_dreams.unwrap_or(Default::default()),
            config_desert_pavilion_chronicle: self.config_desert_pavilion_chronicle.unwrap_or(Default::default()),
            config_flower_of_paradise_lost: self.config_flower_of_paradise_lost.unwrap_or(Default::default()),
            config_nymphs_dream: self.config_nymphs_dream.unwrap_or(Default::default()),
            config_vourukashas_glow: self.config_vourukashas_glow.unwrap_or(Default::default()),
            config_marechaussee_hunter: self.config_marechaussee_hunter.unwrap_or(Default::default()),
            config_golden_troupe: self.config_golden_troupe.unwrap_or(Default::default()),
            config_song_of_days_past: self.config_song_of_days_past.unwrap_or(Default::default()),
            config_nighttime_whispers_in_the_echoing_woods: self.config_nighttime_whispers_in_the_echoing_woods.unwrap_or(Default::default()),
            config_fragment_of_harmonic_whimsy: self.config_fragment_of_harmonic_whimsy.unwrap_or_default(),
            config_unfinished_reverie: self.config_unfinished_reverie.unwrap_or_default(),
            config_scroll_of_the_hero_of_cinder_city: self.config_scroll_of_the_hero_of_cinder_city.unwrap_or_default(),
            config_obsidian_codex: self.config_obsidian_codex.unwrap_or_default(),
            config_long_nights_oath: self.config_long_nights_oath.unwrap_or_default(),
            config_finale_of_the_deep_galleries: self.config_finale_of_the_deep_galleries.unwrap_or_default(),
            config_spin_moon_serenade: self.config_spin_moon_serenade.unwrap_or_default(),
            config_realm_mirror_night: self.config_realm_mirror_night.unwrap_or_default(),
            config_heavens_gift: self.config_heavens_gift.unwrap_or_default(),
            config_disenchantment_in_deep_shadow: self.config_disenchantment_in_deep_shadow.unwrap_or_default(),
            config_scarlet_proof: self.config_scarlet_proof.unwrap_or_default(),
            config_heart_of_the_furnace: self.config_heart_of_the_furnace.unwrap_or_default(),
            config_epochal_advent: self.config_epochal_advent.unwrap_or_default(),
            config_empyrean_sojourn: self.config_empyrean_sojourn.unwrap_or_default(),
        }
    }
}

pub struct ArtifactEffectConfigBuilder {
    pub config: ArtifactEffectConfig,
}

impl ArtifactEffectConfigBuilder {
    pub fn viridescent_venerer(&mut self, element: Element, rate: f64) -> &mut Self {
        self.config.config_viridescent_venerer.element = element;
        self.config.config_viridescent_venerer.rate = rate;
        self
    }

    pub fn spin_moon_serenade(&mut self, moon_state: u8, moon_reaction_bonus: u8) -> &mut Self {
        self.config.config_spin_moon_serenade.moon_state = moon_state;
        self.config.config_spin_moon_serenade.moon_reaction_bonus = moon_reaction_bonus;
        self
    }

    pub fn aubade_of_morningstar_and_moon(&mut self, rate: f64, is_ascendant_gleam: bool) -> &mut Self {
        self.config.config_aubade_of_morningstar_and_moon.rate = rate;
        self.config.config_aubade_of_morningstar_and_moon.is_ascendant_gleam = is_ascendant_gleam;
        self
    }

    pub fn a_day_carved_from_rising_winds(&mut self, rate: f64, is_completed_witch_homework: bool) -> &mut Self {
        self.config.config_a_day_carved_from_rising_winds.rate = rate;
        self.config.config_a_day_carved_from_rising_winds.is_completed_witch_homework = is_completed_witch_homework;
        self
    }

    pub fn heavens_gift(&mut self, rate: f64, is_completed_witch_homework: bool, is_secret_arts: bool) -> &mut Self {
        self.config.config_heavens_gift.rate = rate;
        self.config.config_heavens_gift.is_completed_witch_homework = is_completed_witch_homework;
        self.config.config_heavens_gift.is_secret_arts = is_secret_arts;
        self
    }

    pub fn disenchantment_in_deep_shadow(&mut self, rate: f64) -> &mut Self {
        self.config.config_disenchantment_in_deep_shadow.rate = rate;
        self
    }

    pub fn scarlet_proof(&mut self, rate: f64) -> &mut Self {
        self.config.config_scarlet_proof.rate = rate;
        self
    }

    pub fn heart_of_the_furnace(&mut self, rate: f64) -> &mut Self {
        self.config.config_heart_of_the_furnace.rate = rate;
        self
    }

    pub fn epochal_advent(&mut self, rate: f64, active: bool) -> &mut Self {
        self.config.config_epochal_advent.rate = rate;
        self.config.config_epochal_advent.active = active;
        self
    }

    pub fn empyrean_sojourn(&mut self, rate: f64, qixuan: bool) -> &mut Self {
        self.config.config_empyrean_sojourn.rate = rate;
        self.config.config_empyrean_sojourn.qixuan = qixuan;
        self
    }

    pub fn realm_mirror_night(&mut self, moon_state: u8, moon_reaction_bonus: u8) -> &mut Self {
        self.config.config_realm_mirror_night.moon_state = moon_state;
        self.config.config_realm_mirror_night.moon_reaction_bonus = moon_reaction_bonus;
        self
    }
    pub fn build(&self) -> ArtifactEffectConfig {
        self.config.clone()
    }

    pub fn new() -> Self {
        ArtifactEffectConfigBuilder {
            config: Default::default()
        }
    }

    pub fn vermillion_hereafter(&mut self, rate_q: f64, stack: f64) -> &mut Self {
        self.config.config_vermillion_hereafter.rate_q = rate_q;
        self.config.config_vermillion_hereafter.stack = stack;

        self
    }

    pub fn crimson_witch_of_flames(&mut self, stack: f64) -> &mut Self {
        self.config.config_crimson_witch_of_flames.level = stack;
        self
    }

    pub fn noblesse_oblige(&mut self, rate: f64) -> &mut Self {
        self.config.config_noblesse_oblige.rate = rate;
        self
    }

    pub fn shimenawas_reminiscence(&mut self, rate: f64) -> &mut Self {
        self.config.config_shimenawas_reminiscence.rate = rate;
        self
    }

    pub fn lavawalker(&mut self, rate: f64) -> &mut Self {
        self.config.config_lavawalker.rate = rate;
        self
    }

    pub fn tenacity_of_the_millelith(&mut self, rate: f64) -> &mut Self {
        self.config.config_tenacity_of_the_millelith.rate = rate;
        self
    }

    pub fn thundersoother(&mut self, rate: f64) -> &mut Self {
        self.config.config_thundersoother.rate = rate;
        self
    }

    pub fn pale_flame(&mut self, stack: f64, full_rate: f64) -> &mut Self {
        self.config.config_pale_flame.avg_level = stack;
        self.config.config_pale_flame.full_rate = full_rate;
        self
    }

    pub fn echoes_of_an_offering(&mut self, rate: f64) -> &mut Self {
        self.config.config_echoes_of_an_offering.rate = rate;
        self
    }

    pub fn echoes_of_an_offering_avg(&mut self) -> &mut Self {
        self.config.config_echoes_of_an_offering.rate = 0.5053;
        self
    }

    pub fn husk_of_opulent_dreams(&mut self, stack: f64) -> &mut Self {
        self.config.config_husk_of_opulent_dreams.level = stack;
        self
    }

    pub fn retracing_bolide(&mut self, rate: f64) -> &mut Self {
        self.config.config_retracing_bolide.rate = rate;
        self
    }

    pub fn blizzard_strayer(&mut self, crit: f64) -> &mut Self {
        self.config.config_blizzard_strayer.critical_bonus = crit;
        self
    }

    pub fn heart_of_depth(&mut self, rate: f64) -> &mut Self {
        self.config.config_heart_of_depth.rate = rate;
        self
    }

    pub fn bloodstained_chivalry(&mut self, rate: f64) -> &mut Self {
        self.config.config_bloodstained_chivalry.rate = rate;
        self
    }

    pub fn gilded_dreams(&mut self, same_count: usize, diff_count: usize, rate: f64) -> &mut Self {
        self.config.config_gilded_dreams.same_count = same_count;
        self.config.config_gilded_dreams.diff_count = diff_count;
        self.config.config_gilded_dreams.rate = rate;
        self
    }

    pub fn deepwood_memories(&mut self, rate:f64) -> &mut Self {
        self.config.config_deepwood_memories.rate = rate;
        self
    }
    
    pub fn desert_pavilion_chronicle(&mut self, rate:f64) -> &mut Self {
        self.config.config_desert_pavilion_chronicle.rate = rate;
        self
    }

    pub fn flower_of_paradise_lost(&mut self, stack:f64) -> &mut Self {
        self.config.config_flower_of_paradise_lost.stack = stack;
        self
    }

    pub fn golden_troupe(&mut self, rate: f64) -> &mut Self {
        self.config.config_golden_troupe.rate = rate;
        self
    }

    pub fn scroll_of_the_hero_of_cinder_city(&mut self, element: Element, rate1: f64, rate2: f64) -> &mut Self {
        self.config.config_scroll_of_the_hero_of_cinder_city.elements = ConfigElements8Multi::from_element(element);
        self.config.config_scroll_of_the_hero_of_cinder_city.rate1 = rate1;
        self.config.config_scroll_of_the_hero_of_cinder_city.rate2 = rate2;
        self
    }

    pub fn obsidian_codex(&mut self, set2_rate: f64, set4_rate: f64) -> &mut Self {
        self.config.config_obsidian_codex.set2_rate = set2_rate;
        self.config.config_obsidian_codex.set4_rate = set4_rate;
        self
    }

    pub fn fragment_of_harmonic_whimsy(&mut self, stack: f64) -> &mut Self {
        self.config.config_fragment_of_harmonic_whimsy.level = stack;
        self
    }

    pub fn marechaussee_hunter(&mut self, stack: f64) -> &mut Self {
        self.config.config_marechaussee_hunter.stack = stack;
        self
    }

    pub fn vourukashas_glow(&mut self, stack: f64) -> &mut Self {
        self.config.config_vourukashas_glow.stack = stack;
        self
    }

    pub fn unfinished_reverie(&mut self, rate: f64) -> &mut Self {
        self.config.config_unfinished_reverie.rate = rate;
        self
    }

    pub fn long_nights_oath(&mut self, stack: f64) -> &mut Self {
        self.config.config_long_nights_oath.level = stack;
        self
    }

    pub fn the_refinery_end(&mut self, rate1: f64, rate2: f64) -> &mut Self {
        self.config.config_finale_of_the_deep_galleries.rate1 = rate1;
        self.config.config_finale_of_the_deep_galleries.rate2 = rate2;
        self
    }

    pub fn nighttime_whispers_in_the_echoing_woods(&mut self, rate1: f64, rate2: f64) -> &mut Self {
        self.config.config_nighttime_whispers_in_the_echoing_woods.rate1 = rate1;
        self.config.config_nighttime_whispers_in_the_echoing_woods.rate2 = rate2;
        self
    }
}
