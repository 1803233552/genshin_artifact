// @ts-ignore
import {buffData} from "@buff"
import {RandomIDProvider} from "@/utils/idProvider"
import type {IBuffWasm} from "@/types/preset"
import {deepCopy} from "@/utils/common"
import {ref, computed, nextTick, watch} from "vue"

// 根据当前 buffData 定义，对旧的 config 做补全和清理
// - 新增字段：用默认值填充
// - 已删除字段：丢弃
// - 已有字段：保留用户设置
function sanitizeBuffConfig(name: string, config: any): any {
    const data = buffData[name]
    if (!data) return config

    // NoConfig 类型
    if (data.config.length === 0) {
        return "NoConfig"
    }

    // 构建默认 config
    const defaultConfig: any = {}
    for (const c of data.config) {
        defaultConfig[c.name] = c.default
    }

    // 如果旧 config 不是对象结构（比如从 NoConfig 变成了有配置的），直接用默认
    if (typeof config !== "object" || config === null || !config[name]) {
        return { [name]: defaultConfig }
    }

    // 以默认值为底，用旧值中仍存在的字段覆盖
    const oldFields = config[name]
    const merged: any = { ...defaultConfig }
    for (const key of Object.keys(defaultConfig)) {
        if (key in oldFields) {
            merged[key] = oldFields[key]
        }
    }

    return { [name]: merged }
}

export interface BuffConfigGroup {
    name: string,
    config: any,
}

export interface BuffEntry {
    id: number,
    name: string,
    config: any,  // 当前激活的配置
    lock: boolean,
}

// 全局BUFF配置组 - 保存整个buff列表的快照
export interface BuffConfigGroupSnapshot {
    name: string,
    buffs: Omit<BuffEntry, "id">[],  // 不包含id，恢复时重新生成
}

// 全局状态 - 所有组件共享
const buffs = ref<BuffEntry[]>([])
const buffConfigGroups = ref<BuffConfigGroupSnapshot[]>([
    { name: "默认", buffs: [] }
])
const activeBuffConfigGroupIndex = ref(0)
const idGenerator = new RandomIDProvider()

// 标记是否正在恢复配置组，防止同步时覆盖
let isRestoringGroup = false

export function useBuff() {

    const buffsUnlocked = computed((): BuffEntry[] => {
        return buffs.value.filter(e => !e.lock)
    })

    const buffsInterface = computed((): IBuffWasm[] => {
        let temp = []
        for (let buff of buffsUnlocked.value) {
            temp.push({
                name: buff.name,
                config: sanitizeBuffConfig(buff.name, buff.config)
            })
        }
        return temp
    })
    
    // 将当前buffs同步到当前配置组
    function syncCurrentGroupFromBuffs() {
        // 如果正在恢复配置组，跳过同步
        if (isRestoringGroup) return
        
        const currentGroup = buffConfigGroups.value[activeBuffConfigGroupIndex.value]
        if (currentGroup) {
            currentGroup.buffs = buffs.value.map(buff => ({
                name: buff.name,
                config: deepCopy(buff.config),
                lock: buff.lock
            }))
        }
    }

    // 深度监听buffs变化，自动同步到配置组
    watch(buffs, () => {
        syncCurrentGroupFromBuffs()
    }, { deep: true })

    function addBuff(name: string) {
        const data = buffData[name]
        let defaultConfig: any = {}
        for (let c of data.config) {
            defaultConfig[c.name] = c.default
        }

        let config
        if (data.config.length === 0) {
            config = "NoConfig"
        } else {
            config = {
                [name]: defaultConfig
            }
        }

        buffs.value.push({
            name,
            config,
            id: idGenerator.generateId(),
            lock: false
        })
        // watch会自动同步
    }

    function deleteBuff(id: number) {
        const index = buffs.value.findIndex(e => e.id === id)
        buffs.value.splice(index, 1)
        // watch会自动同步
    }

    function toggleBuff(id: number) {
        const index = buffs.value.findIndex(e => e.id === id)
        const v = buffs.value[index].lock
        buffs.value[index].lock = !v
        // watch会自动同步
    }

    // 从配置组恢复buffs
    function restoreBuffsFromGroup(groupIndex: number) {
        const group = buffConfigGroups.value[groupIndex]
        if (!group) return

        // 标记正在恢复，防止触发同步
        isRestoringGroup = true
        
        const newBuffs: BuffEntry[] = group.buffs.map(buff => ({
            id: idGenerator.generateId(),
            name: buff.name,
            config: deepCopy(buff.config),
            lock: buff.lock
        }))
        
        buffs.value = newBuffs
        
        // 使用nextTick确保响应式更新完成后再取消标记
        nextTick(() => {
            isRestoringGroup = false
        })
    }

    // 生成不与现有配置组重名的新名称
    function generateUniqueGroupName(): string {
        const existingNames = new Set(buffConfigGroups.value.map(g => g.name))
        let count = buffConfigGroups.value.length + 1
        let name = `配置${count}`
        while (existingNames.has(name)) {
            count++
            name = `配置${count}`
        }
        return name
    }

    // 添加新配置组
    function addBuffConfigGroup(copyCurrent: boolean = false) {
        // 先保存当前配置组
        syncCurrentGroupFromBuffs()
        
        const activeGroup = buffConfigGroups.value[activeBuffConfigGroupIndex.value]
        // 复制快照（仅用于存储，不用于直接还原到 buffs.value）
        const copiedBuffs: Omit<BuffEntry, "id">[] = copyCurrent && activeGroup
            ? deepCopy(activeGroup.buffs)
            : []

        const newGroup: BuffConfigGroupSnapshot = {
            name: generateUniqueGroupName(),
            buffs: copiedBuffs
        }
        buffConfigGroups.value.push(newGroup)
        
        // 切换到新配置组
        activeBuffConfigGroupIndex.value = buffConfigGroups.value.length - 1
        
        // 标记正在恢复，防止watch触发同步覆盖新配置组
        isRestoringGroup = true
        buffs.value = copiedBuffs.map(buff => ({
            id: idGenerator.generateId(),
            name: buff.name,
            config: deepCopy(buff.config),
            lock: buff.lock
        }))
        nextTick(() => {
            isRestoringGroup = false
        })
    }

    // 删除配置组
    function deleteBuffConfigGroup(groupIndex: number) {
        if (buffConfigGroups.value.length <= 1) return
        
        buffConfigGroups.value.splice(groupIndex, 1)
        
        // 调整当前激活的索引
        if (activeBuffConfigGroupIndex.value >= buffConfigGroups.value.length) {
            activeBuffConfigGroupIndex.value = buffConfigGroups.value.length - 1
        }
        
        // 恢复新的当前配置组
        restoreBuffsFromGroup(activeBuffConfigGroupIndex.value)
    }

    // 切换配置组
    function switchBuffConfigGroup(groupIndex: number) {
        if (groupIndex === activeBuffConfigGroupIndex.value) return
        if (groupIndex < 0 || groupIndex >= buffConfigGroups.value.length) return
        
        // 保存当前配置组
        syncCurrentGroupFromBuffs()
        
        // 切换到新配置组
        activeBuffConfigGroupIndex.value = groupIndex
        restoreBuffsFromGroup(groupIndex)
    }

    // 重命名配置组
    function renameBuffConfigGroup(groupIndex: number, newName: string) {
        if (groupIndex < 0 || groupIndex >= buffConfigGroups.value.length) return
        buffConfigGroups.value[groupIndex].name = newName
    }

    // 重新排序配置组
    function reorderBuffConfigGroups(newOrder: number[]) {
        const oldGroups = [...buffConfigGroups.value]
        const reordered = newOrder.map(i => oldGroups[i]).filter(Boolean)
        if (reordered.length !== oldGroups.length) return
        
        // 找到当前激活组在新顺序中的位置
        const oldActiveGroup = oldGroups[activeBuffConfigGroupIndex.value]
        buffConfigGroups.value = reordered
        const newActiveIndex = reordered.indexOf(oldActiveGroup)
        activeBuffConfigGroupIndex.value = newActiveIndex >= 0 ? newActiveIndex : 0
    }

    return {
        buffs,
        buffConfigGroups,
        activeBuffConfigGroupIndex,

        buffsInterface,

        addBuff,
        deleteBuff,
        toggleBuff,
        
        // 配置组管理
        addBuffConfigGroup,
        deleteBuffConfigGroup,
        switchBuffConfigGroup,
        renameBuffConfigGroup,
        reorderBuffConfigGroups,
        syncCurrentGroupFromBuffs,
        restoreBuffsFromGroup,
    }
}

