use serde::{Serialize, Deserialize};
use mona::artifacts::{Artifact, ArtifactList, ArtifactSetName, ArtifactSlotName};
use mona::attribute::{Attribute, AttributeUtils, SimpleAttributeGraph2};
use mona::buffs::buff_name::BuffName;
use mona::buffs::{Buff, BuffConfig};
use mona::character::{Character, CharacterConfig, CharacterName};
use mona::character::skill_config::CharacterSkillConfig;
use mona::common::StatName;
use mona::enemies::Enemy;
use mona::artifacts::effect_config::ArtifactEffectConfig;
use mona::potential_function::potential_function::PotentialFunction;
use mona::potential_function::potential_function_config::PotentialFunctionConfig;
use mona::potential_function::potential_function_name::PotentialFunctionName;
use mona::target_functions::{TargetFunction, TargetFunctionConfig, TargetFunctionName, TargetFunctionUtils};
use mona::weapon::{Weapon, WeaponConfig, WeaponName};

#[derive(Serialize, Deserialize)]
pub struct SkillInterface {
    pub index: usize,
    pub config: CharacterSkillConfig
}

#[derive(Serialize, Deserialize)]
pub struct CharacterInterface {
    pub name: CharacterName,
    pub level: usize,
    pub ascend: bool,
    pub constellation: i32,
    pub skill1: usize,
    pub skill2: usize,
    pub skill3: usize,
    pub params: CharacterConfig,
}

fn default_false() -> bool {
    false
}

impl CharacterInterface {
    pub fn to_character<T: Attribute>(&self) -> Character<T> {
        Character::new(
            self.name,
            self.level,
            self.ascend,
            self.constellation,
            self.skill1,
            self.skill2,
            self.skill3,
            &self.params
        )
    }
}

#[derive(Serialize, Deserialize)]
pub struct WeaponInterface {
    pub name: WeaponName,
    pub level: i32,
    pub ascend: bool,
    pub refine: i32,
    pub params: WeaponConfig,
}

impl WeaponInterface {
    pub fn to_weapon<T: Attribute>(&self, character: &Character<T>) -> Weapon<T> {
        Weapon::new(
            self.name,
            self.level,
            self.ascend,
            self.refine,
            &self.params,
            character
        )
    }
}

#[derive(Serialize, Deserialize)]
pub struct TargetFunctionInterface {
    pub name: TargetFunctionName,
    pub params: TargetFunctionConfig,
    #[serde(default = "default_false")]
    pub use_dsl: bool,
    pub dsl_source: Option<String>,
}

impl TargetFunctionInterface {
    pub fn to_target_function(&self, character: &Character<SimpleAttributeGraph2>, weapon: &Weapon<SimpleAttributeGraph2>) -> Box<dyn TargetFunction> {
        TargetFunctionUtils::new_target_function(
            self.name,
            character,
            weapon,
            &self.params
        )
    }
}

#[derive(Serialize, Deserialize)]
pub struct BuffInterface {
    pub name: BuffName,
    pub config: BuffConfig,
}

impl BuffInterface {
    pub fn to_buff<A: Attribute>(&self) -> Box<dyn Buff<A>> {
        self.name.create(&self.config)
    }
}

#[derive(Serialize, Deserialize)]
pub struct EnemyInterface {
    pub level: usize,
    pub electro_res: f64,
    pub pyro_res: f64,
    pub hydro_res: f64,
    pub cryo_res: f64,
    pub geo_res: f64,
    pub anemo_res: f64,
    pub dendro_res: f64,
    pub physical_res: f64
}

impl EnemyInterface {
    pub fn to_enemy(&self) -> Enemy {
        Enemy {
            level: self.level as i32,
            electro_res: self.electro_res,
            pyro_res: self.pyro_res,
            hydro_res: self.hydro_res,
            cryo_res: self.cryo_res,
            anemo_res: self.anemo_res,
            geo_res: self.geo_res,
            dendro_res: self.dendro_res,
            physical_res: self.physical_res
        }
    }
}

#[derive(Serialize, Deserialize, Clone)]
pub struct ArtifactFilterConfig {
    pub sand_main_stat: Option<Vec<StatName>>,
    pub goblet_main_stat: Option<Vec<StatName>>,
    pub head_main_stat: Option<Vec<StatName>>,
    #[serde(default)]
    pub auto_by_target_function: bool,
}

impl Default for ArtifactFilterConfig {
    fn default() -> Self {
        Self {
            sand_main_stat: None,
            goblet_main_stat: None,
            head_main_stat: None,
            auto_by_target_function: false,
        }
    }
}

impl ArtifactFilterConfig {
    /// Create a filter from optional input, applying auto-filtering if enabled.
    ///
    /// When `auto_by_target_function` is true and a slot has no manual filter,
    /// auto-detected beneficial main stats are applied for that slot.
    /// Slots where the user has manually specified stats are left unchanged.
    pub fn from_optional_with_auto_filter(
        optional_filter: Option<Self>,
        character: &Character<SimpleAttributeGraph2>,
        weapon: &Weapon<SimpleAttributeGraph2>,
        target_function: &Box<dyn TargetFunction>,
        artifact_config: Option<&ArtifactEffectConfig>,
        buffs: &[Box<dyn Buff<SimpleAttributeGraph2>>],
    ) -> Self {
        let mut filter = optional_filter.unwrap_or_default();
        
        if filter.auto_by_target_function {
            let default_config = target_function.get_default_artifact_config(&Default::default());
            let effective_config = artifact_config.unwrap_or(&default_config);
            filter.apply_auto_filter(character, weapon, target_function, effective_config, buffs);
        }
        
        filter
    }

    /// Apply auto main stat filtering by probing the target function.
    /// Only applies to slots where the user has NOT manually specified any main stats.
    pub fn apply_auto_filter(
        &mut self,
        character: &Character<SimpleAttributeGraph2>,
        weapon: &Weapon<SimpleAttributeGraph2>,
        target_function: &Box<dyn TargetFunction>,
        artifact_config: &ArtifactEffectConfig,
        buffs: &[Box<dyn Buff<SimpleAttributeGraph2>>],
    ) {
        let slot_main_stats = StatName::get_slot_main_stats();
        // slot indices: 2=Sand, 3=Goblet, 4=Head
        let sand_stats = &slot_main_stats[2];
        let goblet_stats = &slot_main_stats[3];
        let head_stats = &slot_main_stats[4];

        // Compute baseline once (shared by all slot probes)
        let empty_arts: Vec<&Artifact> = vec![];
        let empty_list = ArtifactList { artifacts: &empty_arts };
        let baseline_attr = AttributeUtils::create_attribute_from_big_config(
            &empty_list, artifact_config, character, weapon, buffs,
        );
        let enemy = Enemy::default();
        let baseline_score = target_function.target(
            &baseline_attr, character, weapon, &empty_arts, &enemy,
        );

        // Only auto-fill slots where user has NOT manually specified stats
        if !Self::has_manual_stats(&self.sand_main_stat) {
            self.sand_main_stat = Some(Self::probe_beneficial_stats(
                ArtifactSlotName::Sand, sand_stats,
                character, weapon, target_function, artifact_config, buffs,
                baseline_score, &enemy,
            ));
        }
        if !Self::has_manual_stats(&self.goblet_main_stat) {
            self.goblet_main_stat = Some(Self::probe_beneficial_stats(
                ArtifactSlotName::Goblet, goblet_stats,
                character, weapon, target_function, artifact_config, buffs,
                baseline_score, &enemy,
            ));
        }
        if !Self::has_manual_stats(&self.head_main_stat) {
            self.head_main_stat = Some(Self::probe_beneficial_stats(
                ArtifactSlotName::Head, head_stats,
                character, weapon, target_function, artifact_config, buffs,
                baseline_score, &enemy,
            ));
        }
    }

    /// Check if the user has manually specified main stats for a slot.
    fn has_manual_stats(stats: &Option<Vec<StatName>>) -> bool {
        match stats {
            Some(ref v) if !v.is_empty() => true,
            _ => false,
        }
    }

    /// Probe which main stats for a given slot actually improve the target function score.
    fn probe_beneficial_stats(
        slot: ArtifactSlotName,
        candidates: &[StatName],
        character: &Character<SimpleAttributeGraph2>,
        weapon: &Weapon<SimpleAttributeGraph2>,
        target_function: &Box<dyn TargetFunction>,
        artifact_config: &ArtifactEffectConfig,
        buffs: &[Box<dyn Buff<SimpleAttributeGraph2>>],
        baseline_score: f64,
        enemy: &Enemy,
    ) -> Vec<StatName> {
        let mut beneficial = Vec::new();

        for &stat in candidates {
            let value = StatName::artifact_main_stat_max_value(stat);
            let probe = Artifact::new(
                ArtifactSetName::Empty,
                slot,
                20,
                5,
                vec![],
                (stat, value),
            );
            let probe_ref: Vec<&Artifact> = vec![&probe];
            let probe_list = ArtifactList { artifacts: &probe_ref };
            let probe_attr = AttributeUtils::create_attribute_from_big_config(
                &probe_list, artifact_config, character, weapon, buffs,
            );
            let probe_score = target_function.target(
                &probe_attr, character, weapon, &probe_ref, enemy,
            );

            if probe_score > baseline_score {
                beneficial.push(stat);
            }
        }

        // Safety: if nothing is beneficial, allow all candidates
        if beneficial.is_empty() {
            return candidates.to_vec();
        }

        beneficial
    }

    pub fn filter_artifact<'a>(&self, artifacts: &[&'a Artifact]) -> Vec<&'a Artifact> {
        let mut results: Vec<&Artifact> = Vec::new();

        use ArtifactSlotName::*;
        for artifact in artifacts.iter() {
            match artifact.slot {
                Flower | Feather => results.push(artifact),
                Sand => {
                    match self.sand_main_stat {
                        None => results.push(artifact),
                        Some(ref li) => {
                            if li.contains(&artifact.main_stat.0) || li.len() == 0 {
                                results.push(artifact);
                            }
                        }
                    }
                },
                Goblet => {
                    match self.goblet_main_stat {
                        None => results.push(artifact),
                        Some(ref li) => {
                            if li.contains(&artifact.main_stat.0) || li.len() == 0 {
                                results.push(artifact);
                            }
                        }
                    }
                },
                Head => {
                    match self.head_main_stat {
                        None => results.push(artifact),
                        Some(ref li) => {
                            if li.contains(&artifact.main_stat.0) || li.len() == 0 {
                                results.push(artifact);
                            }
                        }
                    }
                }
            }
        }

        results
    }
}

#[derive(Serialize, Deserialize)]
pub struct PotentialFunctionInterface {
    pub name: PotentialFunctionName,
    pub config: Option<PotentialFunctionConfig>,
}

impl PotentialFunctionInterface {
    pub fn to_pf(&self) -> Box<dyn PotentialFunction> {
        let no_config = PotentialFunctionConfig::NoConfig;
        let config = self.config.as_ref().unwrap_or(&no_config);
        self.name.create(config)
    }
}
