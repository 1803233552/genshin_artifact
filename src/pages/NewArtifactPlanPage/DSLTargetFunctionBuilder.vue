<template>
    <div class="dsl-builder">
        <div class="builder-header">
            <div>
                <h3>DSL 目标函数生成器</h3>
                <p>当前角色: {{ currentCharacterLabel }}</p>
            </div>
            <div class="builder-actions">
                <el-button size="small" type="primary" plain @click="addDamageTerm">添加技能伤害</el-button>
            </div>
        </div>

        <el-dialog
            v-model="skillPickerVisible"
            title="添加技能伤害"
            width="1080px"
        >
            <div class="picker-config-panel">
                <div class="section-title">添加时使用的参数</div>
                <div class="term-grid">
                    <label>
                        <span>取值</span>
                        <el-radio-group v-model="pickerResultType">
                            <el-radio-button label="e">期望</el-radio-button>
                            <el-radio-button label="c">暴击</el-radio-button>
                            <el-radio-button label="n">非暴击</el-radio-button>
                        </el-radio-group>
                    </label>

                    <label>
                        <span>附魔</span>
                        <el-select v-model="pickerFumo">
                            <el-option
                                v-for="element in fumoElements"
                                :key="element.value"
                                :label="element.label"
                                :value="element.value"
                            />
                        </el-select>
                    </label>

                    <label>
                        <span>次数</span>
                        <el-input-number
                            v-model="pickerCount"
                            :min="0"
                            :max="999"
                            :precision="0"
                            controls-position="right"
                        />
                    </label>

                    <label>
                        <span>权重</span>
                        <el-input-number
                            v-model="pickerWeight"
                            :min="-999"
                            :max="999"
                            :step="0.1"
                            controls-position="right"
                        />
                    </label>
                </div>

                <div v-if="skillConfigControls.length > 0" class="section-panel compact">
                    <div class="section-title">技能参数</div>
                    <ItemConfig
                        v-model="pickerSkillConfig"
                        :configs="skillConfigControls"
                        :need-item-name="false"
                    />
                </div>
            </div>

            <el-table
                :data="skillPickerRows"
                size="small"
                max-height="520"
                empty-text="当前角色没有可用技能或剧变反应"
                class="skill-picker-table"
            >
                <el-table-column prop="category" label="类型" width="170" />
                <el-table-column label="技能" min-width="320">
                    <template #default="{ row }">
                        <div class="skill-cell">
                            <span>{{ row.name }}</span>
                            <code>{{ getPickerRowCode(row) }}</code>
                        </div>
                    </template>
                </el-table-column>
                <el-table-column label="参数" min-width="360">
                    <template #default="{ row }">
                        <span v-if="row.isTransformative" class="param-summary">无</span>
                        <div v-else class="row-damage-type-control">
                            <el-radio-group
                                size="small"
                                :model-value="getPickerRowSelectedDamageType(row)"
                                @change="setPickerRowSelectedDamageType(row, $event)"
                            >
                                <el-radio-button
                                    v-for="option in getPickerRowDamageTypeOptions(row)"
                                    :key="option.value"
                                    :label="option.value"
                                >{{ option.label }}</el-radio-button>
                            </el-radio-group>
                        </div>
                    </template>
                </el-table-column>
                <el-table-column label="添加" width="72" align="center">
                    <template #default="{ row }">
                        <el-button
                            type="primary"
                            circle
                            @click="addSkillFromPicker(row)"
                        >+</el-button>
                    </template>
                </el-table-column>
            </el-table>
        </el-dialog>

        <el-dialog
            v-model="termEditorVisible"
            title="编辑伤害项"
            width="640px"
        >
            <div v-if="editingTerm" class="term-editor">
                <div class="term-grid">
                    <label>
                        <span>技能</span>
                        <el-select
                            v-model="editingTerm.skillKey"
                            filterable
                            @change="handleEditorSkillChanged"
                        >
                            <el-option-group label="技能伤害">
                                <el-option
                                    v-for="skill in availableSkills"
                                    :key="skill.key"
                                    :value="skill.key"
                                    :label="`${skill.name} (${skill.key})`"
                                >
                                    <div class="skill-option">
                                        <span>{{ skill.name }}</span>
                                        <code>{{ skill.key }}</code>
                                    </div>
                                </el-option>
                            </el-option-group>
                            <el-option label="剧变反应 (transformative)" value="transformative" />
                        </el-select>
                    </label>

                    <label>
                        <span>伤害类型</span>
                        <el-select v-model="editingTerm.damageType" filterable>
                            <el-option
                                v-for="option in getDamageTypeOptions(editingTerm)"
                                :key="option.value"
                                :label="option.label"
                                :value="option.value"
                            />
                        </el-select>
                    </label>

                    <label v-if="!isTransformativeTerm(editingTerm)">
                        <span>取值</span>
                        <el-radio-group v-model="editingTerm.resultType">
                            <el-radio-button label="e">期望</el-radio-button>
                            <el-radio-button label="c">暴击</el-radio-button>
                            <el-radio-button label="n">非暴击</el-radio-button>
                        </el-radio-group>
                    </label>

                    <label v-if="!isTransformativeTerm(editingTerm)">
                        <span>附魔</span>
                        <el-select v-model="editingTerm.fumo">
                            <el-option
                                v-for="element in fumoElements"
                                :key="element.value"
                                :label="element.label"
                                :value="element.value"
                            />
                        </el-select>
                    </label>

                    <label>
                        <span>次数</span>
                        <el-input-number
                            v-model="editingTerm.count"
                            :min="0"
                            :max="999"
                            :precision="0"
                            controls-position="right"
                        />
                    </label>

                    <label>
                        <span>权重</span>
                        <el-input-number
                            v-model="editingTerm.weight"
                            :min="-999"
                            :max="999"
                            :step="0.1"
                            controls-position="right"
                        />
                    </label>
                </div>

                <div v-if="!isTransformativeTerm(editingTerm) && skillConfigControls.length > 0" class="section-panel compact">
                    <div class="section-title">技能参数</div>
                    <ItemConfig
                        v-model="editingTerm.skillConfig"
                        :configs="skillConfigControls"
                        :need-item-name="false"
                    />
                </div>
            </div>

            <template #footer>
                <el-button size="small" @click="termEditorVisible = false">取消</el-button>
                <el-button size="small" type="primary" @click="saveTermEdit">保存</el-button>
            </template>
        </el-dialog>

        <div class="toolbar-row">
            <el-checkbox v-model="showAllDamageTypes">显示全部伤害类型</el-checkbox>
            <span class="hint-text">默认按 WASM 实际返回的伤害类型筛选；特殊技能找不到时可显示全部。</span>
        </div>

        <el-alert
            v-if="sourceParseStatus === 'unsupported' && !hasEditedTerms"
            type="info"
            title="当前 MONA-DSL 不是生成器格式，已保留源码；可切到 MONA-DSL 标签手动编辑，或在生成器中新建组合覆盖。"
            :closable="false"
            class="source-alert"
        />

        <div v-if="terms.length === 0" class="empty-panel">
            点击“添加技能伤害”打开技能列表，然后在行尾点 + 加入组合。
        </div>

        <div
            v-for="term in terms"
            :key="term.id"
            class="term-panel"
            :class="{
                locked: !term.enabled,
                dragging: draggingTermId === term.id,
                'drop-before': dragOverTermId === term.id && dragInsertPosition === 'before',
                'drop-after': dragOverTermId === term.id && dragInsertPosition === 'after',
            }"
            draggable="true"
            @dragstart="handleTermDragStart(term.id)"
            @dragover.prevent="handleTermDragOver($event, term.id)"
            @drop="handleTermDrop(term.id)"
            @dragend="handleTermDragEnd"
        >
            <div class="term-content">
                <div class="term-row">
                    <div class="term-title">
                        <el-tooltip :content="term.enabled ? '参与计算' : '已锁定，不参与计算'" placement="top">
                            <el-button
                                size="small"
                                :type="term.enabled ? 'primary' : 'warning'"
                                plain
                                circle
                                @click.stop="toggleTermEnabled(term)"
                            >
                                <el-icon>
                                    <IconUnlock v-if="term.enabled" />
                                    <IconLock v-else />
                                </el-icon>
                            </el-button>
                        </el-tooltip>
                        <span class="term-name">{{ getTermLabel(term) }}</span>
                        <span v-if="!term.enabled" class="lock-badge">已锁定</span>
                    </div>
                    <div class="term-actions">
                        <el-tooltip content="编辑" placement="top">
                            <el-button size="small" plain circle @click.stop="openTermEditor(term)">
                                <el-icon><IconEdit /></el-icon>
                            </el-button>
                        </el-tooltip>
                        <el-tooltip content="复制" placement="top">
                            <el-button size="small" plain circle @click.stop="copyTermBelow(term.id)">
                                <el-icon><IconCopy /></el-icon>
                            </el-button>
                        </el-tooltip>
                        <el-tooltip content="删除" placement="top">
                            <el-button size="small" type="danger" plain circle @click.stop="removeTerm(term.id)">
                                <el-icon><IconDelete /></el-icon>
                            </el-button>
                        </el-tooltip>
                    </div>
                </div>
                <div class="term-summary">{{ getTermSummary(term) }}</div>
            </div>
        </div>

        <div class="preview-panel">
            <div class="section-title">生成的 MONA-DSL</div>
            <el-input
                type="textarea"
                :rows="8"
                :model-value="previewSource"
                readonly
            />
            <div class="preview-actions">
                <el-button size="small" plain @click="resetTerms()">重置</el-button>
            </div>
        </div>
    </div>
</template>

<script setup lang="ts">
import { computed, ref, watch } from "vue"
// @ts-ignore
import { characterData } from "@character"
import damageEnums from "@/assets/_gen_damage_enums"
import { useI18n } from "@/i18n/i18n"
import { ElMessage } from "element-plus"
import { CopyDocument as IconCopy, Delete as IconDelete, Edit as IconEdit, Lock as IconLock, Unlock as IconUnlock } from "@element-plus/icons-vue"
import ItemConfig from "@/components/config/ItemConfig.vue"

type ResultType = "e" | "c" | "n"

interface ConfigMeta {
    name: string
    title: string | number
    type: string
    default: any
    min?: number
    max?: number
}

interface SkillInfo {
    key: string
    name: string
    category: string
    index: number
}

interface SkillPickerRow extends SkillInfo {
    termSkillKey: string
    termDamageType?: string
    isTransformative?: boolean
}

interface DamageTypeOption {
    value: string
    label: string
    elements?: string[]
}

interface BuilderTerm {
    id: number
    enabled: boolean
    skillKey: string
    damageType: string
    resultType: ResultType
    fumo: string
    count: number
    weight: number
    skillConfig: Record<string, any>
}

const props = defineProps<{
    modelValue: string
    characterName: string
    getDamageAnalysis?: (skillIndex: number, skillConfig: Record<string, any>, fumo: string) => any
}>()

const emit = defineEmits<{
    (e: "update:modelValue", value: string): void
}>()

const { ta } = useI18n()

const damageTypeOptions: DamageTypeOption[] = [
    { value: "normal", label: "普通" },
    { value: "melt", label: "融化", elements: ["Pyro", "Cryo"] },
    { value: "vaporize", label: "蒸发", elements: ["Pyro", "Hydro"] },
    { value: "spread", label: "蔓激化", elements: ["Dendro"] },
    { value: "aggravate", label: "超激化", elements: ["Electro"] },
    { value: "moonelectro", label: "月感电", elements: ["Electro", "Hydro"] },
    { value: "direct_moonelectro", label: "直伤月感电", elements: ["Electro", "Hydro"] },
    { value: "direct_moonbloom", label: "直伤月绽放", elements: ["Dendro", "Hydro"] },
    { value: "mooncrystallize", label: "月结晶", elements: ["Geo"] },
    { value: "direct_mooncrystallize", label: "直伤月结晶", elements: ["Geo"] },
    { value: "direct_stellarconduct", label: "直伤星超导", elements: ["Cryo", "Electro"] },
    { value: "direct_stellarswirl", label: "直伤星扩散", elements: ["Pyro", "Hydro", "Electro", "Cryo"] },
    { value: "stellarswirl_anemo", label: "反应星扩散·风", elements: ["Anemo", "Cryo"] },
    { value: "stellarswirl_cryo", label: "反应星扩散·冰", elements: ["Anemo", "Cryo"] },
]

const directSpecialDamageTypes = new Set([
    "direct_moonelectro",
    "direct_moonbloom",
    "direct_mooncrystallize",
    "direct_stellarconduct",
    "direct_stellarswirl",
    "stellarswirl_anemo",
    "stellarswirl_cryo",
])

const transformativeDamageTypeOptions: DamageTypeOption[] = [
    { value: "swirl_pyro", label: "火扩散" },
    { value: "swirl_hydro", label: "水扩散" },
    { value: "swirl_electro", label: "雷扩散" },
    { value: "swirl_cryo", label: "冰扩散" },
    { value: "electro_charged", label: "感电" },
    { value: "overload", label: "超载" },
    { value: "superconduct", label: "超导" },
    { value: "shatter", label: "碎冰" },
    { value: "burning", label: "燃烧" },
    { value: "crystallize", label: "结晶" },
    { value: "bloom", label: "绽放" },
    { value: "hyperbloom", label: "超绽放" },
    { value: "burgeon", label: "烈绽放" },
]

const fumoElements = [
    { value: "None", label: "无" },
    { value: "Pyro", label: "火" },
    { value: "Hydro", label: "水" },
    { value: "Electro", label: "雷" },
    { value: "Cryo", label: "冰" },
    { value: "Anemo", label: "风" },
    { value: "Geo", label: "岩" },
    { value: "Dendro", label: "草" },
]

let nextTermId = 1
const showAllDamageTypes = ref(false)
const skillPickerVisible = ref(false)
const pickerResultType = ref<ResultType>("e")
const pickerFumo = ref("None")
const pickerCount = ref(1)
const pickerWeight = ref(1)
const pickerSkillConfig = ref<Record<string, any>>({})
const pickerRowDamageTypes = ref<Record<string, string>>({})
const termEditorVisible = ref(false)
const editingTerm = ref<BuilderTerm | null>(null)
const draggingTermId = ref<number | null>(null)
const dragOverTermId = ref<number | null>(null)
const dragInsertPosition = ref<"before" | "after">("after")
const hasEditedTerms = ref(false)
const terms = ref<BuilderTerm[]>([])
const pickerSkillDamageTypeOptions = ref<Record<number, DamageTypeOption[]>>({})
const sourceParseStatus = ref<"empty" | "parsed" | "unsupported">("empty")
const unsupportedSource = ref("")

const currentCharacterData = computed(() => (characterData as any)[props.characterName] || {})
const currentDamageMeta = computed(() => (damageEnums as any)[props.characterName] || {})

const currentCharacterLabel = computed(() => {
    const data = currentCharacterData.value
    const name = typeof data.nameLocale === "number" ? ta(data.nameLocale) : data.name
    return `${name || props.characterName} (${props.characterName})`
})

const skillConfigSource = computed<ConfigMeta[]>(() => currentCharacterData.value.configSkill || currentDamageMeta.value.configSkill || [])
const normalizedSkillConfigs = computed(() => normalizeConfigs(skillConfigSource.value))
const skillConfigControls = computed(() => skillConfigSource.value.map(config => ({
    ...config,
    type: normalizeConfigTypeForControl(config.type),
})))

const skillPickerRows = computed<SkillPickerRow[]>(() => [
    ...availableSkills.value.map(skill => ({
        ...skill,
        termSkillKey: skill.key,
    })),
    ...transformativeDamageTypeOptions.map((option, index) => ({
        key: `transformative-${option.value}`,
        termSkillKey: "transformative",
        termDamageType: option.value,
        isTransformative: true,
        name: option.label,
        category: "剧变反应",
        index: -index - 1,
    })),
])

const availableSkills = computed<SkillInfo[]>(() => {
    const data = currentCharacterData.value
    const meta = currentDamageMeta.value
    const enumMap = meta.skillEnums || {}
    const skills: SkillInfo[] = []

    addSkillsFromMap(skills, data.skillMap1, enumMap, getSkillCategoryName(data.skillName1, "普通攻击"))
    addSkillsFromMap(skills, data.skillMap2, enumMap, getSkillCategoryName(data.skillName2, "元素战技"))
    addSkillsFromMap(skills, data.skillMap3, enumMap, getSkillCategoryName(data.skillName3, "元素爆发"))

    return skills
})

const generatedSource = computed(() => {
    const declarations: string[] = []
    const expressions: string[] = []
    const disabledExpressions: string[] = []

    terms.value.forEach((term, index) => {
        const varName = `d${index + 1}`
        const declaration = getTermDeclaration(term, varName)
        const expression = getTermExpression(term, index)
        if (term.enabled) {
            declarations.push(declaration)
            expressions.push(expression)
        } else {
            declarations.push(`// ${declaration}`)
            disabledExpressions.push(`// disabled: ${expression}`)
        }
    })

    if (declarations.length === 0) {
        return "result = 0"
    }

    return [
        ...declarations,
        "",
        expressions.length > 0 ? `result = ${expressions.join(" + ")}` : "result = 0",
        ...disabledExpressions,
    ].join("\n")
})

const previewSource = computed(() => (
    sourceParseStatus.value === "unsupported" && !hasEditedTerms.value
        ? unsupportedSource.value
        : generatedSource.value
))

watch(() => props.characterName, () => {
    hydrateTermsFromSource(props.modelValue || "")
})

watch(() => props.modelValue, value => {
    if (value === generatedSource.value) {
        return
    }

    hydrateTermsFromSource(value || "")
}, { immediate: true })

watch(generatedSource, value => {
    if (hasEditedTerms.value) {
        emit("update:modelValue", value)
    }
})

watch(showAllDamageTypes, () => {
    normalizePickerRowDamageTypes()
})

watch(normalizedSkillConfigs, () => {
    resetPickerConfig()
})

watch([pickerFumo, pickerSkillConfig], () => {
    refreshPickerSkillDamageTypeOptions()
}, { deep: true })

watch([skillPickerVisible, availableSkills], () => {
    if (skillPickerVisible.value) {
        refreshPickerSkillDamageTypeOptions()
    }
})

function addSkillsFromMap(skills: SkillInfo[], skillMap: any[] | undefined, enumMap: Record<string, string>, category: string) {
    if (!skillMap) return

    for (const item of skillMap) {
        const key = enumMap[String(item.index)]
        if (!key) continue

        skills.push({
            key,
            name: getI18nText(item.text, key),
            category,
            index: item.index,
        })
    }
}

function getSkillCategoryName(value: any, fallback: string) {
    return typeof value === "number" ? ta(value) : fallback
}

function getI18nText(value: any, fallback = "") {
    return typeof value === "number" ? ta(value) : String(value || fallback)
}

function normalizeConfigs(configs: ConfigMeta[]): ConfigMeta[] {
    return configs.map(config => ({
        ...config,
        type: normalizeConfigType(config.type),
        min: config.min,
        max: config.max,
    }))
}

function normalizeConfigType(type: string) {
    const map: Record<string, string> = {
        bool: "Bool",
        Bool: "Bool",
        int: "Int",
        Int: "Int",
        intInput: "Int",
        IntInput: "Int",
        float: "Float",
        Float: "Float",
        floatInput: "Float",
        FloatInput: "Float",
        floatPercentageInput: "Float",
        FloatPercentageInput: "Float",
        option: "Option",
        Option: "Option",
    }
    return map[type] || type
}

function normalizeConfigTypeForControl(type: string) {
    const map: Record<string, string> = {
        bool: "bool",
        Bool: "bool",
        float: "float",
        Float: "float",
        int: "int",
        Int: "int",
        intInput: "intInput",
        IntInput: "intInput",
        floatInput: "floatInput",
        FloatInput: "floatInput",
        floatPercentageInput: "floatPercentageInput",
        FloatPercentageInput: "floatPercentageInput",
        option: "option",
        Option: "option",
        element4: "element4",
        Element4: "element4",
        element8: "element8",
        Element8: "element8",
        element8multi: "element8multi",
        Element8Multi: "element8multi",
        skill4: "skill4",
        Skill4: "skill4",
    }
    return map[type] || type
}

function getDefaultConfig(configs: ConfigMeta[]) {
    const defaults: Record<string, any> = {}
    for (const config of configs) {
        defaults[config.name] = config.default
    }
    return defaults
}

function makeTerm(skillKey?: string, overrides: Partial<BuilderTerm> = {}): BuilderTerm {
    const key = skillKey || availableSkills.value[0]?.key || "transformative"
    const term: BuilderTerm = {
        id: nextTermId++,
        enabled: true,
        skillKey: key,
        damageType: key === "transformative" ? "overload" : "normal",
        resultType: "e",
        fumo: "None",
        count: 1,
        weight: 1,
        skillConfig: getDefaultConfig(normalizedSkillConfigs.value),
        ...overrides,
    }
    normalizeTermDamageType(term)
    return term
}

function addDamageTerm() {
    openSkillPicker()
}

function removeTerm(id: number) {
    terms.value = terms.value.filter(term => term.id !== id)
    markTermsEdited()
}

function copyTermBelow(id: number) {
    const index = terms.value.findIndex(term => term.id === id)
    if (index < 0) return

    const copy = cloneTerm(terms.value[index])
    terms.value.splice(index + 1, 0, copy)
    markTermsEdited()
    ElMessage.success("已复制")
}

function toggleTermEnabled(term: BuilderTerm) {
    term.enabled = !term.enabled
    markTermsEdited()
}

function cloneTerm(term: BuilderTerm): BuilderTerm {
    return {
        ...term,
        id: nextTermId++,
        skillConfig: { ...term.skillConfig },
    }
}

function resetTerms(markEdited = true) {
    terms.value = []
    if (markEdited) {
        markTermsEdited()
    } else {
        hasEditedTerms.value = false
        sourceParseStatus.value = "empty"
        unsupportedSource.value = ""
    }
}

function openSkillPicker() {
    resetPickerConfig()
    pickerRowDamageTypes.value = {}
    refreshPickerSkillDamageTypeOptions()
    skillPickerVisible.value = true
}

function resetPickerConfig() {
    pickerSkillConfig.value = getDefaultConfig(normalizedSkillConfigs.value)
}

function addSkillFromPicker(skill: SkillPickerRow) {
    terms.value.push(makeTerm(skill.termSkillKey, {
        damageType: skill.termDamageType || getPickerRowDamageType(skill),
        resultType: pickerResultType.value,
        fumo: pickerFumo.value,
        count: pickerCount.value,
        weight: pickerWeight.value,
        skillConfig: { ...pickerSkillConfig.value },
    }))
    markTermsEdited()
    ElMessage.success(`已添加 ${skill.name}`)
}

function getPickerRowCode(row: SkillPickerRow) {
    if (row.isTransformative) {
        return `transformative.${row.termDamageType}`
    }

    return row.key
}

function openTermEditor(term: BuilderTerm) {
    editingTerm.value = cloneTerm(term)
    editingTerm.value.id = term.id
    termEditorVisible.value = true
}

function handleEditorSkillChanged() {
    if (!editingTerm.value) return

    editingTerm.value.skillConfig = getDefaultConfig(normalizedSkillConfigs.value)
    editingTerm.value.damageType = getInitialDamageTypeForTerm(editingTerm.value)
    normalizeTermDamageType(editingTerm.value)
}

function saveTermEdit() {
    if (!editingTerm.value) return

    const index = terms.value.findIndex(term => term.id === editingTerm.value?.id)
    if (index >= 0) {
        normalizeTermDamageType(editingTerm.value)
        terms.value.splice(index, 1, {
            ...editingTerm.value,
            skillConfig: { ...editingTerm.value.skillConfig },
        })
        markTermsEdited()
        ElMessage.success("已更新伤害项")
    }

    termEditorVisible.value = false
    editingTerm.value = null
}

function handleTermDragStart(id: number) {
    draggingTermId.value = id
}

function handleTermDragOver(event: DragEvent, targetId: number) {
    if (draggingTermId.value === null || draggingTermId.value === targetId) return

    const target = event.currentTarget as HTMLElement
    const rect = target.getBoundingClientRect()
    dragOverTermId.value = targetId
    dragInsertPosition.value = event.clientY < rect.top + rect.height / 2 ? "before" : "after"
}

function handleTermDrop(targetId: number) {
    if (draggingTermId.value === null || draggingTermId.value === targetId) return

    const fromIndex = terms.value.findIndex(term => term.id === draggingTermId.value)
    const toIndex = terms.value.findIndex(term => term.id === targetId)
    if (fromIndex < 0 || toIndex < 0) return

    const [moved] = terms.value.splice(fromIndex, 1)
    let insertIndex = dragInsertPosition.value === "before" ? toIndex : toIndex + 1
    if (fromIndex < insertIndex) {
        insertIndex -= 1
    }
    terms.value.splice(insertIndex, 0, moved)
    markTermsEdited()
    dragOverTermId.value = null
}

function markTermsEdited() {
    hasEditedTerms.value = true
    sourceParseStatus.value = terms.value.length > 0 ? "parsed" : "empty"
    unsupportedSource.value = ""
    emit("update:modelValue", generatedSource.value)
}

function hydrateTermsFromSource(source: string) {
    const trimmedSource = source.trim()
    if (!trimmedSource) {
        terms.value = []
        hasEditedTerms.value = false
        sourceParseStatus.value = "empty"
        unsupportedSource.value = ""
        return
    }

    const parsedTerms = parseBuilderSource(trimmedSource)
    if (parsedTerms) {
        terms.value = parsedTerms
        hasEditedTerms.value = false
        sourceParseStatus.value = parsedTerms.length > 0 ? "parsed" : "empty"
        unsupportedSource.value = ""
        return
    }

    terms.value = []
    hasEditedTerms.value = false
    sourceParseStatus.value = "unsupported"
    unsupportedSource.value = source
}

function parseBuilderSource(source: string): BuilderTerm[] | null {
    const lines = source.split(/\r?\n/).map(line => line.trim()).filter(Boolean)
    if (lines.length === 1 && /^result\s*=\s*0+(?:\.0+)?$/.test(lines[0])) {
        return []
    }

    const declarationMap = new Map<string, BuilderTerm>()
    const declarationOrder: string[] = []
    nextTermId = 1

    for (const rawLine of lines) {
        const disabledDeclaration = rawLine.startsWith("//")
        const line = rawLine.replace(/^\/\/\s*/, "")
        if (!line.startsWith("dmg ")) {
            continue
        }

        const match = line.match(/^dmg\s+([A-Za-z_]\w*)\s*=\s*([A-Za-z_]\w*)\.([A-Za-z_]\w*)(?:\s*\((\{.*\})\))?$/)
        if (!match || match[2] !== props.characterName) {
            return null
        }

        const params = parseDslParamObject(match[4] || "")
        if (!params) {
            return null
        }

        const fumoValue = typeof params.fumo === "string" ? params.fumo : "None"
        delete params.fumo

        declarationMap.set(match[1], makeTerm(match[3], {
            enabled: !disabledDeclaration,
            fumo: fumoValue,
            skillConfig: {
                ...getDefaultConfig(normalizedSkillConfigs.value),
                ...params,
            },
        }))
        declarationOrder.push(match[1])
    }

    const resultLine = lines.find(line => /^result\s*=/.test(line))
    if (!resultLine || declarationMap.size === 0) {
        return null
    }

    const expression = resultLine.replace(/^result\s*=\s*/, "")
    const expressionParts = /^0(?:\.0+)?$/.test(expression)
        ? []
        : expression.split(/\s+\+\s+/).map(part => part.trim()).filter(Boolean)
    const disabledExpressionParts = lines
        .map(line => line.match(/^\/\/\s*disabled:\s*(.+)$/)?.[1]?.trim())
        .filter(Boolean) as string[]
    const parsedByVarName = new Map<string, BuilderTerm>()

    for (const expressionPart of [...expressionParts, ...disabledExpressionParts]) {
        const parsed = parseBuilderExpressionPart(expressionPart, declarationMap)
        if (!parsed) {
            return null
        }
        parsedByVarName.set(parsed.varName, parsed.term)
    }

    if (parsedByVarName.size !== declarationMap.size) {
        return null
    }

    return declarationOrder.map(varName => parsedByVarName.get(varName)!)
}

function parseBuilderExpressionPart(expressionPart: string, declarationMap: Map<string, BuilderTerm>) {
    const pieces = expressionPart.split(/\s*\*\s*/).map(part => part.trim()).filter(Boolean)
    const access = pieces[0]
    const multipliers = pieces.slice(1).map(Number)
    if (multipliers.some(value => !Number.isFinite(value)) || multipliers.length > 2) {
        return null
    }

    const accessParts = access.split(".")
    const sourceTerm = declarationMap.get(accessParts[0])
    if (!sourceTerm) {
        return null
    }

    const term = cloneTerm(sourceTerm)
    if (isTransformativeTerm(term)) {
        if (accessParts.length !== 2) {
            return null
        }
        term.damageType = accessParts[1]
    } else {
        if (accessParts.length !== 3 || !["e", "c", "n"].includes(accessParts[2])) {
            return null
        }
        term.damageType = accessParts[1]
        term.resultType = accessParts[2] as ResultType
    }

    term.count = multipliers[0] ?? 1
    term.weight = multipliers[1] ?? 1
    return {
        varName: accessParts[0],
        term,
    }
}

function parseDslParamObject(literal: string) {
    if (!literal) {
        return {}
    }

    const content = literal.trim().replace(/^\{/, "").replace(/\}$/, "").trim()
    if (!content) {
        return {}
    }

    const params: Record<string, any> = {}
    for (const entry of content.split(/\s*,\s*/)) {
        const match = entry.match(/^([A-Za-z_]\w*)\s*:\s*(.+)$/)
        if (!match) {
            return null
        }
        params[match[1]] = parseDslValue(match[2])
    }
    return params
}

function parseDslValue(rawValue: string) {
    const value = rawValue.trim()
    if (value === "true") return true
    if (value === "false") return false
    if (/^-?\d+(?:\.\d+)?$/.test(value)) return Number(value)
    if ((value.startsWith('"') && value.endsWith('"')) || (value.startsWith("'") && value.endsWith("'"))) {
        return value.slice(1, -1)
    }
    return value
}

function handleTermDragEnd() {
    draggingTermId.value = null
    dragOverTermId.value = null
}

function getTermLabel(term: BuilderTerm) {
    if (isTransformativeTerm(term)) {
        return "剧变反应"
    }

    return availableSkills.value.find(skill => skill.key === term.skillKey)?.name || term.skillKey
}

function getTermSummary(term: BuilderTerm) {
    const fragments = [term.skillKey, getDamageTypeLabel(term)]
    if (!isTransformativeTerm(term)) {
        fragments.push(resultTypeLabels[term.resultType])
        if (term.fumo !== "None") {
            fragments.push(`附魔 ${term.fumo}`)
        }
    }
    if (term.count !== 1) fragments.push(`次数 ${formatNumber(term.count)}`)
    if (term.weight !== 1) fragments.push(`权重 ${formatNumber(term.weight)}`)
    return fragments.join(" · ")
}

const resultTypeLabels: Record<ResultType, string> = {
    e: "期望",
    c: "暴击",
    n: "非暴击",
}

function getDamageTypeLabel(term: BuilderTerm) {
    const options = isTransformativeTerm(term) ? transformativeDamageTypeOptions : damageTypeOptions
    return options.find(option => option.value === term.damageType)?.label || term.damageType
}

function isTransformativeTerm(term: BuilderTerm) {
    return term.skillKey === "transformative"
}

function getDamageTypeOptions(term: BuilderTerm) {
    if (isTransformativeTerm(term)) {
        return transformativeDamageTypeOptions
    }

    if (showAllDamageTypes.value) {
        return damageTypeOptions
    }

    const skill = availableSkills.value.find(item => item.key === term.skillKey)
    if (skill) {
        const analyzedOptions = getWasmDamageTypeOptions(skill.index, term.skillConfig, term.fumo)
        if (analyzedOptions.length > 0) {
            return analyzedOptions
        }
    }

    return getFilteredDamageTypeOptions(term.skillKey, getTermLabel(term), term.skillConfig, term.fumo)
}

function getPickerRowDamageType(row: SkillPickerRow) {
    const analyzedOptions = getAnalyzedPickerRowDamageTypeOptions(row)
    const recommendedType = getRecommendedDamageType(row.termSkillKey, row.name, analyzedOptions)
    const options = getPickerRowDamageTypeOptions(row)
    const selectedType = pickerRowDamageTypes.value[getPickerRowId(row)]

    if (selectedType && options.some(option => option.value === selectedType)) {
        return selectedType
    }

    if (recommendedType && options.some(option => option.value === recommendedType)) {
        return recommendedType
    }

    if (options.some(option => option.value === "normal")) {
        return "normal"
    }

    return options[0]?.value || "normal"
}

function getPickerRowSelectedDamageType(row: SkillPickerRow) {
    const selectedType = pickerRowDamageTypes.value[getPickerRowId(row)]
    const options = getPickerRowDamageTypeOptions(row)
    if (selectedType && options.some(option => option.value === selectedType)) {
        return selectedType
    }

    return getPickerRowDamageType(row)
}

function setPickerRowSelectedDamageType(row: SkillPickerRow, value: string | number | boolean) {
    pickerRowDamageTypes.value = {
        ...pickerRowDamageTypes.value,
        [getPickerRowId(row)]: String(value),
    }
}

function getPickerRowId(row: SkillPickerRow) {
    return row.isTransformative ? row.key : String(row.index)
}

function getPickerRowDamageTypeOptions(row: SkillPickerRow) {
    if (row.isTransformative) {
        return transformativeDamageTypeOptions
    }

    if (showAllDamageTypes.value) {
        return damageTypeOptions
    }

    const analyzedOptions = getAnalyzedPickerRowDamageTypeOptions(row)
    if (analyzedOptions.length > 0) {
        return analyzedOptions
    }

    return getFilteredDamageTypeOptions(row.termSkillKey, row.name, pickerSkillConfig.value, pickerFumo.value)
}

function refreshPickerSkillDamageTypeOptions() {
    if (!skillPickerVisible.value || !props.getDamageAnalysis) {
        pickerSkillDamageTypeOptions.value = {}
        return
    }

    const next: Record<number, DamageTypeOption[]> = {}
    for (const skill of availableSkills.value) {
        const options = getWasmDamageTypeOptions(skill.index, pickerSkillConfig.value, pickerFumo.value)
        if (options.length > 0) {
            next[skill.index] = options
        }
    }
    pickerSkillDamageTypeOptions.value = next
    normalizePickerRowDamageTypes()
}

function normalizePickerRowDamageTypes() {
    const next = { ...pickerRowDamageTypes.value }
    for (const row of skillPickerRows.value) {
        if (row.isTransformative) continue

        const rowId = getPickerRowId(row)
        const options = getPickerRowDamageTypeOptions(row)
        if (options.length === 0) continue

        const selectedType = next[rowId]
        if (!selectedType || !options.some(option => option.value === selectedType)) {
            next[rowId] = getPickerRowDamageType(row)
        }
    }
    pickerRowDamageTypes.value = next
}

function getAnalyzedPickerRowDamageTypeOptions(row: SkillPickerRow) {
    if (row.isTransformative) {
        return []
    }

    return pickerSkillDamageTypeOptions.value[row.index] || []
}

function getWasmDamageTypeOptions(skillIndex: number, skillConfig: Record<string, any>, fumo: string) {
    if (!props.getDamageAnalysis) {
        return []
    }

    try {
        const result = props.getDamageAnalysis(skillIndex, skillConfig, fumo)
        return damageTypeOptions.filter(option => result?.[option.value] !== undefined && result?.[option.value] !== null)
    } catch (error) {
        return []
    }
}

function getFilteredDamageTypeOptions(skillKey: string, skillName: string, skillConfig: Record<string, any>, fumo: string) {
    const recommendedType = getRecommendedDamageType(skillKey, skillName)
    if (recommendedType) {
        return damageTypeOptions.filter(option => option.value === recommendedType)
    }

    const element = getEffectiveDamageElement(skillKey, skillConfig, fumo)
    return damageTypeOptions.filter(option => {
        if (directSpecialDamageTypes.has(option.value)) {
            return false
        }

        return !option.elements || option.elements.includes(element)
    })
}

function getRecommendedDamageType(skillKey: string, skillName = "", analyzedOptions: DamageTypeOption[] = []) {
    const directSpecialOption = analyzedOptions.find(option => directSpecialDamageTypes.has(option.value))
    if (directSpecialOption) {
        return directSpecialOption.value
    }

    const text = `${skillKey} ${skillName}`.toLowerCase()
    if (/moonelectro|月感电|lunar[-\s]?charged/.test(text)) {
        return "direct_moonelectro"
    }
    if (/moonbloom|月绽放|lunar[-\s]?bloom/.test(text)) {
        return "direct_moonbloom"
    }
    if (/mooncrystallize|mooncrystallise|月结晶|lunar[-\s]?crystall/.test(text)) {
        return "direct_mooncrystallize"
    }
    if (/stellarconduct|stellar[-\s]?conduct|星超导/.test(text)) {
        return "direct_stellarconduct"
    }
    if (/stellarswirl|stellar[-\s]?swirl|星扩散/.test(text)) {
        if (/anemo|风/.test(text)) return "stellarswirl_anemo"
        if (/cryo|冰/.test(text)) return "stellarswirl_cryo"
        return "direct_stellarswirl"
    }

    return ""
}

function getEffectiveDamageElement(skillKey: string, skillConfig: Record<string, any>, fumo: string) {
    if (fumo !== "None") {
        return fumo
    }

    const element = currentCharacterData.value.element
    if (!skillKey || !isNormalAttackSkill(skillKey)) {
        return element
    }

    const weapon = currentCharacterData.value.weapon
    if (weapon === "Catalyst" || (weapon === "Bow" && skillKey.startsWith("Charged"))) {
        return element
    }

    return hasElementalInfusionConfig(skillConfig) ? element : "Physical"
}

function isNormalAttackSkill(skillKey: string) {
    return /^(Normal|Charged|Plunging|Aimed)/.test(skillKey)
}

function hasElementalInfusionConfig(skillConfig: Record<string, any>) {
    return Object.entries(skillConfig).some(([name, value]) => (
        value === true
        && /(after_e|infusion|fumo|crown|e_active|skill_active|elemental)/i.test(name)
    ))
}

function normalizeTermDamageType(term: BuilderTerm) {
    const options = getDamageTypeOptions(term)
    if (!options.some(option => option.value === term.damageType)) {
        term.damageType = options[0]?.value || "normal"
    }
}

function getInitialDamageTypeForTerm(term: BuilderTerm) {
    if (isTransformativeTerm(term)) {
        return "overload"
    }

    const skill = availableSkills.value.find(item => item.key === term.skillKey)
    const options = skill ? getWasmDamageTypeOptions(skill.index, term.skillConfig, term.fumo) : []
    const recommendedType = getRecommendedDamageType(term.skillKey, skill?.name || term.skillKey, options)
    if (recommendedType) {
        return recommendedType
    }

    if (options.some(option => option.value === "normal")) {
        return "normal"
    }

    return options[0]?.value || "normal"
}

function getTermDeclaration(term: BuilderTerm, varName: string) {
    const params = buildParamLiteral(term)
    const paramsPart = params ? `(${params})` : ""
    return `dmg ${varName} = ${props.characterName}.${term.skillKey}${paramsPart}`
}

function getTermExpression(term: BuilderTerm, index: number) {
    const varName = `d${index + 1}`
    const access = isTransformativeTerm(term)
        ? `${varName}.${term.damageType}`
        : `${varName}.${term.damageType}.${term.resultType}`

    if (term.count === 1 && term.weight === 1) {
        return access
    }

    return `${access} * ${formatNumber(term.count)} * ${formatNumber(term.weight)}`
}

function buildParamLiteral(term: BuilderTerm) {
    if (isTransformativeTerm(term)) return ""

    const entries: string[] = []
    for (const config of normalizedSkillConfigs.value) {
        const value = term.skillConfig[config.name]
        if (shouldEmitConfigValue(value, config.default)) {
            entries.push(`${config.name}: ${formatDslValue(value)}`)
        }
    }
    if (term.fumo !== "None") {
        entries.push(`fumo: ${formatDslValue(term.fumo)}`)
    }

    return entries.length > 0 ? `{ ${entries.join(", ")} }` : ""
}

function shouldEmitConfigValue(value: any, defaultValue: any) {
    if (value === undefined || value === null) {
        return false
    }

    if (!isSameConfigValue(value, defaultValue)) {
        return true
    }

    if (typeof defaultValue === "boolean") {
        return defaultValue
    }

    if (typeof defaultValue === "number") {
        return Math.abs(defaultValue) > 1e-9
    }

    return defaultValue !== undefined && defaultValue !== null && defaultValue !== ""
}

function isSameConfigValue(value: any, defaultValue: any) {
    if (typeof value === "number" && typeof defaultValue === "number") {
        return Math.abs(value - defaultValue) < 1e-9
    }

    return value === defaultValue
}

function formatDslValue(value: any) {
    if (typeof value === "boolean") return value ? "true" : "false"
    if (typeof value === "number") return formatNumber(value)
    return JSON.stringify(value)
}

function formatNumber(value: number) {
    if (!Number.isFinite(value)) return "0"
    return Number(value.toFixed(6)).toString()
}
</script>

<style scoped lang="scss">
.dsl-builder {
    border: 1px solid var(--theme-border-color);
    border-radius: 6px;
    padding: 14px;
    margin-bottom: 12px;
    background: var(--theme-card-background);
}

.builder-header {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: 12px;
    margin-bottom: 12px;

    h3 {
        margin: 0 0 4px 0;
        color: var(--theme-text-color);
        font-size: 16px;
    }

    p {
        margin: 0;
        color: var(--theme-text-color);
        opacity: 0.75;
        font-size: 13px;
    }
}

.builder-actions,
.preview-actions {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
}

.toolbar-row {
    display: flex;
    align-items: center;
    gap: 10px;
    margin: 12px 0;
    color: var(--theme-text-color);
}

.hint-text {
    font-size: 12px;
    opacity: 0.68;
}

.section-panel,
.term-panel,
.preview-panel,
.empty-panel {
    border: 1px solid var(--theme-border-color);
    border-radius: 6px;
    padding: 12px;
    margin-top: 10px;
    background: var(--theme-background-color);
}

.section-panel.compact {
    margin-top: 12px;
}

.picker-config-panel {
    margin-bottom: 12px;
}

.skill-picker-table {
    width: 100%;

    :deep(.el-table__header-wrapper th .cell) {
        font-size: 16px;
        font-weight: 600;
    }

    :deep(.el-table__body .cell) {
        font-size: 15px;
    }

    :deep(.el-button.is-circle) {
        width: 34px;
        height: 34px;
        font-size: 18px;
    }
}

.skill-cell {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;

    code {
        color: #e96900;
        background: transparent;
        font-size: 13px;
        white-space: nowrap;
    }
}

.param-summary {
    color: var(--theme-text-color);
    opacity: 0.7;
    font-size: 13px;
}

.row-damage-type-control {
    :deep(.el-radio-group) {
        display: flex;
        flex-wrap: wrap;
        gap: 6px;
    }

    :deep(.el-radio-button__inner) {
        border-left: var(--el-border);
        border-radius: 4px;
        padding: 6px 10px;
        line-height: 1;
    }
}

.section-title {
    margin-bottom: 10px;
    color: var(--theme-text-color);
    font-size: 13px;
    font-weight: 600;
}

.empty-panel {
    color: var(--theme-text-color);
    opacity: 0.7;
    text-align: center;
}

.term-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    min-width: 0;
}

.term-title {
    display: flex;
    align-items: center;
    gap: 8px;
    color: var(--theme-text-color);
    font-weight: 600;
    min-width: 0;
}

.term-content {
    display: flex;
    flex-direction: column;
    gap: 6px;
    min-width: 0;
}

.term-name {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
}

.term-summary {
    color: var(--theme-text-color);
    opacity: 0.62;
    font-size: 12px;
    line-height: 1.45;
    word-break: break-all;
}

.term-actions {
    display: flex;
    align-items: center;
    justify-content: flex-end;
    flex-wrap: wrap;
    flex-shrink: 0;
}

.term-panel {
    cursor: grab;
    position: relative;
}

.term-panel.locked {
    border-style: dashed;
    opacity: 0.72;
}

.term-panel.dragging {
    opacity: 0.56;
    cursor: grabbing;
}

.lock-badge {
    flex-shrink: 0;
    padding: 2px 6px;
    border-radius: 999px;
    background: rgba(230, 162, 60, 0.14);
    color: var(--el-color-warning, #e6a23c);
    font-size: 12px;
    font-weight: 500;
}

.term-panel.drop-before::before,
.term-panel.drop-after::after {
    content: "";
    position: absolute;
    left: 8px;
    right: 8px;
    height: 3px;
    border-radius: 999px;
    background: var(--el-color-primary, #409eff);
    box-shadow: 0 0 0 2px rgba(64, 158, 255, 0.16);
}

.term-panel.drop-before::before {
    top: -7px;
}

.term-panel.drop-after::after {
    bottom: -7px;
}

.term-grid {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(180px, 1fr));
    gap: 12px;
}

.term-grid label {
    display: flex;
    flex-direction: column;
    gap: 6px;
    min-width: 0;

    > span {
        color: var(--theme-text-color);
        font-size: 12px;
        opacity: 0.8;
        white-space: nowrap;
        overflow: hidden;
        text-overflow: ellipsis;
    }
}

.skill-option {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;

    code {
        color: #e96900;
        background: transparent;
        font-size: 12px;
    }
}

.preview-panel {
    :deep(.el-textarea__inner) {
        font-family: Consolas, Monaco, "Courier New", monospace;
        font-size: 12px;
        line-height: 1.5;
    }
}

.preview-actions {
    margin-top: 10px;
}

@media (max-width: 768px) {
    .builder-header,
    .toolbar-row {
        flex-direction: column;
        align-items: stretch;
    }
}
</style>