<template>
    <div class="ranking-page">
        <div class="ranking-header">
            <div class="header-text">
                <h2 class="ranking-title">练度排行榜</h2>
                <p class="ranking-subtitle">全服角色练度排名，支持按命座、武器、精炼、圣遗物套装筛选</p>
            </div>
            <div class="uid-search">
                <el-input
                    v-model="searchUid"
                    placeholder="输入 UID 查询排名"
                    maxlength="10"
                    clearable
                    :disabled="searching || syncing"
                    class="uid-input"
                    @keyup.enter="searchMyRank"
                    @clear="handleClearSearch"
                />
                <el-button type="primary" :loading="searching" :disabled="syncing" @click="searchMyRank">查询</el-button>
            </div>
        </div>

        <div v-if="searchStatus" class="search-status" :class="'status-' + searchStatus">
            <div class="search-status-main">
                <span v-if="searchStatus === 'querying' || searchStatus === 'syncing'" class="status-spinner"></span>
                <span v-else class="status-icon">{{ searchStatusIcon }}</span>
                <span class="status-text">{{ searchMessage }}</span>
            </div>
            <div v-if="searchStatus === 'not_found' || searchStatus === 'found'" class="search-status-actions">
                <el-button
                    size="small"
                    :type="searchStatus === 'not_found' ? 'primary' : 'default'"
                    :plain="searchStatus === 'found'"
                    :loading="syncing"
                    @click="syncMyRank"
                >
                    {{ searchStatus === 'not_found' ? '从游戏拉取数据' : '重新拉取数据' }}
                </el-button>
            </div>
        </div>

        <div class="filter-bar">
            <select-character
                :model-value="selectedCharacter"
                class="filter-select char-select"
                @update:modelValue="handleCharacterChange"
            />

            <el-select
                v-model="filterConstellation"
                class="filter-select small-select"
                @change="handleFilterChange"
            >
                <el-option :value="-1" label="不限命座" />
                <el-option v-for="c in 7" :key="c - 1" :value="c - 1" :label="`${c - 1} 命`" />
            </el-select>

            <select-weapon
                :model-value="filterWeapon"
                :type="selectedCharWeaponType"
                clearable
                filterable
                class="filter-select weapon-select"
                @update:modelValue="handleWeaponFilterChange"
            />

            <el-select
                v-model="filterRefine"
                class="filter-select small-select"
                @change="handleFilterChange"
            >
                <el-option :value="-1" label="不限精炼" />
                <el-option v-for="r in 5" :key="r" :value="r" :label="`精 ${r}`" />
            </el-select>

            <select-artifact-set
                :model-value="filterArtifactSet"
                clearable
                filterable
                placeholder="圣遗物套装"
                class="filter-select artifact-select"
                @update:modelValue="handleArtifactSetFilterChange"
            />

            <el-select
                v-if="tfOptions.length > 1"
                v-model="selectedTargetFunc"
                class="filter-select tf-select"
                @change="handleTargetFuncChange"
            >
                <el-option
                    v-for="tf in tfOptions"
                    :key="tf"
                    :label="tfDisplayName(tf)"
                    :value="tf"
                />
            </el-select>
        </div>

        <div class="tab-bar">
            <button
                class="tab-btn"
                :class="{ active: activeTab === 'damage' }"
                @click="switchTab('damage')"
            >
                伤害排行
            </button>
            <button
                class="tab-btn"
                :class="{ active: activeTab === 'artifact' }"
                @click="switchTab('artifact')"
            >
                圣遗物分排行
            </button>
        </div>

        <div v-if="myRank" class="my-rank-card">
            <div class="my-rank-header">
                <span class="my-rank-title">我的排名</span>
                <span class="my-rank-uid">UID: {{ myRank.uid }}</span>
            </div>
            <div class="my-rank-body">
                <div class="rank-big">
                    <span class="rank-number">#{{ myRank.rank }}</span>
                    <span class="rank-total">/ {{ myRank.total }}</span>
                </div>
                <div class="rank-details">
                    <div class="rank-detail-item">
                        <span class="detail-label">期望值</span>
                        <span class="detail-value">{{ formatNumber(myRank.value) }}</span>
                    </div>
                    <div class="rank-detail-item">
                        <span class="detail-label">超越</span>
                        <span class="detail-value percentile">{{ myRank.percentile.toFixed(1) }}%</span>
                    </div>
                </div>
            </div>
        </div>

        <div v-if="!loading && !error && podiumList.length > 0" class="podium-section">
            <div class="podium">
                <div
                    v-for="entry in podiumList"
                    :key="entry.item.rank"
                    class="podium-item"
                    :class="entry.cls"
                >
                    <div class="podium-medal">{{ entry.medal }}</div>
                    <div class="podium-avatar-wrap">
                        <img v-if="charAvatarUrl" :src="charAvatarUrl" class="podium-avatar-img" />
                        <span v-else class="podium-avatar-ph">{{ selectedCharName.charAt(0) }}</span>
                    </div>
                    <span class="podium-uid">{{ maskUid(entry.item.uid) }}</span>
                    <span class="podium-info">命之座：{{ entry.item.constellation ?? '-' }} 命</span>
                    <span class="podium-info">
                        圣遗物分：{{ entry.item.artifact_score != null ? entry.item.artifact_score.toFixed(1) : '-' }}
                    </span>
                    <span class="podium-info highlight">期望值：{{ formatNumber(entry.item.value) }}</span>
                </div>
            </div>
        </div>

        <div class="leaderboard-section">
            <div v-if="loading" class="state-block">
                <div class="loading-spinner"></div>
                <span class="state-text">加载中...</span>
            </div>

            <div v-else-if="error" class="inline-error" :class="errorKindClass">
                <span class="inline-error-icon">{{ errorIcon }}</span>
                <div class="inline-error-body">
                    <span class="inline-error-text">{{ error }}</span>
                    <span v-if="retryCountdown > 0" class="inline-error-countdown">{{ retryCountdown }}s 后可重试</span>
                </div>
                <el-button v-if="canRetryNow" size="small" @click="fetchList">重试</el-button>
            </div>

            <div v-else-if="leaderboard.length === 0" class="state-block">
                <el-empty description="暂无排名数据" />
                <span class="state-tip">该角色还没有玩家上榜</span>
            </div>

            <template v-else>
                <el-table
                    :data="leaderboard"
                    class="ranking-table"
                    row-key="rank"
                    @row-click="openDetail"
                >
                    <el-table-column label="排名" width="80" align="center">
                        <template #default="{ row }">
                            <span class="rank-num" :class="'top-' + Math.min(row.rank, 4)">#{{ row.rank }}</span>
                        </template>
                    </el-table-column>

                    <el-table-column label="角色" width="220">
                        <template #default="{ row }">
                            <div class="char-cell">
                                <div class="icon-wrap">
                                    <img v-if="charAvatarUrl" :src="charAvatarUrl" class="cell-avatar" />
                                    <span v-else class="cell-avatar-ph">{{ selectedCharName.charAt(0) }}</span>
                                    <span class="cell-cons" :class="'cons-c' + (row.constellation || 0)">
                                        {{ row.constellation ?? '?' }}
                                    </span>
                                </div>
                                <div v-if="getWeaponUrl(row.weapon_name)" class="icon-wrap">
                                    <img :src="getWeaponUrl(row.weapon_name)" class="cell-weapon" />
                                    <span v-if="row.weapon_refine" class="cell-refine">{{ row.weapon_refine }}</span>
                                </div>
                            </div>
                        </template>
                    </el-table-column>

                    <el-table-column label="UID" min-width="150">
                        <template #default="{ row }">
                            <span class="uid-text">{{ maskUid(row.uid) }}</span>
                        </template>
                    </el-table-column>

                    <el-table-column label="圣遗物分" min-width="280">
                        <template #default="{ row }">
                            <div class="artifact-cell">
                                <div class="artifact-set-icons">
                                    <img
                                        v-for="(s, i) in getArtifactSetIcons(row.artifact_sets)"
                                        :key="i"
                                        :src="s"
                                        class="set-icon-mini"
                                    />
                                </div>
                                <span class="artifact-score-text">
                                    {{ row.artifact_score != null ? row.artifact_score.toFixed(1) : '-' }}
                                </span>
                            </div>
                        </template>
                    </el-table-column>

                    <el-table-column label="期望值" min-width="150" align="right">
                        <template #default="{ row }">
                            <span class="value-text">{{ formatNumber(row.value) }}</span>
                        </template>
                    </el-table-column>
                </el-table>

                <div class="pagination-wrap">
                    <span class="total-text">共 {{ totalCount }} 条</span>
                    <el-pagination
                        :current-page="currentPage"
                        :page-size="pageSize"
                        :total="totalCount"
                        layout="prev, pager, next"
                        background
                        @current-change="handlePageChange"
                    />
                </div>
            </template>
        </div>

        <el-dialog v-model="detailVisible" title="排行榜详情" width="860px">
            <div v-if="detailItem" class="detail-content">
                <div class="detail-info">
                    <div class="detail-row">
                        <span class="detail-key">角色</span>
                        <span>{{ selectedCharName }}</span>
                    </div>
                    <div class="detail-row">
                        <span class="detail-key">排名</span>
                        <span>#{{ detailItem.rank }} / {{ totalCount }}</span>
                    </div>
                    <div class="detail-row">
                        <span class="detail-key">UID</span>
                        <span>{{ maskUid(detailItem.uid) }}</span>
                    </div>
                    <div class="detail-row">
                        <span class="detail-key">命之座</span>
                        <span>{{ detailItem.constellation ?? '-' }} 命</span>
                    </div>
                    <div class="detail-row">
                        <span class="detail-key">武器</span>
                        <span>
                            {{ weaponCN(detailItem.weapon_name) }}
                            <template v-if="detailItem.weapon_refine"> 精 {{ detailItem.weapon_refine }}</template>
                        </span>
                    </div>
                    <div class="detail-row">
                        <span class="detail-key">圣遗物分</span>
                        <span>{{ detailItem.artifact_score != null ? detailItem.artifact_score.toFixed(1) : '-' }}</span>
                    </div>
                    <div class="detail-row">
                        <span class="detail-key">期望值</span>
                        <span>{{ formatNumber(detailItem.value) }}</span>
                    </div>
                    <div class="detail-row">
                        <span class="detail-key">套装</span>
                        <span>{{ getArtifactSetNames(detailItem.artifact_sets) }}</span>
                    </div>
                </div>

                <div class="detail-section">
                    <div class="detail-section-title">圣遗物</div>
                    <div v-if="detailLoading" class="detail-loading">加载圣遗物中...</div>
                    <div v-else-if="detailProfileError" class="detail-tip">{{ detailProfileError }}</div>
                    <div v-else-if="detailArtifacts.length === 0" class="detail-tip">暂无圣遗物详情数据</div>
                    <div v-else class="artifact-grid">
                        <artifact-display
                            v-for="art in detailArtifacts"
                            :key="art.position"
                            :item="art"
                            :buttons="false"
                        />
                    </div>
                </div>
            </div>
        </el-dialog>
    </div>
</template>

<script>
import { ElMessage } from "element-plus"
import { useI18n } from "@/i18n/i18n"
import { characterData } from "@character"
import { weaponData } from "@weapon"
import { artifactsData } from "@artifact"
import SelectCharacter from "@/components/select/SelectCharacter.vue"
import SelectWeapon from "@/components/select/SelectWeapon.vue"
import SelectArtifactSet from "@/components/select/SelectArtifactSet.vue"
import ArtifactDisplay from "@/components/display/ArtifactDisplay.vue"
import {
    getLeaderboard,
    queryRank,
    refreshRank,
    getRankStats,
    getRankProfile,
    listTargetFunctions,
} from "@/api/ranking"

const ENKA_SLOT_TO_POSITION = {
    EQUIP_BRACER: "flower",
    EQUIP_NECKLACE: "feather",
    EQUIP_SHOES: "sand",
    EQUIP_RING: "cup",
    EQUIP_DRESS: "head",
}

const ENKA_STAT_TO_MONA = {
    FIGHT_PROP_HP: "lifeStatic",
    FIGHT_PROP_HP_PERCENT: "lifePercentage",
    FIGHT_PROP_ATTACK: "attackStatic",
    FIGHT_PROP_ATTACK_PERCENT: "attackPercentage",
    FIGHT_PROP_DEFENSE: "defendStatic",
    FIGHT_PROP_DEFENSE_PERCENT: "defendPercentage",
    FIGHT_PROP_CRITICAL: "critical",
    FIGHT_PROP_CRITICAL_HURT: "criticalDamage",
    FIGHT_PROP_CHARGE_EFFICIENCY: "recharge",
    FIGHT_PROP_ELEMENT_MASTERY: "elementalMastery",
    FIGHT_PROP_HEAL_ADD: "cureEffect",
    FIGHT_PROP_PHYSICAL_ADD_HURT: "physicalBonus",
    FIGHT_PROP_FIRE_ADD_HURT: "fireBonus",
    FIGHT_PROP_ELEC_ADD_HURT: "thunderBonus",
    FIGHT_PROP_WATER_ADD_HURT: "waterBonus",
    FIGHT_PROP_WIND_ADD_HURT: "windBonus",
    FIGHT_PROP_ICE_ADD_HURT: "iceBonus",
    FIGHT_PROP_ROCK_ADD_HURT: "rockBonus",
    FIGHT_PROP_GRASS_ADD_HURT: "dendroBonus",
}

const ENKA_PERCENT_STATS = new Set([
    "lifePercentage", "attackPercentage", "defendPercentage",
    "critical", "criticalDamage", "recharge", "cureEffect",
    "physicalBonus", "fireBonus", "thunderBonus", "waterBonus",
    "windBonus", "iceBonus", "rockBonus", "dendroBonus",
])

// 这些套装的 internalId 与 Enka SetId 不一致，单独补映射
const ARTIFACT_SET_ID_OVERRIDES = {
    15041: "RealmMirrorNight",
    15042: "SpinMoonSerenade",
    15043: "AubadeOfMorningstarAndMoon",
    15044: "ADayCarvedFromRisingWinds",
    15045: "HeavensGift",
    15046: "DisenchantmentInDeepShadow",
    15047: "scarletProof",
    15048: "heartOfTheFurnace",
}

export default {
    name: "RankingPage",
    components: {
        SelectCharacter,
        SelectWeapon,
        SelectArtifactSet,
        ArtifactDisplay,
    },
    setup() {
        const { t, ta } = useI18n()
        return { t, ta }
    },
    data() {
        return {
            selectedCharacter: "",
            filterConstellation: -1,
            filterWeapon: "",
            filterRefine: -1,
            filterArtifactSet: "",

            tfOptions: [],
            selectedTargetFunc: "",

            activeTab: "damage",

            searchUid: "",
            myRank: null,
            searching: false,
            syncing: false,
            searchStatus: "",
            searchMessage: "",
            searchErrorDetail: null,
            leaderboard: [],
            currentPage: 1,
            pageSize: 20,
            totalCount: 0,
            loading: false,
            error: "",
            errorDetail: null,
            retryCountdown: 0,

            detailVisible: false,
            detailItem: null,
            detailLoading: false,
            detailArtifacts: [],
            detailProfileError: "",
        }
    },
    computed: {
        selectedCharMeta() {
            return characterData[this.selectedCharacter] || null
        },
        selectedCharName() {
            const c = this.selectedCharMeta
            return c ? (this.ta(c.nameLocale) || c.name) : ""
        },
        selectedCharWeaponType() {
            return this.selectedCharMeta?.weapon || ""
        },
        artifactKeyBySetId() {
            const map = { ...ARTIFACT_SET_ID_OVERRIDES }
            for (const [key, data] of Object.entries(artifactsData)) {
                if (data && data.internalId) {
                    map[data.internalId] = key
                }
            }
            return map
        },
        charAvatarUrl() {
            return this.selectedCharMeta?.avatar || ""
        },
        searchStatusIcon() {
            const map = { found: "✅", not_found: "ℹ️", error: "⚠️" }
            return map[this.searchStatus] || ""
        },
        totalPages() {
            return Math.ceil(this.totalCount / this.pageSize) || 1
        },
        topThree() {
            return this.leaderboard.filter(item => item.rank <= 3)
        },
        podiumList() {
            const [first, second, third] = this.topThree
            return [
                second && { cls: "second", medal: "🥈", item: second },
                first && { cls: "first", medal: "🥇", item: first },
                third && { cls: "third", medal: "🥉", item: third },
            ].filter(Boolean)
        },
        errorKindClass() {
            const d = this.errorDetail
            if (!d) return ""
            if (d.isRateLimited) return "err-rate"
            if (d.isUpstream) return "err-upstream"
            if (d.isNetworkError) return "err-network"
            if (d.isServerError) return "err-server"
            return ""
        },
        errorIcon() {
            const d = this.errorDetail
            if (!d) return "⚠"
            if (d.isRateLimited) return "⏳"
            if (d.isUpstream) return "🔌"
            if (d.isNetworkError) return "📡"
            return "⚠"
        },
        canRetryNow() {
            const d = this.errorDetail
            if (!d) return false
            if (d.isRateLimited && this.retryCountdown > 0) return false
            return d.isUpstream || d.isNetworkError || d.isServerError || d.isRateLimited
        },
    },
    async mounted() {
        const keys = Object.keys(characterData).reverse()
        const defaultCharacter = "Anastasya"
        const first = (
            characterData[defaultCharacter] && this.filterRankingCharacter(defaultCharacter)
                ? defaultCharacter
                : keys.find(k => this.filterRankingCharacter(k))
        ) || ""
        if (first) {
            this.selectedCharacter = first
            await this.loadTargetFuncs(first)
            await this.reload()
        }
    },
    beforeUnmount() {
        this._stopRetryCountdown()
        this._cancelSyncPolling()
    },
    deactivated() {
        this._stopRetryCountdown()
        this._cancelSyncPolling()
    },
    methods: {
        async loadTargetFuncs(charKey) {
            try {
                const r = await listTargetFunctions(charKey)
                const names = Array.isArray(r && r.names) ? r.names : []
                this.tfOptions = names
                this.selectedTargetFunc = names.find(n => n === charKey + "Default") || names[0] || (charKey + "Default")
            } catch (e) {
                this.tfOptions = []
                this.selectedTargetFunc = charKey + "Default"
            }
        },

        filterRankingCharacter(name) {
            return !/^(Aether|Manekina)/.test(name)
        },

        async handleCharacterChange(charKey) {
            if (!charKey) return
            this.selectedCharacter = charKey
            this.filterWeapon = ""
            this.filterRefine = -1
            this.myRank = null
            this.detailVisible = false
            this._cancelSyncPolling()
            this._clearSearchState()
            await this.loadTargetFuncs(charKey)
            await this.reload()
        },

        handleWeaponFilterChange(weaponKey) {
            this.filterWeapon = typeof weaponKey === "string" ? weaponKey : ""
            this.handleFilterChange()
        },

        handleArtifactSetFilterChange(setKey) {
            const value = Array.isArray(setKey) ? (setKey[0] || "") : setKey
            this.filterArtifactSet = value || ""
            this.handleFilterChange()
        },

        handleFilterChange() {
            this.reload()
        },

        switchTab(tab) {
            if (this.activeTab === tab) return
            this.activeTab = tab
            this.reload()
        },

        async reload() {
            this.currentPage = 1
            await this.fetchList()
        },

        async handlePageChange(page) {
            if (page < 1 || page > this.totalPages) return
            this.currentPage = page
            await this.fetchList()
        },

        async fetchList() {
            if (!this.selectedCharacter) return
            this.reqToken = (this.reqToken || 0) + 1
            const token = this.reqToken
            this.loading = true
            this._clearError()
            try {
                const targetFunc = this.selectedTargetFunc || (this.selectedCharacter + "Default")
                const filters = {
                    target_func: targetFunc,
                    sort_by: this.activeTab,
                }
                if (this.filterConstellation >= 0) filters.constellation = this.filterConstellation
                if (this.filterWeapon) filters.weapon_name = this.filterWeapon
                if (this.filterRefine > 0) filters.weapon_refine = this.filterRefine
                if (this.filterArtifactSet) filters.artifact_sets = this.filterArtifactSet

                const rawUid = String(this.searchUid || "").trim()
                const uidNum = rawUid ? Number(rawUid) : null
                const validUid = Number.isInteger(uidNum) && uidNum >= 100000000 && uidNum <= 9999999999

                const tasks = [
                    getLeaderboard(this.selectedCharacter, filters, this.currentPage, this.pageSize),
                ]
                if (validUid) {
                    tasks.push(getRankStats(this.selectedCharacter, targetFunc, uidNum))
                }
                const [lb, st] = await Promise.all(tasks)
                if (token !== this.reqToken) return

                this.leaderboard = (lb && lb.items) || []
                this.totalCount = (lb && lb.total) || 0
                if (validUid && st && st.my_value !== null && st.my_value !== undefined) {
                    this.myRank = this._buildMyRank({
                        uid: rawUid,
                        rank: st.my_rank,
                        total: st.total,
                        value: st.my_value,
                    })
                } else {
                    this.myRank = null
                }
            } catch (e) {
                if (token !== this.reqToken) return
                this._applyError(e, "加载失败")
                console.error("排名数据加载失败:", e)
            } finally {
                if (token === this.reqToken) {
                    this.loading = false
                }
            }
        },

        _buildMyRank(src) {
            const total = Number(src.total) || 0
            const rank = Number(src.rank) || 0
            let percentile
            if (typeof src.percentile === "number") {
                percentile = src.percentile
            } else {
                percentile = total > 0 ? (1 - (rank - 1) / total) * 100 : 100
            }
            if (!Number.isFinite(percentile)) percentile = 0
            percentile = Math.max(0, Math.min(100, percentile))
            return {
                uid: src.uid,
                rank,
                total,
                value: src.value,
                percentile,
            }
        },

        async searchMyRank() {
            if (this.searching || this.syncing) return
            this._cancelSyncPolling()
            this._clearSearchState()
            const raw = String(this.searchUid || "").trim()
            this.searchUid = raw
            if (!raw) {
                ElMessage.warning("请输入 UID")
                this.myRank = null
                return
            }
            if (!/^\d{9,10}$/.test(raw)) {
                ElMessage.warning("请输入正确的 9-10 位 UID")
                return
            }
            this.searching = true
            this.searchStatus = "querying"
            this.searchMessage = `正在查询 UID ${raw} 在${this.selectedCharName || "当前角色"}的排名...`
            try {
                const targetFunc = this.selectedTargetFunc || (this.selectedCharacter + "Default")
                const results = await queryRank(Number(raw), this.selectedCharacter, targetFunc)
                if (Array.isArray(results) && results.length > 0) {
                    const r = results[0]
                    this.myRank = this._buildMyRank({
                        uid: raw,
                        rank: r.rank,
                        total: r.total,
                        value: r.value,
                        percentile: r.percentile,
                    })
                    this.searchStatus = "found"
                    this.searchMessage = `已找到 UID ${raw} 在${this.selectedCharName || "当前角色"}的排名`
                } else {
                    this.myRank = null
                    this.searchStatus = "not_found"
                    this.searchMessage = `云端暂未收录 UID ${raw} 在该角色下的排名数据，可点击右侧按钮让后端从游戏拉取并计算`
                }
            } catch (e) {
                this.myRank = null
                this._setSearchError(e, "查询失败")
            } finally {
                this.searching = false
            }
        },

        /**
         * 调用后端 /api/v1/rank/refresh 拉取游戏数据并计算排名。
         * 后端为异步入队（202），之后轮询 queryRank 直到出现结果或超时。
         */
        async syncMyRank() {
            if (this.syncing || this.searching) return
            const raw = String(this.searchUid || "").trim()
            if (!/^\d{9,10}$/.test(raw)) {
                ElMessage.warning("请输入正确的 9-10 位 UID")
                return
            }
            this._cancelSyncPolling()
            this._clearSearchState()
            const token = (this._syncToken || 0) + 1
            this._syncToken = token
            const charName = this.selectedCharName || this.selectedCharacter
            const targetFunc = this.selectedTargetFunc || (this.selectedCharacter + "Default")

            const beforeList = await this._safeQueryAllRank(raw)
            if (token !== this._syncToken) return
            const beforeTarget = beforeList.find(item =>
                item.character_key === this.selectedCharacter && item.target_func === targetFunc
            )
            const beforeTargetUpdatedAt = beforeTarget ? beforeTarget.updated_at : ""
            const beforeMaxUpdatedAt = this._maxUpdatedAt(beforeList)

            this.syncing = true
            this.searchStatus = "syncing"
            this.searchMessage = `已提交 UID ${raw}，后端正在从游戏拉取数据并计算排名...`
            try {
                const resp = await refreshRank(Number(raw))
                if (token !== this._syncToken) return
                const depth = resp && resp.queue_depth ? `（当前队列 ${resp.queue_depth}）` : ""
                this._syncDepthText = depth
                const submittedAt = Date.now()
                this.searchMessage = `UID ${raw} 已提交，后端正在拉取并计算排名${depth}，通常需要 10~30 秒，请稍候...`

                const pollResult = await this._pollSyncResult(
                    raw, token, charName, targetFunc,
                    beforeTargetUpdatedAt, beforeMaxUpdatedAt, submittedAt,
                )
                if (token !== this._syncToken) return

                if (pollResult.kind === "found") {
                    this.searchStatus = "found"
                    this.searchMessage = `已获取到 UID ${raw} 在${charName}的最新排名`
                    ElMessage.success("排名已更新")
                } else if (pollResult.kind === "missing_character") {
                    this.searchStatus = "not_found"
                    const rolesText = pollResult.roles.length ? `（当前展柜角色：${pollResult.roles.join("、")}）` : ""
                    this.searchMessage = `后端已完成 UID ${raw} 的刷新，但该玩家展柜中未展示${charName}${rolesText}，因此无法为${charName}生成排名。请在游戏内把${charName}放入展柜后重试`
                } else {
                    this.searchStatus = "not_found"
                    this.searchMessage = `已提交刷新，但暂未获取到 UID ${raw} 在${charName}的排名数据。可能是该玩家展柜未展示${charName}，或游戏数据拉取失败，请稍后在游戏内调整展柜后重试`
                }
            } catch (e) {
                if (token !== this._syncToken) return
                this._setSearchError(e, "拉取数据失败")
            } finally {
                if (token === this._syncToken) {
                    this.syncing = false
                }
            }
        },

        async _safeQueryAllRank(uid) {
            try {
                const r = await queryRank(Number(uid))
                return Array.isArray(r) ? r : []
            } catch (_) {
                return []
            }
        },

        _maxUpdatedAt(list) {
            let max = 0
            for (const item of list) {
                const t = item && item.updated_at ? Date.parse(item.updated_at) : 0
                if (t > max) max = t
            }
            return max
        },

        _rolesFromRankList(list) {
            return Array.from(new Set(list.map(item => {
                const meta = characterData[item.character_key]
                return meta ? (this.ta(meta.nameLocale) || item.character_key) : item.character_key
            })))
        },

        async _pollSyncResult(uid, token, charName, targetFunc, beforeTargetUpdatedAt, beforeMaxUpdatedAt, submittedAt) {
            const maxAttempts = 15
            const intervalMs = 2000
            const depthText = this._syncDepthText || ""
            for (let i = 0; i < maxAttempts; i++) {
                await new Promise(resolve => setTimeout(resolve, intervalMs))
                if (token !== this._syncToken) return { kind: "cancelled" }
                const elapsed = Math.round((Date.now() - submittedAt) / 1000)
                this.searchMessage = `UID ${uid} 已提交，后端正在拉取并计算排名${depthText}，已等待 ${elapsed} 秒...`
                try {
                    const list = await this._safeQueryAllRank(uid)
                    if (token !== this._syncToken) return { kind: "cancelled" }
                    // _safeQueryAllRank 吞掉异常会返回 []，只有在拿到非空列表时做判断
                    if (list.length > 0) {
                        const targetRow = list.find(item =>
                            item.character_key === this.selectedCharacter && item.target_func === targetFunc
                        )
                        if (targetRow && targetRow.updated_at !== beforeTargetUpdatedAt) {
                            this.myRank = this._buildMyRank({
                                uid,
                                rank: targetRow.rank,
                                total: targetRow.total,
                                value: targetRow.value,
                                percentile: targetRow.percentile,
                            })
                            return { kind: "found" }
                        }
                        // 其他角色已刷新但目标角色没有（或仍是旧记录）→ 说明后端处理完了，但展柜里没有目标角色
                        const maxNow = this._maxUpdatedAt(list)
                        if (maxNow > beforeMaxUpdatedAt && (!targetRow || targetRow.updated_at === beforeTargetUpdatedAt)) {
                            return { kind: "missing_character", roles: this._rolesFromRankList(list) }
                        }
                    }
                } catch (_) {
                    // 轮询期间网络波动忽略，继续等下一次
                }
            }
            return { kind: "timeout" }
        },

        _cancelSyncPolling() {
            this._syncToken = (this._syncToken || 0) + 1
            this.syncing = false
        },

        _clearSearchState() {
            this.searchStatus = ""
            this.searchMessage = ""
            this.searchErrorDetail = null
        },

        _setSearchError(e, fallbackMsg) {
            this.searchStatus = "error"
            this.searchErrorDetail = e
                ? {
                    statusCode: e.statusCode,
                    isRateLimited: !!e.isRateLimited,
                    isUpstream: !!e.isUpstream,
                    isNetworkError: !!e.isNetworkError,
                    isServerError: !!e.isServerError,
                    retryAfter: e.retryAfter,
                }
                : null
            let msg = (e && e.message) || fallbackMsg
            if (e && e.retryAfter && !msg.includes(String(e.retryAfter))) {
                msg += `（${e.retryAfter} 秒后可重试）`
            }
            this.searchMessage = msg
        },

        handleClearSearch() {
            this._cancelSyncPolling()
            this.searchUid = ""
            this.myRank = null
            this._clearSearchState()
            this._clearError()
        },

        _applyError(e, fallbackMsg = "加载失败") {
            this.error = (e && e.message) || fallbackMsg
            this.errorDetail = e
                ? {
                    statusCode: e.statusCode,
                    isRateLimited: !!e.isRateLimited,
                    isUpstream: !!e.isUpstream,
                    isNetworkError: !!e.isNetworkError,
                    isServerError: !!e.isServerError,
                    retryAfter: e.retryAfter,
                }
                : null
            if (this.errorDetail && this.errorDetail.isRateLimited && this.errorDetail.retryAfter > 0) {
                this._startRetryCountdown(Number(this.errorDetail.retryAfter) || 0)
            } else {
                this._stopRetryCountdown()
            }
        },

        _clearError() {
            this.error = ""
            this.errorDetail = null
            this._stopRetryCountdown()
        },

        _startRetryCountdown(secs) {
            this._stopRetryCountdown()
            this.retryCountdown = Math.max(0, Math.floor(secs))
            if (this.retryCountdown <= 0) return
            this._countdownTimer = setInterval(() => {
                if (this.retryCountdown > 0) this.retryCountdown -= 1
                if (this.retryCountdown <= 0) this._stopRetryCountdown()
            }, 1000)
        },

        _stopRetryCountdown() {
            if (this._countdownTimer) {
                clearInterval(this._countdownTimer)
                this._countdownTimer = null
            }
            this.retryCountdown = 0
        },

        tfDisplayName(tf) {
            if (!tf) return ""
            const suffix = tf.replace(this.selectedCharacter, "") || tf
            const map = { Default: "默认", Damage: "输出" }
            return map[suffix] || suffix
        },

        getWeaponUrl(key) {
            if (!key) return ""
            const w = weaponData[key]
            return w ? w.url : ""
        },

        weaponCN(key) {
            if (!key) return "—"
            const w = weaponData[key]
            return (w && (this.ta(w.nameLocale) || w.name)) || key
        },

        getArtifactSetIcons(setsStr) {
            if (!setsStr) return []
            const keys = String(setsStr).split(",").map(s => s.trim()).filter(Boolean)
            const icons = []
            const seen = new Set()
            for (const k of keys) {
                if (seen.has(k)) continue
                seen.add(k)
                const a = artifactsData[k]
                if (a && a.flower && a.flower.url) icons.push(a.flower.url)
            }
            return icons.slice(0, 2)
        },

        getArtifactSetNames(setsStr) {
            if (!setsStr) return "—"
            const keys = String(setsStr).split(",").map(s => s.trim()).filter(Boolean)
            if (!keys.length) return "—"
            return keys.map(k => {
                const a = artifactsData[k]
                return (a && (this.ta(a.nameLocale) || k)) || k
            }).join("、")
        },

        async openDetail(row) {
            if (!row) return
            this.detailItem = row
            this.detailVisible = true
            this.detailArtifacts = []
            this.detailProfileError = ""
            this.detailLoading = true
            const token = (this._detailToken || 0) + 1
            this._detailToken = token
            try {
                const targetFunc = this.selectedTargetFunc || (this.selectedCharacter + "Default")
                const resp = await getRankProfile(row.uid, this.selectedCharacter, targetFunc)
                if (token !== this._detailToken) return
                if (!resp || !resp.avatar_info) {
                    this.detailProfileError = "该玩家面板数据较旧，无法查看圣遗物详情"
                } else {
                    this.detailArtifacts = this.extractArtifactsFromAvatarInfo(resp.avatar_info)
                }
            } catch (e) {
                if (token !== this._detailToken) return
                this.detailProfileError = (e && e.message) || "圣遗物数据加载失败"
            } finally {
                if (token === this._detailToken) {
                    this.detailLoading = false
                }
            }
        },

        extractArtifactsFromAvatarInfo(avatarInfo) {
            const equips = Array.isArray(avatarInfo?.equipList) ? avatarInfo.equipList : []
            const artifacts = []
            const order = { flower: 0, feather: 1, sand: 2, cup: 3, head: 4 }
            for (const equip of equips) {
                const flat = equip?.flat
                if (!flat || !flat.reliquaryMainstat) continue
                const position = ENKA_SLOT_TO_POSITION[flat.equipType]
                if (!position) continue
                const iconMatch = String(flat.icon || "").match(/UI_RelicIcon_(\d+)_/)
                const setId = iconMatch ? Number(iconMatch[1]) : 0
                const setName = this.artifactKeyBySetId[setId]
                if (!setName || !artifactsData[setName]) continue

                const mainName = ENKA_STAT_TO_MONA[flat.reliquaryMainstat.mainPropId]
                if (!mainName) continue
                let mainValue = Number(flat.reliquaryMainstat.statValue) || 0
                if (ENKA_PERCENT_STATS.has(mainName)) mainValue /= 100

                const normalTags = []
                for (const sub of (flat.reliquarySubstats || [])) {
                    const subName = ENKA_STAT_TO_MONA[sub.appendPropId]
                    if (!subName) continue
                    let subValue = Number(sub.statValue) || 0
                    if (ENKA_PERCENT_STATS.has(subName)) subValue /= 100
                    normalTags.push({ name: subName, value: subValue })
                }

                artifacts.push({
                    setName,
                    position,
                    star: flat.rankLevel || 5,
                    level: Math.max(0, (equip?.reliquary?.level || 1) - 1),
                    mainTag: { name: mainName, value: mainValue },
                    normalTags,
                    omit: false,
                })
            }
            artifacts.sort((a, b) => order[a.position] - order[b.position])
            return artifacts
        },

        formatNumber(val) {
            if (val === null || val === undefined) return "-"
            const num = Number(val)
            if (!Number.isFinite(num)) return "-"
            const fixed = num.toFixed(1)
            const [intPart, dec] = fixed.split(".")
            return Number(intPart).toLocaleString("en-US") + "." + dec
        },

        maskUid(uid) {
            const s = String(uid)
            if (s.length <= 4) return s
            return s.substring(0, 3) + "***" + s.substring(s.length - 3)
        },
    },
}
</script>

<style scoped lang="scss">
.ranking-page {
    max-width: 1200px;
    margin: 0 auto;
    padding-bottom: 24px;
}

.ranking-header {
    display: flex;
    align-items: flex-end;
    justify-content: space-between;
    gap: 16px;
    flex-wrap: wrap;
    margin-bottom: 16px;

    .ranking-title {
        margin: 0 0 6px;
        font-size: 24px;
        font-weight: 600;
    }

    .ranking-subtitle {
        margin: 0;
        font-size: 13px;
        color: var(--el-text-color-secondary);
    }
}

.uid-search {
    display: flex;
    align-items: center;
    gap: 8px;

    .uid-input {
        width: 220px;
    }
}

.search-status {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    padding: 10px 14px;
    margin-bottom: 16px;
    border-radius: 8px;
    border: 1px solid var(--el-border-color);
    background: var(--el-fill-color-light);
    font-size: 13px;

    .search-status-main {
        display: flex;
        align-items: center;
        gap: 8px;
        min-width: 0;
    }

    .status-icon {
        flex-shrink: 0;
    }

    .status-text {
        color: var(--el-text-color-regular);
        word-break: break-word;
    }

    .search-status-actions {
        flex-shrink: 0;
    }

    &.status-found {
        border-color: #67c23a;
        background: rgba(103, 194, 58, 0.08);
    }

    &.status-not_found {
        border-color: var(--el-color-primary);
        background: rgba(64, 158, 255, 0.08);
    }

    &.status-error {
        border-color: #f56c6c;
        background: rgba(245, 108, 108, 0.08);
    }

    &.status-querying,
    &.status-syncing {
        border-color: #e6a23c;
        background: rgba(230, 162, 60, 0.08);
    }
}

.status-spinner {
    width: 14px;
    height: 14px;
    flex-shrink: 0;
    border: 2px solid var(--el-border-color);
    border-top-color: var(--el-color-primary);
    border-radius: 50%;
    animation: ranking-spin 0.9s linear infinite;
}

.filter-bar {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 10px;
    margin-bottom: 16px;

    .filter-select {
        width: 160px;
    }

    .char-select {
        width: 200px;
    }

    .weapon-select {
        width: 200px;
    }

    .artifact-select {
        width: 220px;
    }

    .small-select {
        width: 130px;
    }

    .tf-select {
        width: 140px;
    }
}

.tab-bar {
    display: flex;
    gap: 8px;
    margin-bottom: 16px;
}

.tab-btn {
    padding: 10px 24px;
    border-radius: 8px;
    border: 1px solid var(--el-border-color);
    background: var(--theme-card-background, var(--el-bg-color));
    color: var(--el-text-color-regular);
    cursor: pointer;
    font-size: 14px;
    transition: 150ms;

    &:hover {
        border-color: var(--el-color-primary);
        color: var(--el-color-primary);
    }

    &.active {
        background: var(--el-color-primary);
        border-color: var(--el-color-primary);
        color: #fff;
        font-weight: 600;
    }
}

.my-rank-card {
    background: linear-gradient(135deg, #8a6724, #c89b3c);
    color: #fff;
    border-radius: 10px;
    padding: 16px 20px;
    margin-bottom: 16px;

    .my-rank-header {
        display: flex;
        justify-content: space-between;
        align-items: center;
        margin-bottom: 10px;
        font-size: 14px;
    }

    .my-rank-uid {
        opacity: 0.8;
        font-size: 13px;
    }

    .my-rank-body {
        display: flex;
        align-items: center;
        justify-content: space-between;
        flex-wrap: wrap;
        gap: 16px;
    }

    .rank-number {
        font-size: 32px;
        font-weight: 700;
        color: #ffd700;
    }

    .rank-total {
        font-size: 14px;
        opacity: 0.75;
        margin-left: 4px;
    }

    .rank-details {
        display: flex;
        gap: 32px;
    }

    .rank-detail-item {
        display: flex;
        flex-direction: column;
        align-items: center;
    }

    .detail-label {
        font-size: 12px;
        opacity: 0.75;
    }

    .detail-value {
        font-size: 18px;
        font-weight: 600;
        margin-top: 2px;

        &.percentile {
            color: #4ade80;
        }
    }
}

.podium-section {
    margin-bottom: 16px;
    padding: 16px 0;
}

.podium {
    display: flex;
    justify-content: center;
    align-items: flex-end;
    gap: 16px;
}

.podium-item {
    display: flex;
    flex-direction: column;
    align-items: center;
    width: 200px;
    padding: 16px 12px;
    border-radius: 10px;
    border: 1px solid var(--el-border-color);
    background: var(--theme-card-background, var(--el-bg-color));

    &.first {
        width: 220px;
        border-color: #ffd700;
        box-shadow: 0 0 16px rgba(255, 215, 0, 0.18);
    }

    &.second {
        border-color: #c0c0c0;
    }

    &.third {
        border-color: #cd7f32;
    }
}

.podium-medal {
    font-size: 32px;
    margin-bottom: 6px;
}

.podium-avatar-wrap {
    margin-bottom: 8px;
}

.podium-avatar-img,
.podium-avatar-ph {
    display: inline-flex;
    width: 72px;
    height: 72px;
    border-radius: 50%;
    object-fit: cover;
    align-items: center;
    justify-content: center;
    background: var(--theme-background-color, var(--el-fill-color));
    border: 3px solid var(--el-border-color);
}

.podium-item.first .podium-avatar-img,
.podium-item.first .podium-avatar-ph {
    width: 88px;
    height: 88px;
    border-color: #ffd700;
}

.podium-uid {
    font-size: 13px;
    color: var(--el-text-color-secondary);
    margin-bottom: 4px;
}

.podium-info {
    font-size: 12px;
    color: var(--el-text-color-regular);
    margin-bottom: 3px;

    &.highlight {
        color: #c89b3c;
        font-weight: 700;
        font-size: 14px;
    }
}

.leaderboard-section {
    background: var(--theme-card-background, var(--el-bg-color));
    border: 1px solid var(--el-border-color);
    border-radius: 10px;
    padding: 16px;
}

.state-block {
    display: flex;
    flex-direction: column;
    align-items: center;
    padding: 40px 20px;
    color: var(--el-text-color-secondary);
}

.state-text {
    margin-top: 10px;
    font-size: 13px;
}

.state-tip {
    font-size: 12px;
    color: var(--el-text-color-secondary);
}

.loading-spinner {
    width: 36px;
    height: 36px;
    border: 3px solid var(--el-border-color);
    border-top-color: var(--el-color-primary);
    border-radius: 50%;
    animation: ranking-spin 0.9s linear infinite;
}

@keyframes ranking-spin {
    from { transform: rotate(0deg); }
    to { transform: rotate(360deg); }
}

.inline-error {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 12px 16px;
    border-radius: 8px;
    border: 1px solid var(--el-border-color);
    margin-bottom: 12px;

    .inline-error-icon {
        font-size: 18px;
    }

    .inline-error-body {
        flex: 1;
        display: flex;
        flex-direction: column;
        gap: 2px;
    }

    .inline-error-text {
        font-size: 13px;
    }

    .inline-error-countdown {
        font-size: 12px;
        color: #e6a23c;
    }

    &.err-rate {
        border-color: #e6a23c;
    }

    &.err-upstream {
        border-color: #409eff;
    }

    &.err-network {
        border-color: var(--el-border-color);
    }
}

.ranking-table {
    width: 100%;
}

.char-cell {
    display: flex;
    align-items: flex-end;
    gap: 2px;
}

.icon-wrap {
    position: relative;
    display: inline-block;
}

.cell-avatar,
.cell-avatar-ph {
    display: inline-flex;
    width: 44px;
    height: 44px;
    border-radius: 6px;
    object-fit: cover;
    align-items: center;
    justify-content: center;
    background: var(--theme-background-color, var(--el-fill-color));
}

.cell-avatar-ph {
    font-size: 16px;
    color: var(--el-text-color-secondary);
}

.cell-weapon {
    width: 34px;
    height: 34px;
    object-fit: contain;
    background: var(--theme-background-color, var(--el-fill-color));
    border-radius: 6px;
    padding: 2px;
    box-sizing: border-box;
}

.cell-cons {
    position: absolute;
    top: -4px;
    right: -6px;
    font-size: 10px;
    color: #fff;
    padding: 0 4px;
    border-radius: 4px;
    font-weight: 700;
    background: #909399;

    &.cons-c1 { background: #5cbaC2; }
    &.cons-c2 { background: #339d61; }
    &.cons-c3 { background: #3e95b9; }
    &.cons-c4 { background: #3955b7; }
    &.cons-c5 { background: #a53cd1; }
    &.cons-c6 { background: #ff5722; }
}

.cell-refine {
    position: absolute;
    top: -4px;
    right: -6px;
    font-size: 10px;
    color: #fff;
    padding: 0 4px;
    border-radius: 4px;
    font-weight: 700;
    background: #e6a23c;
}

.uid-text {
    font-size: 13px;
    color: var(--el-text-color-regular);
}

.artifact-cell {
    display: flex;
    align-items: center;
    gap: 8px;
}

.artifact-set-icons {
    display: inline-flex;
    align-items: center;
    gap: 4px;
}

.set-icon-mini {
    width: 44px;
    height: 44px;
    border-radius: 6px;
    object-fit: cover;
    background: var(--theme-background-color, var(--el-fill-color));
}

.artifact-score-text {
    font-size: 14px;
    font-weight: 600;
}

.value-text {
    font-size: 15px;
    font-weight: 700;
    color: #c89b3c;
}

.rank-num {
    font-weight: 700;
    color: var(--el-text-color-regular);

    &.top-1 { color: #ffd700; }
    &.top-2 { color: #909399; }
    &.top-3 { color: #cd7f32; }
}

.pagination-wrap {
    display: flex;
    justify-content: flex-end;
    align-items: center;
    gap: 12px;
    margin-top: 16px;

    .total-text {
        font-size: 13px;
        color: var(--el-text-color-secondary);
    }
}

.detail-content {
    display: flex;
    flex-direction: column;
    gap: 14px;
    font-size: 14px;
}

.detail-info {
    display: flex;
    flex-direction: column;
    gap: 10px;
}

.detail-row {
    display: flex;
    gap: 12px;

    .detail-key {
        width: 72px;
        color: var(--el-text-color-secondary);
        flex-shrink: 0;
    }
}

.detail-section {
    border-top: 1px solid var(--el-border-color);
    padding-top: 12px;
}

.detail-section-title {
    font-size: 14px;
    font-weight: 600;
    margin-bottom: 10px;
}

.detail-loading {
    font-size: 13px;
    color: var(--el-text-color-secondary);
    padding: 8px 0;
}

.artifact-grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(250px, 1fr));
    gap: 8px;

    :deep(.artifact) {
        width: 100%;
        box-sizing: border-box;
    }
}

.detail-tip {
    margin: 8px 0 0;
    font-size: 12px;
    color: var(--el-text-color-secondary);
}

@media (max-width: 768px) {
    .ranking-header {
        align-items: flex-start;
    }

    .uid-search {
        width: 100%;

        .uid-input {
            flex: 1;
            width: auto;
        }
    }

    .filter-bar {
        .filter-select,
        .char-select,
        .weapon-select,
        .artifact-select,
        .small-select,
        .tf-select {
            width: 100%;
        }
    }

    .podium {
        flex-wrap: wrap;
    }

    .podium-item,
    .podium-item.first {
        width: 100%;
    }
}
</style>
