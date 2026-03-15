/**
 * 圣遗物胚子分析工具
 * 
 * 用于判断圣遗物初始是3词条还是4词条，以及分析"好胚子长歪了"的情况。
 * 
 * 原理：
 * - 5星圣遗物副词条每次强化，从4个档位（最差、次差、次好、最好）中均等抽取
 * - 初始3词条的圣遗物到+20级：总共 3 + 5 = 8 次词条命中（3初始 + 1新增 + 4强化）
 * - 初始4词条的圣遗物到+20级：总共 4 + 5 = 9 次词条命中（4初始 + 5强化）
 * - 通过各副词条数值反推命中次数，可判断初始词条数
 */

import type { ArtifactSubStatName, IArtifact } from "@/types/artifact"

/** 5星圣遗物副词条精确档位值（最差, 次差, 次好, 最好） */
export const PRECISE_TIERS: Record<ArtifactSubStatName, [number, number, number, number]> = {
    lifeStatic:        [209.13, 239.00, 268.88, 298.75],
    lifePercentage:    [0.0408, 0.0466, 0.0525, 0.0583],
    attackStatic:      [13.62,  15.56,  17.51,  19.45],
    attackPercentage:  [0.0408, 0.0466, 0.0525, 0.0583],
    defendStatic:      [16.20,  18.52,  20.83,  23.14],
    defendPercentage:  [0.0510, 0.0583, 0.0656, 0.0729],
    recharge:          [0.0453, 0.0518, 0.0583, 0.0648],
    elementalMastery:  [16.32,  18.65,  20.98,  23.31],
    critical:          [0.0272, 0.0311, 0.0350, 0.0389],
    criticalDamage:    [0.0544, 0.0622, 0.0699, 0.0777],
}

/** 判断某个副词条是否为百分比类型 */
function isPercentageStat(name: ArtifactSubStatName): boolean {
    return [
        "lifePercentage", "attackPercentage", "defendPercentage",
        "recharge", "critical", "criticalDamage"
    ].includes(name)
}

/**
 * 推测单个副词条的命中次数范围
 * @returns [minRolls, maxRolls] 可能的命中次数范围
 */
export function estimateRollCount(
    statName: ArtifactSubStatName,
    value: number,
    star: number = 5
): [number, number] {
    if (star !== 5) {
        // 暂只支持5星
        return [1, 6]
    }

    const tiers = PRECISE_TIERS[statName]
    if (!tiers) {
        return [1, 6]
    }

    const minTier = tiers[0]
    const maxTier = tiers[3]
    // 容差：百分比词条 0.002，固定值词条 1.5
    const tolerance = isPercentageStat(statName) ? 0.002 : 1.5

    let minRolls = 9
    let maxRolls = 0

    for (let n = 1; n <= 6; n++) {
        const nMin = n * minTier
        const nMax = n * maxTier
        if (value >= nMin - tolerance && value <= nMax + tolerance) {
            if (n < minRolls) minRolls = n
            if (n > maxRolls) maxRolls = n
        }
    }

    if (minRolls > maxRolls) {
        // 无法确定，返回保守估计
        minRolls = 1
        maxRolls = Math.max(1, Math.ceil(value / minTier))
    }

    return [minRolls, maxRolls]
}

/**
 * 根据圣遗物等级，计算3词条/4词条起始时的期望总命中次数
 */
export function getExpectedTotalRolls(level: number): { three: number, four: number } {
    const enhancements = Math.floor(level / 4)
    return {
        three: 3 + enhancements,  // 3初始 + enhancements(含+4时新增1条)
        four: 4 + enhancements,   // 4初始 + enhancements(全部强化现有)
    }
}

export interface EmbryoAnalysisResult {
    /** 每个副词条的命中次数范围 */
    rollDetails: {
        name: ArtifactSubStatName,
        value: number,
        minRolls: number,
        maxRolls: number,
    }[],
    /** 总命中次数范围 */
    totalMinRolls: number,
    totalMaxRolls: number,
    /** 期望的3词条/4词条总命中 */
    expectedThree: number,
    expectedFour: number,
    /** 判断结果："three" | "four" | "ambiguous" */
    initialStatCount: "three" | "four" | "ambiguous",
    /** 用户选中的词条的合计命中次数（按大了算） */
    selectedStatRolls: number,
    /** 用户选中的词条的最小命中次数 */
    selectedStatMinRolls: number,
}

/**
 * 分析圣遗物胚子
 */
export function analyzeEmbryo(
    artifact: IArtifact,
    selectedStats: ArtifactSubStatName[] = []
): EmbryoAnalysisResult {
    const rollDetails = artifact.normalTags.map(tag => {
        const [minRolls, maxRolls] = estimateRollCount(
            tag.name as ArtifactSubStatName,
            tag.value,
            artifact.star
        )
        return {
            name: tag.name as ArtifactSubStatName,
            value: tag.value,
            minRolls,
            maxRolls,
        }
    })

    const totalMinRolls = rollDetails.reduce((sum, d) => sum + d.minRolls, 0)
    const totalMaxRolls = rollDetails.reduce((sum, d) => sum + d.maxRolls, 0)
    const { three: expectedThree, four: expectedFour } = getExpectedTotalRolls(artifact.level)

    // 判断初始词条数：按大了来算
    let initialStatCount: "three" | "four" | "ambiguous" = "ambiguous"
    if (totalMinRolls >= expectedFour) {
        initialStatCount = "four"
    } else if (totalMaxRolls <= expectedThree) {
        initialStatCount = "three"
    } else if (totalMaxRolls >= expectedFour) {
        // 有可能是4词条（按大了来算）
        initialStatCount = "four"
    } else {
        initialStatCount = "three"
    }

    // 计算选中词条的合计命中次数
    let selectedStatRolls = 0
    let selectedStatMinRolls = 0
    for (const detail of rollDetails) {
        if (selectedStats.includes(detail.name)) {
            selectedStatRolls += detail.maxRolls  // 按大了算
            selectedStatMinRolls += detail.minRolls
        }
    }

    return {
        rollDetails,
        totalMinRolls,
        totalMaxRolls,
        expectedThree,
        expectedFour,
        initialStatCount,
        selectedStatRolls,
        selectedStatMinRolls,
    }
}

