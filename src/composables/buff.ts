// @ts-ignore
import {buffData} from "@buff"
import {RandomIDProvider} from "@/utils/idProvider"
import type {IBuffWasm} from "@/types/preset"
import {deepCopy} from "@/utils/common"
import {ref, computed, nextTick, watch} from "vue"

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
                config: buff.config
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

    // 添加新配置组
    function addBuffConfigGroup() {
        // 先保存当前配置组
        syncCurrentGroupFromBuffs()
        
        const groupCount = buffConfigGroups.value.length + 1
        // 新配置组应该是空的
        const newGroup: BuffConfigGroupSnapshot = {
            name: `配置${groupCount}`,
            buffs: []  // 空的buff列表
        }
        buffConfigGroups.value.push(newGroup)
        
        // 切换到新配置组，并清空当前buffs
        activeBuffConfigGroupIndex.value = buffConfigGroups.value.length - 1
        
        // 标记正在恢复，防止watch触发同步覆盖新配置组
        isRestoringGroup = true
        buffs.value = []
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
        syncCurrentGroupFromBuffs,
        restoreBuffsFromGroup,
    }
}

