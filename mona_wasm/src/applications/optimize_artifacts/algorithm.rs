use serde::{Serialize, Deserialize};
use crate::applications::optimize_artifacts::algorithms::cutoff_a_star::AStarCutoff;
use crate::applications::optimize_artifacts::algorithms::cutoff_heu_plus_a_star::CutoffHeuristicPlusAStar;
use crate::applications::optimize_artifacts::algorithms::cutoff_heuristic::CutoffAlgorithmHeuristic;
use crate::applications::optimize_artifacts::inter::{ConstraintConfig, OptimizationResult};
use mona::artifacts::Artifact;
use mona::artifacts::effect_config::ArtifactEffectConfig;
use mona::attribute::SimpleAttributeGraph2;
use mona::buffs::Buff;
use mona::character::Character;
use mona::enemies::Enemy;
use mona::target_functions::TargetFunction;
use mona::weapon::Weapon;
use crate::applications::optimize_artifacts::algorithms::cutoff_algo2::CutoffAlgo2;
use crate::applications::optimize_artifacts::algorithms::cutoff_algo3::CutoffAlgo3;
use crate::applications::optimize_artifacts::algorithms::cutoff_algo4::CutoffAlgo4;

pub trait SingleOptimizeAlgorithm {
    fn optimize(
        &self,
        artifacts: &[&Artifact],
        artifact_config: Option<ArtifactEffectConfig>,
        character: &Character<SimpleAttributeGraph2>,
        weapon: &Weapon<SimpleAttributeGraph2>,
        target_function: &Box<dyn TargetFunction>,
        enemy: &Enemy,
        buffs: &[Box<dyn Buff<SimpleAttributeGraph2>>],
        constraint: &ConstraintConfig,
        count: usize
    ) -> Vec<OptimizationResult>;
}

#[derive(Serialize, Deserialize)]
pub enum SingleOptimizeAlgorithmName {
    AStar,
    Naive,
    Heuristic,
    AStarV2,
    AStarMobile,
    // ExtendBound80,
    // ExtendBound70,
    // ExtendBound60,
    // ExtendBound50,
}

impl Default for SingleOptimizeAlgorithmName {
    fn default() -> Self {
        SingleOptimizeAlgorithmName::AStar
    }
}

impl SingleOptimizeAlgorithmName {
    pub fn get_algorithm(&self) -> Box<dyn SingleOptimizeAlgorithm> {
        self.get_algorithm_with_worker(0, 1)
    }

    pub fn get_algorithm_with_worker(&self, worker_id: usize, worker_count: usize) -> Box<dyn SingleOptimizeAlgorithm> {
        match *self {
            // SingleOptimizeAlgorithmName::AStar => Box::new(AStarCutoff),
            SingleOptimizeAlgorithmName::AStar => Box::new(CutoffAlgo2 { accuracy_factor: 1.0 }),
            // SingleOptimizeAlgorithmName::Naive => Box::new(CutoffAlgorithmHeuristic { use_heuristic: false }),
            SingleOptimizeAlgorithmName::Naive => Box::new(AStarCutoff),
            SingleOptimizeAlgorithmName::Heuristic => Box::new(CutoffHeuristicPlusAStar),
            SingleOptimizeAlgorithmName::AStarV2 => Box::new(CutoffAlgo3 {
                accuracy_factor: 1.0,
                worker_id,
                worker_count,
            }),
            SingleOptimizeAlgorithmName::AStarMobile => Box::new(CutoffAlgo4 {
                accuracy_factor: 1.0,
            }),
            // SingleOptimizeAlgorithmName::ExtendBound80 => Box::new(CutoffAlgo2 { accuracy_factor: 0.8 }),
            // SingleOptimizeAlgorithmName::ExtendBound70 => Box::new(CutoffAlgo2 { accuracy_factor: 0.7 }),
            // SingleOptimizeAlgorithmName::ExtendBound60 => Box::new(CutoffAlgo2 { accuracy_factor: 0.6 }),
            // SingleOptimizeAlgorithmName::ExtendBound50 => Box::new(CutoffAlgo2 { accuracy_factor: 0.5 }),
        }
    }
}
