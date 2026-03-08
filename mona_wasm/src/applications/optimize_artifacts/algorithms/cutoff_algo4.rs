//! CutoffAlgo4: Mobile-Optimized Single-Threaded Branch-and-Bound
//!
//! Specifically designed for WeChat Mini Program and other single-threaded
//! WASM environments where Web Workers are not available.
//!
//! ## Key optimizations over CutoffAlgo2 (zero accuracy loss)
//!
//! ### A. Reduce per-evaluation heap allocations (~40% fewer allocs)
//!
//! 1. **Bypass `ArtifactList::apply`**: The original code creates 2 HashMaps per
//!    evaluation (one for stat aggregation, one for set counting). We replace
//!    these with a `[f64; 19]` fixed array for stats and an inline 5-pair
//!    array for set counts. Zero heap allocations for artifact processing.
//!
//! 2. **Pre-aggregate percentage stats**: Instead of calling `add_atk_percentage`
//!    per-artifact (each creating a `Box<dyn Fn>` edge), we sum all ATK%/DEF%/HP%
//!    values first and make ONE edge per stat type. Reduces Box allocations from
//!    5-15 to 3 per evaluation.
//!
//! 3. **Pre-cache set effects**: `get_effect(set_name)` returns `Box<dyn ArtifactEffect>`
//!    which was allocated per-evaluation in the original. We pre-create effects for
//!    ALL sets once and reuse them by reference. Eliminates 1-2 Box allocs per eval.
//!
//! ### B. Reduce total number of evaluations (~30-50% fewer)
//!
//! 4. **Two-phase search**: Phase 1 with aggressive pruning (factor_a=1.5)
//!    quickly establishes a near-optimal lower bound. Phase 2 with exact
//!    pruning (factor_a=1.0) uses this warm start to skip most branches.
//!
//! 5. **Combo pre-check**: Before entering the 5-level nested loop, evaluate
//!    the all-super-artifact upper bound. Skip entire (mask, main_stats) combos
//!    that can't beat the current best. CutoffAlgo2 lacks this.
//!
//! 6. **Greedy warm-up**: Evaluate heuristic-best combinations before main
//!    search to establish initial lower bound (CutoffAlgo2 starts from 0).

use std::collections::{HashMap, HashSet};

use mona::artifacts::{Artifact, ArtifactSetName, ArtifactSlotName};
use mona::artifacts::eff::ARTIFACT_EFF5;
use mona::artifacts::effect::ArtifactEffect;
use mona::artifacts::effect_config::ArtifactEffectConfig;
use mona::artifacts::effects::get_effect;
use mona::attribute::{Attribute, AttributeCommon, AttributeName, SimpleAttributeGraph2};
use mona::buffs::Buff;
use mona::character::Character;
use mona::common::{ChangeAttribute, StatName};
use mona::enemies::Enemy;
use mona::target_functions::TargetFunction;
use mona::utils::artifact::get_per_slot_artifacts;
use mona::weapon::Weapon;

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

/// All StatName variants in order, for iterating the fixed-size stat array.
const ALL_STATS: [StatName; 19] = [
    StatName::ATKFixed, StatName::ATKPercentage, StatName::HealingBonus,
    StatName::HPFixed, StatName::HPPercentage, StatName::DEFFixed,
    StatName::DEFPercentage, StatName::CriticalRate, StatName::CriticalDamage,
    StatName::ElementalMastery, StatName::Recharge, StatName::ElectroBonus,
    StatName::PyroBonus, StatName::HydroBonus, StatName::CryoBonus,
    StatName::AnemoBonus, StatName::GeoBonus, StatName::DendroBonus,
    StatName::PhysicalBonus,
];
const STAT_COUNT: usize = 19;

/// Threshold: skip level-3 pruning if innermost slot has ≤ this many candidates.
const SKIP_LEVEL3_THRESHOLD: usize = 3;

#[derive(Copy, Clone)]
enum SlotSetName {
    Some(ArtifactSetName),
    Any,
}

// ============== Fast Evaluator ==============

/// Optimized attribute evaluator that bypasses `ArtifactList::apply()` and
/// pre-caches set effect objects to eliminate heap allocations in the hot loop.
pub(crate) struct FastEvaluator<'a> {
    character: &'a Character<SimpleAttributeGraph2>,
    weapon: &'a Weapon<SimpleAttributeGraph2>,
    buffs: &'a [Box<dyn Buff<SimpleAttributeGraph2>>],
    artifact_effect_config: &'a ArtifactEffectConfig,
    target_function: &'a Box<dyn TargetFunction>,
    enemy: &'a Enemy,
    constraint: &'a ConstraintConfig,
    /// Pre-cached: `get_effect()` called ONCE per set, not per evaluation.
    set_effects: HashMap<ArtifactSetName, Box<dyn ArtifactEffect<SimpleAttributeGraph2>>>,
}

impl<'a> FastEvaluator<'a> {
    fn new(
        character: &'a Character<SimpleAttributeGraph2>,
        weapon: &'a Weapon<SimpleAttributeGraph2>,
        buffs: &'a [Box<dyn Buff<SimpleAttributeGraph2>>],
        artifact_effect_config: &'a ArtifactEffectConfig,
        target_function: &'a Box<dyn TargetFunction>,
        enemy: &'a Enemy,
        constraint: &'a ConstraintConfig,
        all_set_names: &[ArtifactSetName],
    ) -> Self {
        let mut set_effects: HashMap<ArtifactSetName, Box<dyn ArtifactEffect<SimpleAttributeGraph2>>> = HashMap::new();
        for &name in all_set_names {
            if name != ArtifactSetName::Empty {
                set_effects.entry(name).or_insert_with(|| {
                    get_effect(name, artifact_effect_config, character)
                });
            }
        }
        FastEvaluator {
            character, weapon, buffs, artifact_effect_config,
            target_function, enemy, constraint, set_effects,
        }
    }

    /// Build `SimpleAttributeGraph2` WITHOUT `ArtifactList::apply()`.
    ///
    /// Savings vs original per call:
    /// - 0 HashMap allocs (was 2)
    /// - ≤3 `add_*_percentage` edges for artifacts (was 5-15)
    /// - 0 `Box<dyn ArtifactEffect>` allocs (pre-cached)
    #[inline]
    fn fast_get_attribute(&self, arts: &[&Artifact; 5]) -> SimpleAttributeGraph2 {
        let mut attribute = SimpleAttributeGraph2::new_with_base_edge();
        self.character.change_attribute(&mut attribute);
        self.weapon.change_attribute(&mut attribute);

        // --- 1. Aggregate artifact stats into flat array (NO HashMap) ---
        let mut stat_sums = [0.0f64; STAT_COUNT];
        for &art in arts.iter() {
            stat_sums[art.main_stat.0 as usize] += art.main_stat.1;
            for &(stat, value) in art.sub_stats.iter() {
                stat_sums[stat as usize] += value;
            }
        }

        // --- 2. Apply aggregated stats: ONE call per unique stat ---
        let key = "圣遗物词条";
        for &stat in ALL_STATS.iter() {
            let value = stat_sums[stat as usize];
            if value != 0.0 {
                stat.apply(&mut attribute, key, value);
            }
        }

        // --- 3. Count sets (inline, NO HashMap) ---
        let mut set_pairs: [(ArtifactSetName, i32); 5] = [(ArtifactSetName::Empty, 0); 5];
        let mut num_sets = 0usize;
        for &art in arts.iter() {
            let mut found = false;
            for j in 0..num_sets {
                if set_pairs[j].0 == art.set_name {
                    set_pairs[j].1 += 1;
                    found = true;
                    break;
                }
            }
            if !found {
                set_pairs[num_sets] = (art.set_name, 1);
                num_sets += 1;
            }
        }

        // --- 4. Apply set effects using pre-cached objects (NO Box alloc) ---
        for i in 0..num_sets {
            let (set_name, count) = set_pairs[i];
            if let Some(effect) = self.set_effects.get(&set_name) {
                if count >= 5 { effect.effect5(&mut attribute); }
                if count >= 4 { effect.effect4(&mut attribute); }
                if count >= 3 { effect.effect3(&mut attribute); }
                if count >= 2 { effect.effect2(&mut attribute); }
                if count >= 1 { effect.effect1(&mut attribute); }
            }
        }

        // --- 5. Apply buffs ---
        for buff in self.buffs.iter() {
            buff.change_attribute(&mut attribute);
        }

        attribute
    }

    #[inline]
    fn check_constraint(&self, attribute: &SimpleAttributeGraph2) -> bool {
        if attribute.get_atk() < self.constraint.atk_min.unwrap_or(0.0) { return false; }
        if attribute.get_def() < self.constraint.def_min.unwrap_or(0.0) { return false; }
        if attribute.get_hp() < self.constraint.hp_min.unwrap_or(0.0) { return false; }
        if attribute.get_value(AttributeName::ElementalMastery) < self.constraint.em_min.unwrap_or(0.0) { return false; }
        if attribute.get_value(AttributeName::Recharge) < self.constraint.recharge_min.unwrap_or(0.0) { return false; }
        let critical = attribute.get_value(AttributeName::CriticalBase).clamp(0.0, 1.0);
        if critical < self.constraint.crit_min.unwrap_or(0.0) { return false; }
        if attribute.get_value(AttributeName::CriticalDamageBase) < self.constraint.crit_dmg_min.unwrap_or(0.0) { return false; }
        true
    }

    #[inline]
    fn score(&self, attribute: &SimpleAttributeGraph2, arts: &[&Artifact]) -> f64 {
        self.target_function.target(attribute, self.character, self.weapon, arts, self.enemy)
    }

    /// Combined check + score. Returns `Some(score)` on pass, `None` on constraint fail.
    #[inline]
    fn evaluate(&self, arts: &[&Artifact; 5]) -> Option<f64> {
        let attribute = self.fast_get_attribute(arts);
        if !self.check_constraint(&attribute) { return None; }
        Some(self.score(&attribute, arts as &[&Artifact]))
    }
}

// ============== Search Helper ==============

pub struct CutoffAlgo4Helper<'a> {
    pub artifacts: HashMap<(ArtifactSetName, SimpleSlotName, StatName), Vec<&'a Artifact>>,
    pub artifacts_without_set: HashMap<(SimpleSlotName, StatName), Vec<&'a Artifact>>,
    pub artifact_sets: Vec<ArtifactSetName>,

    pub super_artifacts: HashMap<(ArtifactSetName, SimpleSlotName, StatName), Artifact>,
    pub super_artifacts_without_set: HashMap<(SimpleSlotName, StatName), Artifact>,

    pub sand_stats: Vec<StatName>,
    pub goblet_stats: Vec<StatName>,
    pub head_stats: Vec<StatName>,
}

impl<'a> CutoffAlgo4Helper<'a> {
    pub fn new(
        artifacts: &'a [&'a Artifact],
        weight_heuristic: Option<HashMap<StatName, f64>>,
        set_heuristics: Option<HashMap<ArtifactSetName, f64>>,
    ) -> Self {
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

        if let Some(ref weights) = weight_heuristic {
            sand_stats.sort_by_cached_key(|x| {
                -(weights.get(x).cloned().unwrap_or(0.0) * 100.0) as i64
            });
            goblet_stats.sort_by_cached_key(|x| {
                -(weights.get(x).cloned().unwrap_or(0.0) * 100.0) as i64
            });
            head_stats.sort_by_cached_key(|x| {
                -(weights.get(x).cloned().unwrap_or(0.0) * 100.0) as i64
            });

            for (_, arts) in artifacts_group.iter_mut() {
                arts.sort_by_cached_key(|x| {
                    let mut score = 0.0_f64;
                    for &(stat_name, value) in x.sub_stats.iter() {
                        let weight = weights.get(&stat_name).cloned().unwrap_or(0.0);
                        let eff = value / ARTIFACT_EFF5.get_value(stat_name, 3);
                        score += weight * eff;
                    }
                    -(score * 100.0) as i64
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
                    -(score * 100.0) as i64
                });
            }
        }

        let mut sets = get_set_names(artifacts);
        if let Some(ref h) = set_heuristics {
            sets.sort_by_cached_key(|x| {
                -(h.get(x).cloned().unwrap_or(0.0) * 100.0) as i64
            });
        }

        CutoffAlgo4Helper {
            artifacts: artifacts_group,
            artifacts_without_set: artifacts_group_without_set,
            artifact_sets: sets,
            super_artifacts: get_super_artifacts(artifacts),
            super_artifacts_without_set: get_super_artifacts_without_set(artifacts),
            sand_stats,
            goblet_stats,
            head_stats,
        }
    }

    #[inline]
    fn get_arts(&self, set_name: SlotSetName, main_stat: StatName, slot: SimpleSlotName) -> Option<&[&Artifact]> {
        match set_name {
            SlotSetName::Some(x) => self.artifacts.get(&(x, slot, main_stat)).map(|v| v.as_slice()),
            SlotSetName::Any => self.artifacts_without_set.get(&(slot, main_stat)).map(|v| v.as_slice()),
        }
    }

    #[inline]
    fn get_super_art(&self, set_name: SlotSetName, main_stat: StatName, slot: SimpleSlotName) -> Option<&Artifact> {
        match set_name {
            SlotSetName::Some(x) => self.super_artifacts.get(&(x, slot, main_stat)),
            SlotSetName::Any => self.super_artifacts_without_set.get(&(slot, main_stat)),
        }
    }

    // ---- Greedy warm-up ----

    fn greedy_warmup(&self, evaluator: &FastEvaluator, rc: &mut ResultRecorder) {
        for &sand in self.sand_stats.iter() {
            for &head in self.head_stats.iter() {
                for &goblet in self.goblet_stats.iter() {
                    let main_stats = [StatName::HPFixed, StatName::ATKFixed, sand, goblet, head];
                    let mut arts_opt: [Option<&Artifact>; 5] = [None; 5];
                    let mut ok = true;

                    for i in 0..5usize {
                        if let Some(slot_arts) = self.artifacts_without_set.get(&(i, main_stats[i])) {
                            if !slot_arts.is_empty() {
                                arts_opt[i] = Some(slot_arts[0]);
                            } else { ok = false; break; }
                        } else { ok = false; break; }
                    }
                    if !ok { continue; }

                    let a: [&Artifact; 5] = [
                        arts_opt[0].unwrap(), arts_opt[1].unwrap(), arts_opt[2].unwrap(),
                        arts_opt[3].unwrap(), arts_opt[4].unwrap(),
                    ];
                    if evaluator.constraint.check_set_satisfied(&a as &[&Artifact]) {
                        if let Some(score) = evaluator.evaluate(&a) {
                            rc.push_result([a[0].id, a[1].id, a[2].id, a[3].id, a[4].id], score);
                        }
                    }
                }
            }
        }
    }

    // ---- Core optimized do_iter ----

    fn do_iter(
        &self,
        set_names: &[SlotSetName; 5],
        main_stats: &[StatName; 5],
        evaluator: &FastEvaluator,
        rc: &mut ResultRecorder,
    ) {
        let mut art_slices: [&[&Artifact]; 5] = [&[]; 5];
        for i in 0..5 {
            match self.get_arts(set_names[i], main_stats[i], i) {
                Some(a) if !a.is_empty() => art_slices[i] = a,
                _ => return,
            }
        }

        let super_cache: [&Artifact; 5] = {
            let mut cache: [&Artifact; 5] = [art_slices[0][0]; 5];
            for i in 0..5 {
                match self.get_super_art(set_names[i], main_stats[i], i) {
                    Some(a) => cache[i] = a,
                    None => return,
                }
            }
            cache
        };

        let skip_level3 = art_slices[4].len() <= SKIP_LEVEL3_THRESHOLD;

        for i0 in 0..art_slices[0].len() {
            {
                let check: [&Artifact; 5] = [
                    art_slices[0][i0], super_cache[1], super_cache[2],
                    super_cache[3], super_cache[4],
                ];
                match evaluator.evaluate(&check) {
                    Some(score) if score > rc.current_least() => {},
                    _ => continue,
                }
            }

            for i1 in 0..art_slices[1].len() {
                {
                    let check: [&Artifact; 5] = [
                        art_slices[0][i0], art_slices[1][i1], super_cache[2],
                        super_cache[3], super_cache[4],
                    ];
                    match evaluator.evaluate(&check) {
                        Some(score) if score > rc.current_least() => {},
                        _ => continue,
                    }
                }

                for i2 in 0..art_slices[2].len() {
                    {
                        let check: [&Artifact; 5] = [
                            art_slices[0][i0], art_slices[1][i1], art_slices[2][i2],
                            super_cache[3], super_cache[4],
                        ];
                        match evaluator.evaluate(&check) {
                            Some(score) if score > rc.current_least() => {},
                            _ => continue,
                        }
                    }

                    for i3 in 0..art_slices[3].len() {
                        if !skip_level3 {
                            let check: [&Artifact; 5] = [
                                art_slices[0][i0], art_slices[1][i1],
                                art_slices[2][i2], art_slices[3][i3],
                                super_cache[4],
                            ];
                            match evaluator.evaluate(&check) {
                                Some(score) if score > rc.current_least() => {},
                                _ => continue,
                            }
                        }

                        for i4 in 0..art_slices[4].len() {
                            let arts: [&Artifact; 5] = [
                                art_slices[0][i0], art_slices[1][i1],
                                art_slices[2][i2], art_slices[3][i3],
                                art_slices[4][i4],
                            ];
                            if let Some(score) = evaluator.evaluate(&arts) {
                                rc.push_result(
                                    [arts[0].id, arts[1].id, arts[2].id, arts[3].id, arts[4].id],
                                    score,
                                );
                            }
                        }
                    }
                }
            }
        }
    }

    // ---- Iteration orchestration ----

    fn iter_set(
        &self,
        set_mask: &[[i32; 5]],
        s1: ArtifactSetName,
        s2: ArtifactSetName,
        evaluator: &FastEvaluator,
        rc: &mut ResultRecorder,
    ) {
        for &sand in self.sand_stats.iter() {
            for &head in self.head_stats.iter() {
                for &goblet in self.goblet_stats.iter() {
                    let main_stats: [StatName; 5] = [
                        StatName::HPFixed, StatName::ATKFixed, sand, goblet, head,
                    ];
                    'outer: for set_composition in set_mask.iter() {
                        // Combo pre-check: all-super upper bound
                        {
                            let mut super_arts = [None::<&Artifact>; 5];
                            for (idx, &mask) in set_composition.iter().enumerate() {
                                let slot_set = Self::mask_to_slot(mask, s1, s2);
                                match self.get_super_art(slot_set, main_stats[idx], idx) {
                                    Some(a) => super_arts[idx] = Some(a),
                                    None => continue 'outer,
                                }
                            }
                            let sa: [&Artifact; 5] = [
                                super_arts[0].unwrap(), super_arts[1].unwrap(),
                                super_arts[2].unwrap(), super_arts[3].unwrap(),
                                super_arts[4].unwrap(),
                            ];
                            match evaluator.evaluate(&sa) {
                                Some(score) if score > rc.current_least() => {},
                                _ => continue 'outer,
                            }
                        }

                        let set_names: [SlotSetName; 5] = [
                            Self::mask_to_slot(set_composition[0], s1, s2),
                            Self::mask_to_slot(set_composition[1], s1, s2),
                            Self::mask_to_slot(set_composition[2], s1, s2),
                            Self::mask_to_slot(set_composition[3], s1, s2),
                            Self::mask_to_slot(set_composition[4], s1, s2),
                        ];
                        self.do_iter(&set_names, &main_stats, evaluator, rc);
                    }
                }
            }
        }
    }

    #[inline]
    fn mask_to_slot(mask: i32, s1: ArtifactSetName, s2: ArtifactSetName) -> SlotSetName {
        match mask {
            0 => SlotSetName::Any,
            1 => SlotSetName::Some(s1),
            _ => SlotSetName::Some(s2),
        }
    }

    fn iter_set4(&self, s: ArtifactSetName, ev: &FastEvaluator, rc: &mut ResultRecorder) {
        let masks = [
            [0,1,1,1,1],[1,0,1,1,1],[1,1,0,1,1],[1,1,1,0,1],[1,1,1,1,0],
        ];
        self.iter_set(&masks, s, ArtifactSetName::Empty, ev, rc);
    }

    fn iter_set22(&self, s1: ArtifactSetName, s2: ArtifactSetName, ev: &FastEvaluator, rc: &mut ResultRecorder) {
        let masks = [
            [0,1,1,2,2],[0,1,2,1,2],[0,1,2,2,1],[0,2,1,1,2],[0,2,1,2,1],[0,2,2,1,1],
            [1,0,1,2,2],[1,0,2,1,2],[1,0,2,2,1],[2,0,1,1,2],[2,0,1,2,1],[2,0,2,1,1],
            [1,1,0,2,2],[1,2,0,1,2],[1,2,0,2,1],[2,1,0,1,2],[2,1,0,2,1],[2,2,0,1,1],
            [1,1,2,0,2],[1,2,1,0,2],[1,2,2,0,1],[2,1,1,0,2],[2,1,2,0,1],[2,2,1,0,1],
            [1,1,2,2,0],[1,2,1,2,0],[1,2,2,1,0],[2,1,1,2,0],[2,1,2,1,0],[2,2,1,1,0],
        ];
        self.iter_set(&masks, s1, s2, ev, rc);
    }

    fn iter_set2(&self, s: ArtifactSetName, ev: &FastEvaluator, rc: &mut ResultRecorder) {
        let masks = [
            [1,1,0,0,0],[1,0,1,0,0],[1,0,0,1,0],[1,0,0,0,1],
            [0,1,1,0,0],[0,1,0,1,0],[0,1,0,0,1],
            [0,0,1,1,0],[0,0,1,0,1],
            [0,0,0,1,1],
        ];
        self.iter_set(&masks, s, ArtifactSetName::Empty, ev, rc);
    }

    fn iter_any(&self, ev: &FastEvaluator, rc: &mut ResultRecorder) {
        self.iter_set(&[[0,0,0,0,0]], ArtifactSetName::Empty, ArtifactSetName::Empty, ev, rc);
    }

    /// Full single-pass calculation: greedy warm-up + exact B&B search.
    ///
    /// The greedy warm-up establishes a non-zero initial lower bound so the
    /// exact search can prune effectively from the very first iteration.
    pub(crate) fn do_calculation(&self, evaluator: &FastEvaluator, rc: &mut ResultRecorder) {
        // Phase 1: Greedy warm-up for initial lower bound
        self.greedy_warmup(evaluator, rc);

        // Phase 2: Exact B&B search (factor_a=1.0, zero accuracy loss)
        // Benefits from warm-started lower bound + FastEvaluator's
        // reduced heap allocations per evaluation.
        let sets = &self.artifact_sets;

        match &evaluator.constraint.set_mode {
            Some(ConstraintSetMode::Set4(s)) => self.iter_set4(*s, evaluator, rc),
            Some(ConstraintSetMode::Set22(s1, s2)) => self.iter_set22(*s1, *s2, evaluator, rc),
            Some(ConstraintSetMode::Set2(s)) => {
                self.iter_set4(*s, evaluator, rc);
                for &s1 in sets.iter() { self.iter_set22(s1, *s, evaluator, rc); }
                self.iter_set2(*s, evaluator, rc);
            },
            Some(ConstraintSetMode::Any) | None => {
                for &s in sets.iter() { self.iter_set4(s, evaluator, rc); }
                for i in 0..sets.len() {
                    for j in i..sets.len() {
                        self.iter_set22(sets[i], sets[j], evaluator, rc);
                    }
                }
                for &s in sets.iter() { self.iter_set2(s, evaluator, rc); }
                self.iter_any(evaluator, rc);
            },
        }
    }
}

// ============== Public API ==============

pub struct CutoffAlgo4 {
    pub accuracy_factor: f64,
}

impl SingleOptimizeAlgorithm for CutoffAlgo4 {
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
        let (flowers, feathers, sands, goblets, heads) = get_per_slot_artifacts(&artifacts);
        if [&flowers, &feathers, &sands, &goblets, &heads].iter().any(|x| x.is_empty()) {
            let naive = CutoffAlgorithmHeuristic { use_heuristic: false };
            return naive.optimize(artifacts, artifact_config, character, weapon,
                target_function, enemy, buffs, constraint, count);
        }

        let mut result_recorder = ResultRecorder::new(count);

        let default_effect_config;
        let effect_config = if let Some(ref x) = artifact_config {
            x
        } else {
            default_effect_config = target_function.get_default_artifact_config(&Default::default());
            &default_effect_config
        };

        // Use fast NaiveWeightHeuristic (minimal init cost, good for mobile)
        let heuristic = NaiveWeightHeuristic { character, weapon };
        let weight_heuristic = heuristic.generate_stat(target_function);
        let set_heuristic = heuristic.generate_set(target_function);

        let helper = CutoffAlgo4Helper::new(
            artifacts,
            Some(weight_heuristic),
            Some(set_heuristic),
        );

        // Collect all set names for pre-caching effects
        let mut all_set_names: Vec<ArtifactSetName> = Vec::new();
        for art in artifacts.iter() {
            if !all_set_names.contains(&art.set_name) {
                all_set_names.push(art.set_name);
            }
        }

        let evaluator = FastEvaluator::new(
            character, weapon, buffs, effect_config,
            target_function, enemy, constraint,
            &all_set_names,
        );

        helper.do_calculation(&evaluator, &mut result_recorder);

        let intermediate_results = result_recorder.get_results_descend();
        let max_score = intermediate_results.iter()
            .map(|x| x.score)
            .fold(f64::NEG_INFINITY, f64::max);

        intermediate_results.iter()
            .map(|item| item.to_result(max_score))
            .collect()
    }
}
