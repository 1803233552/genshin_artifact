use serde::{Serialize, Deserialize};
use crate::applications::common::{ArtifactFilterConfig, BuffInterface, CharacterInterface, TargetFunctionInterface, WeaponInterface};
use crate::applications::optimize_artifacts::algorithm::SingleOptimizeAlgorithmName;
use mona::artifacts::{Artifact, ArtifactSetName};
use mona::artifacts::effect_config::{ArtifactConfigInterface, ArtifactEffectConfig};
use mona::buffs::BuffConfig;

#[derive(Serialize, Deserialize)]
pub enum ConstraintSetMode {
    Any,
    Set2(ArtifactSetName),
    Set4(ArtifactSetName),
    Set22(ArtifactSetName, ArtifactSetName),
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintConfig {
    pub set_mode: Option<ConstraintSetMode>,

    pub hp_min: Option<f64>,
    pub atk_min: Option<f64>,
    pub def_min: Option<f64>,
    pub recharge_min: Option<f64>,
    pub em_min: Option<f64>,
    pub crit_min: Option<f64>,
    pub crit_dmg_min: Option<f64>,
}

impl ConstraintConfig {
    pub fn is_any(&self) -> bool {
        if let Some(ref x) = self.set_mode {
            match x {
                ConstraintSetMode::Any => true,
                _ => false
            }
        } else {
            false
        }
    }

    /// Check whether a combination of artifacts satisfies the set constraint.
    pub fn check_set_satisfied(&self, arts: &[&Artifact]) -> bool {
        match &self.set_mode {
            None | Some(ConstraintSetMode::Any) => true,
            Some(ConstraintSetMode::Set4(s)) => {
                arts.iter().filter(|a| a.set_name == *s).count() >= 4
            },
            Some(ConstraintSetMode::Set22(s1, s2)) => {
                if s1 == s2 {
                    arts.iter().filter(|a| a.set_name == *s1).count() >= 4
                } else {
                    arts.iter().filter(|a| a.set_name == *s1).count() >= 2
                        && arts.iter().filter(|a| a.set_name == *s2).count() >= 2
                }
            },
            Some(ConstraintSetMode::Set2(s)) => {
                arts.iter().filter(|a| a.set_name == *s).count() >= 2
            },
        }
    }
}

impl Default for ConstraintConfig {
    fn default() -> Self {
        ConstraintConfig {
            set_mode: None,
            hp_min: None,
            atk_min: None,
            def_min: None,
            recharge_min: None,
            em_min: None,
            crit_min: None,
            crit_dmg_min: None
        }
    }
}

#[derive(Serialize, Deserialize)]
pub struct OptimizeArtifactInterface {
    pub artifact_config: Option<ArtifactConfigInterface>,
    pub character: CharacterInterface,
    pub weapon: WeaponInterface,
    pub target_function: TargetFunctionInterface,
    pub constraint: Option<ConstraintConfig>,
    pub filter: Option<ArtifactFilterConfig>,
    pub buffs: Vec<BuffInterface>,
    #[serde(default)]
    pub algorithm: SingleOptimizeAlgorithmName,
    /// Worker index for parallel execution (0-indexed). Used by CutoffAlgo3.
    #[serde(default)]
    pub worker_id: Option<usize>,
    /// Total number of workers. Used by CutoffAlgo3.
    #[serde(default)]
    pub worker_count: Option<usize>,
}

#[derive(Serialize, Deserialize, Default, Debug)]
pub struct PerStatBonus {
    pub atk_fixed: f64,
    pub atk_percentage: f64,
    pub def_fixed: f64,
    pub def_percentage: f64,
    pub hp_fixed: f64,
    pub hp_percentage: f64,
    pub elemental_mastery: f64,
    pub recharge: f64,
    pub critical: f64,
    pub critical_damage: f64,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct OptimizationResult {
    pub flower: Option<u64>,
    pub feather: Option<u64>,
    pub sand: Option<u64>,
    pub goblet: Option<u64>,
    pub head: Option<u64>,
    pub value: f64,
    pub ratio: f64
}
