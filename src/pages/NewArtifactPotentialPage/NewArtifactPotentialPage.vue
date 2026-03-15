<template>
    <div class="root">
        <el-row>
            <el-col
                :md="6"
                :sm="24"
                class="mona-scroll-hidden left"
            >
                <select-potential-function-name v-model="potentialFunctionName"></select-potential-function-name>

                <div class="pf-detail">
                    <img v-if="!isEmbryoMode" :src="pfImage" class="pf-image" alt="图" >
                    <div class="pf-image pf-image-emoji" v-else>🧬</div>

                    <div>
                        <p class="pf-title">{{ t("pfName", potentialFunctionName) }}</p>
                        <p class="pf-description">{{ pfDescription }}</p>
                    </div>
                </div>

                <!-- 有效词条模式的配置 -->
                <div class="pf-config" v-if="!isEmbryoMode">
                    <item-config
                        v-model="potentialFunctionConfig"
                        :item-name="potentialFunctionName"
                        :configs="pfConfigConfigs"
                    ></item-config>
                </div>

                <!-- 胚子分析模式的配置 -->
                <div class="pf-config" v-else>
                    <div class="embryo-config-panel">
                        <h3 class="config-title">潜力一：初始词条数</h3>
                        <el-radio-group v-model="embryoInitialFilter">
                            <el-radio-button label="four">4词条</el-radio-button>
                            <el-radio-button label="three">3词条</el-radio-button>
                            <el-radio-button label="all">全部</el-radio-button>
                        </el-radio-group>

                        <h3 class="config-title">潜力二：关注的副词条</h3>
                        <div class="embryo-stats-list">
                            <el-checkbox-group v-model="embryoSelectedStats" :max="4">
                                <el-checkbox
                                    v-for="stat in embryoAvailableStats"
                                    :key="stat.name"
                                    :label="stat.name"
                                >{{ stat.label }}</el-checkbox>
                            </el-checkbox-group>
                        </div>
                    </div>
                </div>
            </el-col>
            <el-col
                :md="18"
                :sm="24"
                class="col-right mona-scroll-hidden"
            >
                <div>
                    <el-button
                        type="primary"
                        :icon="IconEpCpu"
                        @click="handleClickStart"
                        :disabled="isEmbryoMode && embryoSelectedStats.length === 0"
                    >{{ t("poPage.start") }}</el-button>
                </div>

                <div class="filter">
                    <span class="filter-item">
                        <span class="filter-title">{{ t("misc.artSlot") }}</span>
                        <select-artifact-slot
                            v-model="filterSlots"
                            :multiple="true"
                        ></select-artifact-slot>
                    </span>

                    <span class="filter-item">
                        <span class="filter-title">{{ t("misc.artifactSet") }}</span>
                        <select-artifact-set
                            v-model="filterSetNames"
                            :multiple="true"
                            :multiple-limit="5"
                        ></select-artifact-set>
                    </span>

                    <span class="filter-item">
                        <span class="filter-title">{{ t("misc.mainStat") }}</span>
                        <select-artifact-main-stat
                            v-model="filterMainStatNames"
                            :multiple="true"
                            :include-any="false"
                        ></select-artifact-main-stat>
                    </span>
                </div>

                <div style="margin: 0 0 20px 0">
                    <span class="filter-title">{{ t("misc.lvl") }}</span>
                    <div class="filter-level">
                        <el-input-number
                            :min="0"
                            :max="filterLevel[1]"
                            v-model="filterLevel[0]"
                        ></el-input-number>
                        ~
                        <el-input-number
                            :min="filterLevel[0]"
                            :max="20"
                            v-model="filterLevel[1]"
                        ></el-input-number>
                    </div>

                    <!-- 胚子模式的排序方式 -->
                    <template v-if="isEmbryoMode">
                        <span class="filter-title" style="margin-top: 12px; display: inline-block;">排序方式</span>
                        <div>
                            <el-radio-group v-model="embryoSortMode">
                                <el-radio-button label="asc">关注词条命中 ↑（长歪优先）</el-radio-button>
                                <el-radio-button label="desc">关注词条命中 ↓</el-radio-button>
                            </el-radio-group>
                        </div>
                    </template>
                </div>

                <!-- 有效词条模式结果 -->
                <div class="artifacts-div" v-if="!isEmbryoMode">
                    <artifact-display
                        v-for="result in artifactsToBeDisplayed"
                        :item="result[0]"
                        :extra="result[1].toFixed(2)"
                        :show-back="true"
                        :back-value="result[1] / maxScore"
                    ></artifact-display>
                </div>

                <!-- 胚子分析模式结果 -->
                <div v-if="isEmbryoMode && embryoResults.length > 0" class="embryo-summary">
                    <el-tag type="info">共 {{ embryoFilteredResults.length }} 个圣遗物</el-tag>
                    <el-tag type="warning" v-if="embryoInitialFilter === 'four'">筛选：4词条起始</el-tag>
                    <el-tag type="success" v-if="embryoSelectedStats.length > 0">
                        关注：{{ embryoSelectedStatsLabel }}
                    </el-tag>
                </div>
                <div class="artifacts-div embryo-grid" v-if="isEmbryoMode">
                    <div v-for="result in embryoPagedResults" :key="result.artifact.id"
                        class="embryo-card">
                        <artifact-display
                            :item="result.artifact"
                            :extra="getEmbryoExtra(result)"
                            :show-back="true"
                            :back-value="getEmbryoBack(result)"
                        />
                        <div class="embryo-info">
                            <el-tag :type="result.analysis.initialStatCount === 'four'
                                ? 'success' : 'warning'" size="small">
                                {{ result.analysis.initialStatCount === 'four'
                                    ? '4词条' : result.analysis.initialStatCount === 'three'
                                    ? '3词条' : '不确定' }}
                            </el-tag>
                            <span class="roll-info" v-if="embryoSelectedStats.length > 0">
                                关注命中：{{ result.analysis.selectedStatMinRolls }}~{{ result.analysis.selectedStatRolls }}次
                            </span>
                            <div class="roll-details">
                                <span v-for="d in result.analysis.rollDetails" :key="d.name"
                                    class="roll-detail-item"
                                    :class="{ highlighted: embryoSelectedStats.includes(d.name) }">
                                    {{ getEmbryoStatLabel(d.name) }}:{{ d.minRolls }}{{ d.minRolls !== d.maxRolls ? '~' + d.maxRolls : '' }}
                                </span>
                            </div>
                        </div>
                    </div>
                </div>

                <div class="pager">
                    <el-pagination
                        :total="isEmbryoMode ? embryoFilteredResults.length : filteredResults.length"
                        :page-size="20"
                        v-model:current-page="currentPage"
                        hide-on-single-page
                        layout="prev, pager, next"
                        :small="!deviceIsPC"
                    ></el-pagination>
                </div>

            </el-col>
        </el-row>
    </div>
</template>

<script setup lang="ts">
import {potentialFunctionData} from "@potentialFunction"
import {getPotentialFunctionDefaultConfig} from "@util/potentialFunction"
import {getArtifactsWasm} from "@/utils/artifacts"
import {wasmComputeArtifactPotential} from "@wasm"
import {deviceIsPC} from "@/utils/device"
import {analyzeEmbryo, type EmbryoAnalysisResult} from "@/utils/artifactEmbryo"

import SelectPotentialFunctionName from "@/components/select/SelectPotentialFunctionName.vue"
import SelectArtifactSlot from "@c/select/SelectArtifactSlot"
import SelectArtifactSet from "@/components/select/SelectArtifactSet.vue"
import SelectArtifactMainStat from "@/components/select/SelectArtifactMainStat.vue"
import ItemConfig from "@c/config/ItemConfig"
import ArtifactDisplay from "@/components/display/ArtifactDisplay.vue"
import type {ArtifactPosition, ArtifactSetName, ArtifactStatName, ArtifactSubStatName, IArtifact} from "@/types/artifact"
import {useArtifactStore} from "@/store/pinia/artifact"
import IconEpCpu from "~icons/ep/cpu"
import {useI18n} from "@/i18n/i18n"

const { t } = useI18n()

const artifactStore = useArtifactStore()

// ========== 模式切换 ==========
const potentialFunctionName = ref("ArtifactEff")
const isEmbryoMode = computed(() => potentialFunctionName.value === "EmbryoAnalysis")

// ========== 有效词条模式 ==========
const pfImage = computed(() => {
    const item = potentialFunctionData[potentialFunctionName.value]
    return item?.badge
})

const pfDescription = computed(() => {
    return t("pfDesc", potentialFunctionName.value)
})

const pfConfigConfigs = computed(() => {
    const item = potentialFunctionData[potentialFunctionName.value]
    if (item) {
        return item.config
    } else {
        return []
    }
})

const potentialFunctionConfig = ref(getPotentialFunctionDefaultConfig("ArtifactEff"))

// 有效词条结果
const results = ref<[number, number][]>([])     // [id, score][]

const maxScore = computed(() => {
    if (results.value.length > 0) {
        return results.value[0][1]
    } else {
        return Number.MAX_SAFE_INTEGER
    }
})

// ========== 胚子分析模式 ==========
const embryoAvailableStats = [
    { name: "critical" as ArtifactSubStatName, label: "暴击率" },
    { name: "criticalDamage" as ArtifactSubStatName, label: "暴击伤害" },
    { name: "attackPercentage" as ArtifactSubStatName, label: "攻击力%" },
    { name: "lifePercentage" as ArtifactSubStatName, label: "生命值%" },
    { name: "defendPercentage" as ArtifactSubStatName, label: "防御力%" },
    { name: "recharge" as ArtifactSubStatName, label: "元素充能效率" },
    { name: "elementalMastery" as ArtifactSubStatName, label: "元素精通" },
    { name: "attackStatic" as ArtifactSubStatName, label: "攻击力" },
    { name: "lifeStatic" as ArtifactSubStatName, label: "生命值" },
    { name: "defendStatic" as ArtifactSubStatName, label: "防御力" },
]

const embryoInitialFilter = ref<"three" | "four" | "all">("four")
const embryoSelectedStats = ref<ArtifactSubStatName[]>(["critical", "criticalDamage"])
const embryoSortMode = ref<"asc" | "desc">("asc")

interface EmbryoItem {
    artifact: IArtifact,
    analysis: EmbryoAnalysisResult,
}

const embryoResults = ref<EmbryoItem[]>([])

const embryoSelectedStatsLabel = computed(() => {
    return embryoSelectedStats.value.map(s => {
        const found = embryoAvailableStats.find(a => a.name === s)
        return found ? found.label : s
    }).join(", ")
})

function getEmbryoStatLabel(name: ArtifactSubStatName): string {
    const found = embryoAvailableStats.find(a => a.name === name)
    return found ? found.label : name
}

function getEmbryoExtra(result: EmbryoItem): string {
    if (embryoSelectedStats.value.length === 0) return ""
    return `关注${result.analysis.selectedStatMinRolls}~${result.analysis.selectedStatRolls}次`
}

function getEmbryoBack(result: EmbryoItem): number {
    if (embryoResults.value.length === 0) return 0
    const maxRolls = Math.max(...embryoResults.value.map(r => r.analysis.selectedStatRolls), 1)
    if (embryoSortMode.value === "asc") {
        return 1 - (result.analysis.selectedStatRolls / (maxRolls + 1))
    }
    return result.analysis.selectedStatRolls / maxRolls
}

// ========== 共用筛选 ==========
// filters
const filterSlots = ref<ArtifactPosition[]>([])
const filterSetNames = ref<ArtifactSetName[]>([])
const filterMainStatNames = ref<ArtifactStatName[]>([])
const filterLevel = ref<[number, number]>([0, 20])

// 有效词条的筛选结果
const filteredResults = computed((): [number, number][] => {
    let r = []

    for (let item of results.value) {
        const artifact = artifactStore.artifacts.value.get(item[0])
        if (!artifact) {
            continue
        }

        if (filterSlots.value.length > 0) {
            if (filterSlots.value.indexOf(artifact.position) === -1) {
                continue
            }
        }

        if (filterSetNames.value.length > 0) {
            if (filterSetNames.value.indexOf(artifact.setName) === -1) {
                continue
            }
        }

        if (filterMainStatNames.value.length > 0) {
            if (filterMainStatNames.value.indexOf(artifact.mainTag.name) === -1) {
                continue
            }
        }

        const level = artifact.level
        if (level < filterLevel.value[0] || level > filterLevel.value[1]) {
            continue
        }

        r.push(item)
    }

    return r
})

// 胚子分析的筛选结果
const embryoFilteredResults = computed((): EmbryoItem[] => {
    const filtered = embryoResults.value.filter(item => {
        const artifact = item.artifact

        if (filterSlots.value.length > 0) {
            if (filterSlots.value.indexOf(artifact.position) === -1) return false
        }
        if (filterSetNames.value.length > 0) {
            if (filterSetNames.value.indexOf(artifact.setName) === -1) return false
        }
        if (filterMainStatNames.value.length > 0) {
            if (filterMainStatNames.value.indexOf(artifact.mainTag.name) === -1) return false
        }
        const level = artifact.level
        if (level < filterLevel.value[0] || level > filterLevel.value[1]) return false

        return true
    })

    // 排序：依赖 embryoSortMode，切换时自动重新排序
    filtered.sort((a, b) => {
        if (embryoSortMode.value === "asc") {
            return a.analysis.selectedStatRolls - b.analysis.selectedStatRolls
        } else {
            return b.analysis.selectedStatRolls - a.analysis.selectedStatRolls
        }
    })

    return filtered
})

// pager
const currentPage = ref(1)

const resultsToBeDisplay = computed((): [number, number][] => {
    const p = currentPage.value
    return filteredResults.value
        .slice((p - 1) * 20, Math.min(p * 20, filteredResults.value.length))
})

const artifactsToBeDisplayed = computed((): [IArtifact, number][] => {
    const r = <[IArtifact, number][]>[]
    for (let item of resultsToBeDisplay.value) {
        const [artifactId, score] = item
        const a = artifactStore.artifacts.value.get(artifactId)
        if (a) {
            r.push([a, score])
        }
    }
    return r
})

// 胚子分析分页结果
const embryoPagedResults = computed((): EmbryoItem[] => {
    const p = currentPage.value
    return embryoFilteredResults.value.slice((p - 1) * 20, p * 20)
})

// compute
const potentialFunctionInterface = computed(() => {
    const config = potentialFunctionConfig.value
    
    // 转换配置格式以匹配 Rust 端的枚举
    let rustConfig
    if (config === "NoConfig") {
        rustConfig = "NoConfig"
    } else if (typeof config === "object" && config[potentialFunctionName.value]) {
        // 从 { ArtifactEff: {...} } 格式转换为 Rust 枚举格式
        if (potentialFunctionName.value === "ArtifactEff") {
            rustConfig = { "ArtifactEff": config[potentialFunctionName.value] }
        } else {
            rustConfig = "NoConfig"
        }
    } else {
        rustConfig = "NoConfig"
    }
    
    return {
        name: potentialFunctionName.value,
        config: rustConfig
    }
})

function handleClickStart() {
    if (isEmbryoMode.value) {
        handleEmbryoStart()
        return
    }
    handleEffStart()
}

// ========== 胚子分析计算 ==========
function handleEmbryoStart() {
    const allResults: EmbryoItem[] = []

    for (const [, artifact] of artifactStore.artifacts.value) {
        if (artifact.star !== 5) continue
        if (artifact.normalTags.length < 4) continue

        const analysis = analyzeEmbryo(artifact, embryoSelectedStats.value)

        // 潜力一筛选
        if (embryoInitialFilter.value !== "all") {
            if (analysis.initialStatCount !== embryoInitialFilter.value) continue
        }

        // 潜力二：必须同时包含所有勾选的词条
        if (embryoSelectedStats.value.length > 0) {
            const artifactStatNames = artifact.normalTags.map(tag => tag.name)
            const hasAll = embryoSelectedStats.value.every(
                stat => artifactStatNames.includes(stat)
            )
            if (!hasAll) continue
        }

        allResults.push({ artifact, analysis })
    }

    embryoResults.value = allResults
    currentPage.value = 1
}

// ========== 有效词条计算 ==========
function handleEffStart() {
    const artifactsWasm = getArtifactsWasm()
    // 不再过滤低等级圣遗物，因为已经添加了递归深度限制
    
    // 数据验证和清理
    let validArtifacts = 0
    let fixedArtifacts = 0
    artifactsWasm.forEach(artifact => {
        if (artifact.level > 20) {
            artifact.level = 20
            fixedArtifacts++
        } else if (artifact.level < 0) {
            artifact.level = 0
            fixedArtifacts++
        } else if (!Number.isInteger(artifact.level)) {
            artifact.level = Math.floor(artifact.level)
            fixedArtifacts++
        } else {
            validArtifacts++
        }
    })
    
    if (fixedArtifacts > 0) {
        console.warn(`修复了 ${fixedArtifacts} 个异常等级的圣遗物，有效圣遗物: ${validArtifacts}`)
    }
    
    const pfInterface = potentialFunctionInterface.value
    console.log("pfInterface:", pfInterface)
    console.log("potentialFunctionConfig:", potentialFunctionConfig.value)
    console.log("artifactsWasm count:", artifactsWasm.length)
    console.log("Sample artifacts levels:", artifactsWasm.slice(0, 10).map(a => a.level))

    if (artifactsWasm.length === 0) {
        ElMessage({
            message: "没有圣遗物",
            type: "warning"
        })
        return
    }

    const loading = ElLoading.service({
        text: t("misc", "monaCalculating") + " 0%",
        lock: true,
        fullscreen: true
    })

    // 创建一个带进度回调的版本
    const originalLog = console.log
    let isHighPerformanceMode = true  // 假设开始是高性能模式
    
    console.log = function(message: any, ...args: any[]) {
        if (typeof message === 'string') {
            if (message.includes('计算进度:')) {
                // 批处理模式的进度更新
                isHighPerformanceMode = false
                const match = message.match(/(\d+)%/)
                if (match) {
                    loading.setText(t("misc", "monaCalculatingProgress").replace('{0}', match[1]))
                }
            } else if (message.includes('high-performance') || message.includes('High-performance')) {
                // 高性能模式消息
                if (message.includes('Starting')) {
                    loading.setText(t("misc", "monaCalculatingHighPerf"))
                } else if (message.includes('completed')) {
                    loading.setText(t("misc", "monaCalculatingComplete"))
                }
            } else if (message.includes('safe batch processing') || message.includes('Starting safe')) {
                // 切换到安全模式
                isHighPerformanceMode = false
                loading.setText(t("misc", "monaCalculatingSafe"))
            }
        }
        originalLog.call(console, message, ...args)
    }

    wasmComputeArtifactPotential(pfInterface, artifactsWasm, 600000).then((res: any) => {
        // console.log(results)
        results.value = res
    }).catch((e: any) => {
        console.log(e)
        ElMessage({
            message: e,
            type: "error"
        })
    }).finally(() => {
        // 恢复原始的 console.log
        console.log = originalLog
        loading.close()
    })
}

// export default {

//     watch: {
//         potentialFunctionName(newValue, oldValue) {
//             if (newValue === oldValue) {
//                 return
//             }
//
//             const item = potentialFunctionData[newValue]
//             const configConfigs = item.config ?? []
//             if (configConfigs.length === 0) {
//                 this.potentialFunctionConfig = "NoConfig"
//             } else {
//                 let defaultConfig = {}
//                 for (const config of configConfigs) {
//                     defaultConfig[config.name] = config.default
//                 }
//
//                 this.potentialFunctionConfig = {
//                     [newValue]: defaultConfig
//                 }
//             }
//         }
//     }
// }
</script>

<style scoped lang="scss">
@media only screen and (min-width: 992px) {
    .left, .col-right {
        height: calc(100vh - 2 * 24px);
    }

    .col-right {
        padding-left: 16px;
    }

    .filter-title {
        margin-bottom: 4px;
    }

    .filter {
        display: flex;
        align-items: center;
        gap: 4px;
        margin: 16px 0;

        .filter-item {
            flex: 1;


            .el-select {
                width: 100%;
            }
        }
    }
}

@media only screen and (max-width: 992px) {
    .left {
        margin-bottom: 16px;
    }
    .filter-title {
        margin: 4px 0;
        display: inline-block;
    }

    .filter {
        .filter-item {
            .el-select {
                width: 100%;
            }

            display: block;
        }
    }

    .filter-level {
        display: flex;
        align-items: center;
        gap: 8px;
        .el-input-number {
            flex: 1;
        }
    }
}

.filter-title {
    font-size: 0.8rem;
    color: #606266;
}

.pf-detail {
    margin-top: 20px;
    display: flex;
    align-items: flex-start;

    .pf-image {
        height: 64px;
        width: 64px;
        border-radius: 64px;
        margin-right: 8px;
    }

    .pf-title {
        font-weight: bold;
        font-size: 0.9rem;
        margin: 0 0 12px 0;
    }

    .pf-description {
        font-size: 0.8rem;
        margin: 0;
        color: #606266;
    }
}

.pf-config {
    margin-top: 20px;
}

.col-right {
    position: relative;
}

.pager {
    margin-top: 16px;

}

.artifacts-div {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(160px, 1fr));
    gap: 4px;
}

// 胚子分析模式的样式
.pf-image-emoji {
    display: flex;
    align-items: center;
    justify-content: center;
    font-size: 36px;
    background: linear-gradient(135deg, #e6f7ff, #f0f5ff);
    flex-shrink: 0;
}

.embryo-config-panel {
    .config-title {
        font-size: 1rem;
        color: #303133;
        margin: 16px 0 10px 0;
        font-weight: 600;

        &:first-child {
            margin-top: 0;
        }
    }

    .el-radio-group {
        .el-radio-button {
            :deep(.el-radio-button__inner) {
                font-size: 0.9rem;
                padding: 8px 16px;
            }
        }
    }
}

.embryo-stats-list {
    .el-checkbox-group {
        display: flex;
        flex-direction: column;
        gap: 6px;
    }

    .el-checkbox {
        margin-right: 0;
        height: auto;

        :deep(.el-checkbox__label) {
            font-size: 0.9rem;
        }
    }
}

.embryo-summary {
    margin: 12px 0;
    display: flex;
    gap: 8px;
    flex-wrap: wrap;
}

.embryo-grid {
    grid-template-columns: repeat(auto-fill, minmax(240px, 1fr)) !important;
}

.embryo-card {
    border: 1px solid #e4e7ed;
    border-radius: 8px;
    padding: 8px;
    background: #fafafa;
    transition: box-shadow 0.2s;

    &:hover {
        box-shadow: 0 2px 12px rgba(0,0,0,0.1);
    }
}

.embryo-info {
    margin-top: 6px;
    font-size: 0.75rem;

    .roll-info {
        margin-left: 6px;
        color: #409eff;
        font-weight: 600;
    }
}

.roll-details {
    margin-top: 4px;
    display: flex;
    flex-wrap: wrap;
    gap: 4px;
}

.roll-detail-item {
    font-size: 0.7rem;
    color: #909399;
    background: #f0f2f5;
    padding: 1px 4px;
    border-radius: 3px;

    &.highlighted {
        background: #e6f7ff;
        color: #1890ff;
        font-weight: 600;
    }
}
</style>