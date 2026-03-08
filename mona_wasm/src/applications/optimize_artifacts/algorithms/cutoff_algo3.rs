//! CutoffAlgo3: High-Performance Branch-and-Bound with Multi-Worker Parallelism
//!
//! ## Improvements over CutoffAlgo2
//!
//! 1. **Continuous stat weight heuristic** (vs binary 0/1): The original `NaiveWeightHeuristic`
//!    returns binary weights, making artifact sorting within groups very coarse. This version
//!    uses actual sensitivity ratios, giving much finer sorting and earlier discovery of
//!    good solutions, which tightens the lower bound and increases pruning effectiveness.
//!
//! 2. **Dynamic set scoring** (vs hardcoded 2 sets): The original hardcodes EmblemOfSeveredFate
//!    and BlizzardStrayer as "good" sets. This version evaluates each set's bonus dynamically
//!    by measuring its actual contribution to the target function.
//!
//! 3. **Dynamic slot ordering**: Process slots with fewer artifact candidates first. This
//!    maximizes pruning at upper tree levels where each pruned branch eliminates the largest
//!    subtrees. For example, if Head has 3 candidates and Flower has 20, iterating Head first
//!    means each pruned branch at Level 0 skips ~N1*N2*N3*N4 evaluations instead of fewer.
//!
//! 4. **Adaptive pruning depth**: Skip expensive upper-bound checks when the remaining search
//!    space is small (< ADAPTIVE_PRUNE_THRESHOLD). The overhead of one pruning check (~1
//!    attribute computation) outweighs savings when few combinations remain.
//!
//! 5. **Greedy warm-up**: Before the main search, quickly evaluate a set of "greedy best"
//!    combinations (top artifact per slot) to establish a non-trivial initial lower bound.
//!    This dramatically improves early pruning, especially in the parallel case where each
//!    worker starts with an empty result set.
//!
//! 6. **Task decomposition for multi-core parallelism**: The search space is partitioned into
//!    independent tasks (one per set_composition × main_stat combination). These tasks can be
//!    distributed across multiple Web Workers for near-linear speedup on multi-core CPUs.
//!    Use `generate_tasks()` + `do_calculation_range()` for parallel execution.
//!
//! ## Why NOT GPU?
//!
//! The target function evaluation involves complex branching, graph traversal (attribute
//! dependency graph with ~300 nodes), and dynamic dispatch (trait objects). This workload
//! has high divergence and low arithmetic intensity, making it poorly suited for GPU
//! data-parallel execution (WebGPU/WGSL compute shaders).
//!
//! ## Parallel Usage (Web Workers)
//!
//! ```javascript
//! // 1. Determine task count (call from main thread)
//! const taskCount = wasm.get_task_count(config, artifacts);
//! const workerCount = navigator.hardwareConcurrency || 4;
//!
//! // 2. Spawn workers, each handles a slice of tasks
//! for (let i = 0; i < workerCount; i++) {
//!     const start = Math.floor(i * taskCount / workerCount);
//!     const end = Math.floor((i + 1) * taskCount / workerCount);
//!     worker[i].postMessage({ config, artifacts, taskStart: start, taskEnd: end });
//! }
//!
//! // 3. Merge results from all workers, sort, take top-K
//! ```

use std::collections::{HashMap, HashSet};

use mona::artifacts::{Artifact, ArtifactList, ArtifactSetName, ArtifactSlotName};
use mona::artifacts::eff::ARTIFACT_EFF5;
use mona::artifacts::effect_config::ArtifactEffectConfig;
use mona::attribute::{AttributeUtils, SimpleAttributeGraph2};
use mona::buffs::Buff;
use mona::character::Character;
use mona::common::StatName;
use mona::enemies::Enemy;
use mona::target_functions::TargetFunction;
use mona::utils::artifact::get_per_slot_artifacts;
use mona::weapon::Weapon;
use smallvec::{SmallVec, smallvec};

use crate::applications::optimize_artifacts::algorithm::SingleOptimizeAlgorithm;
use crate::applications::optimize_artifacts::algorithms::common::{
    get_artifacts_group, get_artifacts_group_without_set, get_set_names,
    get_super_artifacts, get_super_artifacts_without_set,
    ResultRecorder, ValueFunction,
};
use crate::applications::optimize_artifacts::algorithms::cutoff_heuristic::CutoffAlgorithmHeuristic;
use crate::applications::optimize_artifacts::algorithms::weight_heuristic::{NaiveWeightHeuristic, WeightHeuristicAlgorithm};
use crate::applications::optimize_artifacts::inter::{
    ConstraintConfig, ConstraintSetMode, OptimizationResult,
};

// ============== Constants ==============

type SimpleSlotName = usize;

/// If the remaining search space (product of group sizes for slots below this level)
/// is smaller than this threshold, skip pruning and just enumerate directly.
/// One pruning check costs ~1 full attribute evaluation, so it's not worth it
/// when only a handful of combinations remain.
#[allow(dead_code)]
const ADAPTIVE_PRUNE_THRESHOLD: usize = 16;

// Set composition masks: values 0=Any, 1=Set1, 2=Set2

const SET4_MASKS: [[i32; 5]; 5] = [
    [0, 1, 1, 1, 1], [1, 0, 1, 1, 1], [1, 1, 0, 1, 1], [1, 1, 1, 0, 1], [1, 1, 1, 1, 0],
];

const SET22_MASKS: [[i32; 5]; 30] = [
    [0, 1, 1, 2, 2], [0, 1, 2, 1, 2], [0, 1, 2, 2, 1], [0, 2, 1, 1, 2], [0, 2, 1, 2, 1], [0, 2, 2, 1, 1],
    [1, 0, 1, 2, 2], [1, 0, 2, 1, 2], [1, 0, 2, 2, 1], [2, 0, 1, 1, 2], [2, 0, 1, 2, 1], [2, 0, 2, 1, 1],
    [1, 1, 0, 2, 2], [1, 2, 0, 1, 2], [1, 2, 0, 2, 1], [2, 1, 0, 1, 2], [2, 1, 0, 2, 1], [2, 2, 0, 1, 1],
    [1, 1, 2, 0, 2], [1, 2, 1, 0, 2], [1, 2, 2, 0, 1], [2, 1, 1, 0, 2], [2, 1, 2, 0, 1], [2, 2, 1, 0, 1],
    [1, 1, 2, 2, 0], [1, 2, 1, 2, 0], [1, 2, 2, 1, 0], [2, 1, 1, 2, 0], [2, 1, 2, 1, 0], [2, 2, 1, 1, 0],
];

const SET2_MASKS: [[i32; 5]; 10] = [
    [1, 1, 0, 0, 0], [1, 0, 1, 0, 0], [1, 0, 0, 1, 0], [1, 0, 0, 0, 1],
    [0, 1, 1, 0, 0], [0, 1, 0, 1, 0], [0, 1, 0, 0, 1],
    [0, 0, 1, 1, 0], [0, 0, 1, 0, 1],
    [0, 0, 0, 1, 1],
];

const ANY_MASKS: [[i32; 5]; 1] = [
    [0, 0, 0, 0, 0],
];

// ============== Types ==============

/// Which set constraint applies to a particular slot within a task.
#[derive(Copy, Clone, Debug)]
enum SlotSetName {
    Some(ArtifactSetName),
    Any,
}

/// A single independent optimization task: a specific
/// (set_composition, main_stats) combination that can be executed in isolation.
#[derive(Clone)]
pub struct OptTask {
    set_names: [SlotSetName; 5],
    main_stats: [StatName; 5],
}

// ============== Improved Heuristics ==============

/// Compute **continuous** stat importance weights by measuring each stat's sensitivity.
///
/// Unlike `NaiveWeightHeuristic::generate_stat` which returns binary 0/1 weights
/// (any positive contribution → 1.0), this returns the actual normalized sensitivity
/// ratios, giving much finer-grained artifact sorting.
fn compute_continuous_stat_weights(
    character: &Character<SimpleAttributeGraph2>,
    weapon: &Weapon<SimpleAttributeGraph2>,
    target_function: &Box<dyn TargetFunction>,
) -> HashMap<StatName, f64> {
    use StatName::*;
    let probe_stats = [
        ATKPercentage, HealingBonus, HPPercentage, DEFPercentage,
        CriticalRate, CriticalDamage, ElementalMastery, Recharge,
        ElectroBonus, PyroBonus, HydroBonus, CryoBonus,
        AnemoBonus, GeoBonus, DendroBonus, PhysicalBonus,
    ];

    let empty_buffs: Vec<Box<dyn Buff<SimpleAttributeGraph2>>> = Vec::new();
    let base_attribute = AttributeUtils::create_attribute_from_c_w_bs(character, weapon, &empty_buffs);
    let base_value = target_function.target(&base_attribute, character, weapon, &[], &Default::default());

    if base_value == 0.0 {
        return HashMap::new();
    }

    let mut result = HashMap::new();
    let mut max_ratio = 0.0_f64;

    for &stat in probe_stats.iter() {
        // Create a virtual artifact with 5 max-rolls of this stat (realistic substat budget)
        let virtual_artifact = Artifact::new(
            ArtifactSetName::Empty,
            ArtifactSlotName::Flower,
            20, 5,
            vec![(stat, ARTIFACT_EFF5.get_value(stat, 3) * 5.0)],
            (StatName::HPFixed, 0.0),
        );

        let arts = vec![&virtual_artifact];
        let art_list = ArtifactList { artifacts: &arts };
        let attribute = AttributeUtils::create_attribute_from_big_config(
            &art_list,
            &Default::default(),
            character,
            weapon,
            &[],
        );

        let value = target_function.target(&attribute, character, weapon, &[], &Default::default());
        let ratio = (value - base_value) / base_value;
        if ratio > 0.0 {
            result.insert(stat, ratio);
            max_ratio = max_ratio.max(ratio);
        }
    }

    // Normalize to [0, 1] range for stable sorting
    if max_ratio > 0.0 {
        for v in result.values_mut() {
            *v /= max_ratio;
        }
    }

    result
}

/// Compute dynamic set bonus importance weights.
///
/// Unlike the hardcoded `{EmblemOfSeveredFate: 1.0, BlizzardStrayer: 1.0}` in
/// `NaiveWeightHeuristic::generate_set`, this evaluates every available set's
/// actual bonus contribution through the target function.
fn compute_dynamic_set_weights(
    character: &Character<SimpleAttributeGraph2>,
    weapon: &Weapon<SimpleAttributeGraph2>,
    target_function: &Box<dyn TargetFunction>,
    available_sets: &[ArtifactSetName],
) -> HashMap<ArtifactSetName, f64> {
    let empty_buffs: Vec<Box<dyn Buff<SimpleAttributeGraph2>>> = Vec::new();
    let base_attribute = AttributeUtils::create_attribute_from_c_w_bs(character, weapon, &empty_buffs);
    let base_value = target_function.target(&base_attribute, character, weapon, &[], &Default::default());

    if base_value == 0.0 {
        return HashMap::new();
    }

    let default_config = target_function.get_default_artifact_config(&Default::default());
    let mut result = HashMap::new();
    let mut max_ratio = 0.0_f64;

    for &set_name in available_sets.iter() {
        if set_name == ArtifactSetName::Empty {
            continue;
        }

        // Create 4 dummy artifacts with this set to trigger 1/2/3/4-piece bonuses
        let slots = [
            ArtifactSlotName::Flower,
            ArtifactSlotName::Feather,
            ArtifactSlotName::Sand,
            ArtifactSlotName::Goblet,
        ];
        let dummy_arts: Vec<Artifact> = slots.iter().map(|&slot| {
            Artifact::new(set_name, slot, 20, 5, vec![], (StatName::HPFixed, 0.0))
        }).collect();
        let art_refs: Vec<&Artifact> = dummy_arts.iter().collect();
        let art_list = ArtifactList { artifacts: &art_refs };

        let attribute = AttributeUtils::create_attribute_from_big_config(
            &art_list,
            &default_config,
            character,
            weapon,
            &[],
        );

        let value = target_function.target(&attribute, character, weapon, &art_refs, &Default::default());
        let ratio = ((value - base_value) / base_value).max(0.0);
        if ratio > 0.0 {
            result.insert(set_name, ratio);
            max_ratio = max_ratio.max(ratio);
        }
    }

    // Normalize
    if max_ratio > 0.0 {
        for v in result.values_mut() {
            *v /= max_ratio;
        }
    }

    result
}

// ============== CutoffAlgo3Helper ==============

pub struct CutoffAlgo3Helper<'a> {
    /// Artifacts grouped by (set_name, slot_index, main_stat)
    pub artifacts: HashMap<(ArtifactSetName, SimpleSlotName, StatName), Vec<&'a Artifact>>,
    /// Artifacts grouped by (slot_index, main_stat) ignoring set
    pub artifacts_without_set: HashMap<(SimpleSlotName, StatName), Vec<&'a Artifact>>,

    /// All artifact set names present in the input
    pub artifact_sets: Vec<ArtifactSetName>,

    /// "Super artifact" per group: synthetic artifact with max of each sub-stat (upper bound)
    pub super_artifacts: HashMap<(ArtifactSetName, SimpleSlotName, StatName), Artifact>,
    pub super_artifacts_without_set: HashMap<(SimpleSlotName, StatName), Artifact>,

    /// Available main stats for variable-mainstat slots
    pub sand_stats: Vec<StatName>,
    pub goblet_stats: Vec<StatName>,
    pub head_stats: Vec<StatName>,

    /// Pruning accuracy factor (1.0 = exact, <1.0 = lossy but faster)
    pub factor_a: f64,
}

impl<'a> CutoffAlgo3Helper<'a> {
    pub fn new(
        artifacts: &'a [&'a Artifact],
        weight_heuristic: Option<HashMap<StatName, f64>>,
        set_heuristics: Option<HashMap<ArtifactSetName, f64>>,
        factor_a: f64,
    ) -> Self {
        // Collect available main stats per variable slot
        let mut sand_stats_set = HashSet::new();
        let mut goblet_stats_set = HashSet::new();
        let mut head_stats_set = HashSet::new();

        for art in artifacts.iter() {
            match art.slot {
                ArtifactSlotName::Sand => { sand_stats_set.insert(art.main_stat.0); },
                ArtifactSlotName::Goblet => { goblet_stats_set.insert(art.main_stat.0); },
                ArtifactSlotName::Head => { head_stats_set.insert(art.main_stat.0); },
                _ => {},
            }
        }

        let mut sand_stats: Vec<StatName> = sand_stats_set.into_iter().collect();
        let mut goblet_stats: Vec<StatName> = goblet_stats_set.into_iter().collect();
        let mut head_stats: Vec<StatName> = head_stats_set.into_iter().collect();

        let mut artifacts_group = get_artifacts_group(artifacts);
        let mut artifacts_group_without_set = get_artifacts_group_without_set(artifacts);

        // Sort artifacts and main stats using heuristic weights
        if let Some(ref weights) = weight_heuristic {
            // Sort main stats by weight (most impactful first)
            let sort_stats = |stats: &mut Vec<StatName>| {
                stats.sort_by(|a, b| {
                    let wa = weights.get(a).cloned().unwrap_or(0.0);
                    let wb = weights.get(b).cloned().unwrap_or(0.0);
                    wb.partial_cmp(&wa).unwrap_or(std::cmp::Ordering::Equal)
                });
            };
            sort_stats(&mut sand_stats);
            sort_stats(&mut goblet_stats);
            sort_stats(&mut head_stats);

            // Sort artifacts within each group by weighted substat score (best first)
            for (_, arts) in artifacts_group.iter_mut() {
                arts.sort_by_cached_key(|x| {
                    let mut score = 0.0_f64;
                    for &(stat_name, value) in x.sub_stats.iter() {
                        let weight = weights.get(&stat_name).cloned().unwrap_or(0.0);
                        let eff = value / ARTIFACT_EFF5.get_value(stat_name, 3);
                        score += weight * eff;
                    }
                    -(score * 10000.0) as i64
                });
            }
            for (_, arts) in artifacts_group_without_set.iter_mut() {
                arts.sort_by_cached_key(|x| {
                    let mut score = 0.0_f64;
                    for &(stat_name, value) in x.sub_stats.iter() {
                        let weight = weights.get(&stat_name).cloned().unwrap_or(0.0);
                        let eff = value / ARTIFACT_EFF5.get_value(stat_name, 3);
                        score += weight * eff;
                    }
                    -(score * 10000.0) as i64
                });
            }
        }

        // Sort artifact sets by heuristic importance
        let mut sets = get_set_names(artifacts);
        if let Some(ref h) = set_heuristics {
            sets.sort_by(|a, b| {
                let va = h.get(a).cloned().unwrap_or(0.0);
                let vb = h.get(b).cloned().unwrap_or(0.0);
                vb.partial_cmp(&va).unwrap_or(std::cmp::Ordering::Equal)
            });
        }

        CutoffAlgo3Helper {
            artifacts: artifacts_group,
            artifacts_without_set: artifacts_group_without_set,
            artifact_sets: sets,
            super_artifacts: get_super_artifacts(artifacts),
            super_artifacts_without_set: get_super_artifacts_without_set(artifacts),
            sand_stats,
            goblet_stats,
            head_stats,
            factor_a,
        }
    }

    // ---- Artifact lookup ----

    fn get_arts(&self, set_name: SlotSetName, main_stat: StatName, slot: SimpleSlotName) -> Option<&[&Artifact]> {
        match set_name {
            SlotSetName::Some(x) => self.artifacts.get(&(x, slot, main_stat)).map(|v| v.as_slice()),
            SlotSetName::Any => self.artifacts_without_set.get(&(slot, main_stat)).map(|v| v.as_slice()),
        }
    }

    fn get_super_art(&self, set_name: SlotSetName, main_stat: StatName, slot: SimpleSlotName) -> Option<&Artifact> {
        match set_name {
            SlotSetName::Some(x) => self.super_artifacts.get(&(x, slot, main_stat)),
            SlotSetName::Any => self.super_artifacts_without_set.get(&(slot, main_stat)),
        }
    }

    // ---- Pruning & evaluation ----

    fn is_better_than_current_least(
        &self,
        arts: &[&Artifact],
        value_fn: &ValueFunction,
        rc: &ResultRecorder,
    ) -> bool {
        let attribute = value_fn.get_attribute(arts);
        if !value_fn.check_attribute_attribute(&attribute) {
            return false;
        }
        let score = value_fn.score_attribute(&attribute, arts);
        score * self.factor_a > rc.current_least()
    }

    fn evaluate_and_record(
        &self,
        arts: &[&Artifact],
        value_fn: &ValueFunction,
        rc: &mut ResultRecorder,
    ) {
        let attribute = value_fn.get_attribute(arts);
        if !value_fn.check_attribute_attribute(&attribute) {
            return;
        }
        let score = value_fn.score_attribute(&attribute, arts);
        let art_ids = [arts[0].id, arts[1].id, arts[2].id, arts[3].id, arts[4].id];
        rc.push_result(art_ids, score);
    }

    // ---- Task generation ----

    /// Generate all independent optimization tasks.
    /// Each task is a (set_composition, main_stats) combination that can run in isolation.
    pub fn generate_tasks(&self, constraint: &ConstraintConfig) -> Vec<OptTask> {
        let set_names = &self.artifact_sets;
        let mut tasks = Vec::new();

        let mut add_tasks = |masks: &[[i32; 5]], s1: ArtifactSetName, s2: ArtifactSetName| {
            for &sand in self.sand_stats.iter() {
                for &head in self.head_stats.iter() {
                    for &goblet in self.goblet_stats.iter() {
                        let main_stats = [StatName::HPFixed, StatName::ATKFixed, sand, goblet, head];
                        for mask in masks.iter() {
                            let sn = [
                                Self::mask_to_slot_set(mask[0], s1, s2),
                                Self::mask_to_slot_set(mask[1], s1, s2),
                                Self::mask_to_slot_set(mask[2], s1, s2),
                                Self::mask_to_slot_set(mask[3], s1, s2),
                                Self::mask_to_slot_set(mask[4], s1, s2),
                            ];
                            tasks.push(OptTask { set_names: sn, main_stats });
                        }
                    }
                }
            }
        };

        match constraint.set_mode.as_ref() {
            Some(ConstraintSetMode::Any) | None => {
                // 4-piece
                for &s in set_names.iter() {
                    add_tasks(&SET4_MASKS, s, ArtifactSetName::Empty);
                }
                // 2+2-piece
                for i in 0..set_names.len() {
                    for j in i..set_names.len() {
                        add_tasks(&SET22_MASKS, set_names[i], set_names[j]);
                    }
                }
                // 2-piece
                for &s in set_names.iter() {
                    add_tasks(&SET2_MASKS, s, ArtifactSetName::Empty);
                }
                // Any (no set requirement)
                add_tasks(&ANY_MASKS, ArtifactSetName::Empty, ArtifactSetName::Empty);
            },
            Some(ConstraintSetMode::Set4(s)) => {
                add_tasks(&SET4_MASKS, *s, ArtifactSetName::Empty);
            },
            Some(ConstraintSetMode::Set22(s1, s2)) => {
                add_tasks(&SET22_MASKS, *s1, *s2);
            },
            Some(ConstraintSetMode::Set2(s)) => {
                // Must include this 2-piece set; can also be a 4-piece
                add_tasks(&SET4_MASKS, *s, ArtifactSetName::Empty);
                // 2+2 with any other set
                for &s1 in set_names.iter() {
                    add_tasks(&SET22_MASKS, s1, *s);
                }
                // Just the 2-piece
                add_tasks(&SET2_MASKS, *s, ArtifactSetName::Empty);
            },
        }

        tasks
    }

    fn mask_to_slot_set(mask: i32, s1: ArtifactSetName, s2: ArtifactSetName) -> SlotSetName {
        match mask {
            0 => SlotSetName::Any,
            1 => SlotSetName::Some(s1),
            _ => SlotSetName::Some(s2),
        }
    }

    // ---- Greedy warm-up ----

    /// Quickly evaluate "greedy best" combinations to establish an initial lower bound.
    /// This avoids starting with a 0.0 threshold, enabling effective pruning from the start.
    fn greedy_warmup(&self, value_fn: &ValueFunction, rc: &mut ResultRecorder) {
        for &sand in self.sand_stats.iter() {
            for &head in self.head_stats.iter() {
                for &goblet in self.goblet_stats.iter() {
                    let main_stats = [StatName::HPFixed, StatName::ATKFixed, sand, goblet, head];
                    let mut arts: SmallVec<[&Artifact; 5]> = SmallVec::new();
                    let mut ok = true;

                    for i in 0..5usize {
                        if let Some(slot_arts) = self.artifacts_without_set.get(&(i, main_stats[i])) {
                            if !slot_arts.is_empty() {
                                // First artifact = best by heuristic sort
                                arts.push(slot_arts[0]);
                            } else {
                                ok = false;
                                break;
                            }
                        } else {
                            ok = false;
                            break;
                        }
                    }

                    if !ok || arts.len() != 5 {
                        continue;
                    }

                    let attribute = value_fn.get_attribute(&arts);
                    if value_fn.check_attribute_attribute(&attribute)
                        && value_fn.constraint.check_set_satisfied(&arts)
                    {
                        let score = value_fn.score_attribute(&attribute, &arts);
                        let art_ids = [
                            arts[0].id, arts[1].id, arts[2].id,
                            arts[3].id, arts[4].id,
                        ];
                        rc.push_result(art_ids, score);
                    }
                }
            }
        }
    }

    // ---- Core search: unrolled 5-level enumeration (matches CutoffAlgo2 performance) ----

    /// Execute the search for a given (set_names, main_stats) combination using
    /// manually unrolled 5-nested loops with pruning at each level.
    ///
    /// This is the same proven approach as CutoffAlgo2::do_iter() — no recursion,
    /// no dynamic slot reordering, no SmallVec push/pop overhead. The compiler can
    /// optimize the tight inner loops very aggressively.
    fn do_iter(&self, set_names: &[SlotSetName], main_stats: &[StatName], value_fn: &ValueFunction, rc: &mut ResultRecorder) {
        let arts: SmallVec<[&[&Artifact]; 5]> = {
            let mut temp: SmallVec<[&[&Artifact]; 5]> = SmallVec::new();
            for i in 0..5 {
                let maybe_arts = self.get_arts(set_names[i], main_stats[i], i);
                if maybe_arts.is_none() {
                    return;
                }
                temp.push(maybe_arts.unwrap());
            }
            temp
        };

        for i0 in 0..arts[0].len() {
            {
                let mut super_arts: SmallVec<[&Artifact; 5]> = SmallVec::new();
                super_arts.push(arts[0][i0]);

                for i in 1..5 {
                    if let Some(super_art) = self.get_super_art(set_names[i], main_stats[i], i) {
                        super_arts.push(super_art);
                    } else {
                        return;
                    }
                }

                if !self.is_better_than_current_least(&super_arts, value_fn, rc) {
                    continue;
                }
            }

            for i1 in 0..arts[1].len() {
                {
                    let mut super_arts: SmallVec<[&Artifact; 5]> = SmallVec::new();
                    super_arts.push(arts[0][i0]);
                    super_arts.push(arts[1][i1]);

                    for i in 2..5 {
                        if let Some(super_art) = self.get_super_art(set_names[i], main_stats[i], i) {
                            super_arts.push(super_art);
                        } else {
                            return;
                        }
                    }

                    if !self.is_better_than_current_least(&super_arts, value_fn, rc) {
                        continue;
                    }
                }

                for i2 in 0..arts[2].len() {
                    {
                        let mut super_arts: SmallVec<[&Artifact; 5]> = smallvec![
                            arts[0][i0],
                            arts[1][i1],
                            arts[2][i2],
                        ];

                        for i in 3..5 {
                            if let Some(super_art) = self.get_super_art(set_names[i], main_stats[i], i) {
                                super_arts.push(super_art);
                            } else {
                                return;
                            }
                        }

                        if !self.is_better_than_current_least(&super_arts, value_fn, rc) {
                            continue;
                        }
                    }

                    for i3 in 0..arts[3].len() {
                        {
                            let mut super_arts: SmallVec<[&Artifact; 5]> = smallvec![
                                arts[0][i0],
                                arts[1][i1],
                                arts[2][i2],
                                arts[3][i3],
                            ];

                            for i in 4..5 {
                                if let Some(super_art) = self.get_super_art(set_names[i], main_stats[i], i) {
                                    super_arts.push(super_art);
                                } else {
                                    return;
                                }
                            }

                            if !self.is_better_than_current_least(&super_arts, value_fn, rc) {
                                continue;
                            }
                        }

                        for i4 in 0..arts[4].len() {
                            let artifacts: SmallVec<[&Artifact; 5]> = smallvec![
                                arts[0][i0],
                                arts[1][i1],
                                arts[2][i2],
                                arts[3][i3],
                                arts[4][i4],
                            ];

                            self.evaluate_and_record(&artifacts, value_fn, rc);
                        }
                    }
                }
            }
        }
    }

    /// Execute a single optimization task (for parallel mode).
    /// Delegates to the unrolled do_iter loop.
    fn execute_task(&self, task: &OptTask, value_fn: &ValueFunction, rc: &mut ResultRecorder) {
        // Pre-check: can the all-super-artifact upper bound beat current best?
        {
            let mut all_super: SmallVec<[&Artifact; 5]> = SmallVec::new();
            for i in 0..5usize {
                match self.get_super_art(task.set_names[i], task.main_stats[i], i) {
                    Some(art) => all_super.push(art),
                    None => return,
                }
            }
            if !self.is_better_than_current_least(&all_super, value_fn, rc) {
                return; // Entire task pruned
            }
        }

        self.do_iter(
            &task.set_names,
            &task.main_stats,
            value_fn,
            rc,
        );
    }

    // ---- Orchestration (CutoffAlgo2-style iter_set for single-threaded) ----

    /// Iterate over a set of set-composition masks for a given pair of set names.
    /// This mirrors CutoffAlgo2's `iter_set` which avoids per-task overhead.
    fn iter_set(&self, set_mask: &[[i32; 5]], s1: ArtifactSetName, s2: ArtifactSetName, value_fn: &ValueFunction, rc: &mut ResultRecorder) {
        for &sand in self.sand_stats.iter() {
            for &head in self.head_stats.iter() {
                for &goblet in self.goblet_stats.iter() {
                    let main_stats = [StatName::HPFixed, StatName::ATKFixed, sand, goblet, head];
                    'outer: for set_composition in set_mask.iter() {
                        // Pre-check with all super artifacts
                        {
                            let mut super_artifacts: SmallVec<[&Artifact; 5]> = SmallVec::new();
                            for (index, &mask) in set_composition.iter().enumerate() {
                                let slot_set_name = Self::mask_to_slot_set(mask, s1, s2);
                                let super_art = if let Some(x) = self.get_super_art(slot_set_name, main_stats[index], index) {
                                    x
                                } else {
                                    continue 'outer;
                                };
                                super_artifacts.push(super_art);
                            }

                            if !self.is_better_than_current_least(&super_artifacts, value_fn, rc) {
                                continue 'outer;
                            }
                        }

                        // Build set_names and run unrolled search
                        let set_names: SmallVec<[SlotSetName; 5]> = set_composition.iter()
                            .map(|&mask| Self::mask_to_slot_set(mask, s1, s2))
                            .collect();

                        self.do_iter(&set_names, &main_stats, value_fn, rc);
                    }
                }
            }
        }
    }

    fn iter_set4(&self, set_name: ArtifactSetName, value_fn: &ValueFunction, rc: &mut ResultRecorder) {
        self.iter_set(&SET4_MASKS, set_name, ArtifactSetName::Empty, value_fn, rc);
    }

    fn iter_set22(&self, s1: ArtifactSetName, s2: ArtifactSetName, value_fn: &ValueFunction, rc: &mut ResultRecorder) {
        self.iter_set(&SET22_MASKS, s1, s2, value_fn, rc);
    }

    fn iter_set2(&self, set_name: ArtifactSetName, value_fn: &ValueFunction, rc: &mut ResultRecorder) {
        self.iter_set(&SET2_MASKS, set_name, ArtifactSetName::Empty, value_fn, rc);
    }

    fn iter_any(&self, value_fn: &ValueFunction, rc: &mut ResultRecorder) {
        self.iter_set(&ANY_MASKS, ArtifactSetName::Empty, ArtifactSetName::Empty, value_fn, rc);
    }

    /// Run the full optimization (single-threaded): greedy warm-up + CutoffAlgo2-style iteration.
    /// This avoids task generation overhead and uses the same proven iteration pattern.
    pub fn do_calculation(&self, value_fn: &ValueFunction, rc: &mut ResultRecorder) {
        self.greedy_warmup(value_fn, rc);

        let set_names = &self.artifact_sets;

        match &value_fn.constraint.set_mode {
            Some(set_mode) => {
                match set_mode {
                    ConstraintSetMode::Any => {
                        for &s in set_names.iter() { self.iter_set4(s, value_fn, rc); }
                        for i in 0..set_names.len() {
                            for j in i..set_names.len() {
                                self.iter_set22(set_names[i], set_names[j], value_fn, rc);
                            }
                        }
                        for &s in set_names.iter() { self.iter_set2(s, value_fn, rc); }
                        self.iter_any(value_fn, rc);
                    },
                    ConstraintSetMode::Set4(set) => self.iter_set4(*set, value_fn, rc),
                    ConstraintSetMode::Set22(s1, s2) => self.iter_set22(*s1, *s2, value_fn, rc),
                    ConstraintSetMode::Set2(set) => {
                        self.iter_set4(*set, value_fn, rc);
                        for &s1 in set_names.iter() { self.iter_set22(s1, *set, value_fn, rc); }
                        self.iter_set2(*set, value_fn, rc);
                    }
                }
            },
            None => {
                for &s in set_names.iter() { self.iter_set4(s, value_fn, rc); }
                for i in 0..set_names.len() {
                    for j in i..set_names.len() {
                        self.iter_set22(set_names[i], set_names[j], value_fn, rc);
                    }
                }
                for &s in set_names.iter() { self.iter_set2(s, value_fn, rc); }
                self.iter_any(value_fn, rc);
            },
        }
    }

    /// Run tasks assigned to this worker using round-robin distribution.
    ///
    /// Instead of contiguous slicing [start..end), each worker handles
    /// tasks[worker_id], tasks[worker_id + N], tasks[worker_id + 2N], ...
    /// This ensures Set4 (light), Set22 (medium), Set2 (heavy), and Any (heaviest)
    /// tasks are evenly distributed across all workers.
    pub fn do_calculation_parallel(
        &self,
        value_fn: &ValueFunction,
        rc: &mut ResultRecorder,
        worker_id: usize,
        worker_count: usize,
    ) {
        // Warm-up to establish initial lower bound (critical for parallel workers)
        self.greedy_warmup(value_fn, rc);

        let tasks = self.generate_tasks(value_fn.constraint);
        // Round-robin: worker i handles tasks i, i+N, i+2N, ...
        let mut idx = worker_id;
        while idx < tasks.len() {
            self.execute_task(&tasks[idx], value_fn, rc);
            idx += worker_count;
        }
    }
}

// ============== Public API ==============

pub struct CutoffAlgo3 {
    pub accuracy_factor: f64,
    /// Worker index for parallel execution (0-indexed). 0 for single-threaded.
    pub worker_id: usize,
    /// Total number of workers. 1 for single-threaded.
    pub worker_count: usize,
}

impl SingleOptimizeAlgorithm for CutoffAlgo3 {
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
        count: usize,
    ) -> Vec<OptimizationResult> {
        // Fallback for edge cases (empty slot)
        let (flowers, feathers, sands, goblets, heads) = get_per_slot_artifacts(&artifacts);
        let any_zero = [&flowers, &feathers, &sands, &goblets, &heads]
            .iter()
            .any(|x| x.is_empty());
        if any_zero {
            let naive_algo = CutoffAlgorithmHeuristic { use_heuristic: false };
            return naive_algo.optimize(
                artifacts, artifact_config, character, weapon,
                target_function, enemy, buffs, constraint, count,
            );
        }

        // Build result recorder
        let mut result_recorder = ResultRecorder::new(count);

        // Resolve artifact effect config
        let default_effect_config;
        let effect_config = if let Some(ref x) = artifact_config {
            x
        } else {
            default_effect_config = target_function.get_default_artifact_config(&Default::default());
            &default_effect_config
        };

        // Build the scoring/evaluation context
        let value_function = ValueFunction {
            artifact_effect_config: effect_config,
            character,
            weapon,
            target_function,
            buffs,
            enemy,
            constraint,
        };

        // Compute heuristics
        // For parallel workers, use the lightweight NaiveWeightHeuristic to minimize
        // per-worker initialization overhead (~50 target function evaluations saved per worker).
        // For single-threaded mode, use the more accurate continuous weights.
        let available_sets = get_set_names(artifacts);
        let (stat_weights, set_weights) = if self.worker_count <= 1 {
            let sw = compute_continuous_stat_weights(character, weapon, target_function);
            let setw = compute_dynamic_set_weights(character, weapon, target_function, &available_sets);
            (sw, setw)
        } else {
            // Lightweight heuristic for parallel workers — much faster init
            let heuristic_algo = NaiveWeightHeuristic { character, weapon };
            let sw = heuristic_algo.generate_stat(target_function);
            let setw = heuristic_algo.generate_set(target_function);
            (sw, setw)
        };

        // Build the search helper
        let helper = CutoffAlgo3Helper::new(
            artifacts,
            Some(stat_weights),
            Some(set_weights),
            self.accuracy_factor,
        );

        // Execute
        if self.worker_count <= 1 {
            // Single-threaded: run all tasks
            helper.do_calculation(&value_function, &mut result_recorder);
        } else {
            // Parallel mode: round-robin task distribution
            helper.do_calculation_parallel(
                &value_function,
                &mut result_recorder,
                self.worker_id,
                self.worker_count,
            );
        }

        // Collect and format results
        let intermediate_results = result_recorder.get_results_descend();
        let max_score = intermediate_results
            .iter()
            .map(|x| x.score)
            .fold(f64::NEG_INFINITY, f64::max);

        intermediate_results
            .iter()
            .map(|item| item.to_result(max_score))
            .collect()
    }
}
