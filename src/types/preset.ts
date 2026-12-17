import {type ICharacter} from "@/types/character"
import {type ITargetFunction} from "@/types/targetFunction"
import {type IWeapon} from "@/types/weapon"
import type {ArtifactStatName} from "@/types/artifact"

export interface IBuffConfigGroup {
    name: string,
    config: any,
}

export interface IBuff {
    name: string,
    config: any,
    lock: boolean,
}

// 全局BUFF配置组快照
export interface IBuffConfigGroupSnapshot {
    name: string,
    buffs: IBuff[],
}

export type IBuffWithID = IBuff & { id: number }

export type IBuffWasm = Omit<IBuff, "lock">

export interface IPreset {
    name: string,
    algorithm?: PresetAlgorithm,
    artifactConfig?: any,
    artifactEffectMode?: ArtifactEffectMode,
    constraint?: IConstraint,
    dslSource?: string,
    useDSL?: boolean,
    filter?: IPresetArtifactFilter,
    character: ICharacter,
    weapon: IWeapon,
    targetFunction: ITargetFunction,
    buffs?: IBuff[],
    // BUFF配置组（可选，向后兼容）
    buffConfigGroups?: IBuffConfigGroupSnapshot[],
    activeBuffConfigGroupIndex?: number,
    resultsByGroup?: Record<number, any[]>,
    resultIndex?: number,
    artifacts?: number[],
}

export type ArtifactEffectMode = "custom" | "auto"

export type PresetAlgorithm = "AStar" | "Heuristic" | "Naive"

export interface IConstraint {
    minAtk?: number,
    minDef?: number,
    minHp?: number,
    minCritical: number,
    minCriticalDamage: number,
    minElementalMastery: number,
    minRecharge: number,
    setNames: string[]
}

export interface IPresetArtifactFilter {
    gobletMainStats: ArtifactStatName[],
    headMainStats: ArtifactStatName[],
    sandMainStats: ArtifactStatName[],
    autoByTargetFunction?: boolean,
}
