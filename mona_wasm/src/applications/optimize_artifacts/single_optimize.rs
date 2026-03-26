use std::cmp::{Ordering, Reverse};
use std::collections::{BinaryHeap, HashMap};
use crate::applications::common::{ArtifactFilterConfig, CharacterInterface, TargetFunctionInterface, WeaponInterface};
use crate::applications::optimize_artifacts::algorithm::SingleOptimizeAlgorithm;
use crate::applications::optimize_artifacts::inter::{ConstraintConfig, ConstraintSetMode, OptimizationResult, OptimizeArtifactInterface};
use crate::target_function::dsl_tf::TargetFunctionDSL;
use mona::artifacts::{Artifact, ArtifactList, ArtifactSlotName};
use mona::artifacts::effect_config::ArtifactEffectConfig;
use mona::attribute::{AttributeUtils, SimpleAttributeGraph2, AttributeCommon, AttributeName, Attribute};
use mona::buffs::Buff;
use mona::character::Character;
use mona::enemies::Enemy;
use mona::target_functions::TargetFunction;
use mona::utils;
use mona::weapon::Weapon;

pub fn optimize_single_interface_wasm(input: &OptimizeArtifactInterface, artifacts: &[&Artifact], algo: &Box<dyn SingleOptimizeAlgorithm>, count: usize) -> Vec<OptimizationResult> {
    let character = input.character.to_character();
    let weapon = input.weapon.to_weapon(&character);
    let target_function: Box<dyn TargetFunction> = if input.target_function.use_dsl {
        Box::new(TargetFunctionDSL::new(&input.target_function.dsl_source.as_ref().unwrap()))
    } else {
        input.target_function.to_target_function(&character, &weapon)
    };
    let buffs: Vec<Box<dyn Buff<SimpleAttributeGraph2>>> = input.buffs.iter().map(|x| x.to_buff()).collect();
    let artifact_config = input.artifact_config.as_ref().map(|x| x.clone().to_config());

    let default_constraint = ConstraintConfig::default();
    let constraint = input.constraint.as_ref().unwrap_or(&default_constraint);

    // Apply auto main stat filter if enabled, then filter artifacts
    let filter = ArtifactFilterConfig::from_optional_with_auto_filter(
        input.filter.clone(),
        &character,
        &weapon,
        &target_function,
        artifact_config.as_ref(),
        &buffs,
    );
    let filtered_artifacts = filter.filter_artifact(artifacts);
    let artifacts = filtered_artifacts.as_slice();

    let result = algo.optimize(
        &artifacts,
        artifact_config,
        &character,
        &weapon,
        &target_function,
        &Default::default(),
        &buffs,
        &constraint,
        count
    );

    result
}
