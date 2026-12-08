// @ts-ignore
import {buffData} from "@buff"
import {RandomIDProvider} from "@/utils/idProvider"
import {deepCopy} from "@/utils/common"
import type {IBuffWasm, IBuff} from "@/types/preset"

export interface BuffEntry {
    id: number,
    name: string,
    config: any,
    lock: boolean,
}

export interface BuffConfigGroup {
    name: string,
    buffs: IBuff[],
}

export function useBuff() {
    const buffs = ref<BuffEntry[]>([])
    const buffConfigGroups = ref<BuffConfigGroup[]>([{ name: "默认", buffs: [] }])
    const activeBuffConfigGroupIndex = ref(0)
    const idGenerator = new RandomIDProvider()
    let syncing = false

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

    function syncCurrentGroupFromBuffs() {
        if (syncing) return
        const group = buffConfigGroups.value[activeBuffConfigGroupIndex.value]
        if (group) {
            group.buffs = buffs.value.map(b => ({
                name: b.name,
                config: deepCopy(b.config),
                lock: b.lock
            }))
        }
    }

    function restoreBuffsFromGroup(index: number) {
        const group = buffConfigGroups.value[index]
        if (!group) return
        syncing = true
        buffs.value = group.buffs.map(b => ({
            id: idGenerator.generateId(),
            name: b.name,
            config: deepCopy(b.config),
            lock: b.lock
        }))
        nextTick(() => {
            syncing = false
        })
    }

    function switchBuffConfigGroup(index: number) {
        if (index === activeBuffConfigGroupIndex.value) return
        if (index < 0 || index >= buffConfigGroups.value.length) return
        syncCurrentGroupFromBuffs()
        activeBuffConfigGroupIndex.value = index
        restoreBuffsFromGroup(index)
    }

    function generateGroupName(): string {
        const nameSet = new Set(buffConfigGroups.value.map(g => g.name))
        let n = buffConfigGroups.value.length + 1
        let name = `配置${n}`
        while (nameSet.has(name)) {
            n++
            name = `配置${n}`
        }
        return name
    }

    function addBuffConfigGroup(copyCurrent = false) {
        syncCurrentGroupFromBuffs()
        const current = buffConfigGroups.value[activeBuffConfigGroupIndex.value]
        const buffsToCopy = copyCurrent && current ? deepCopy(current.buffs) : []
        const group: BuffConfigGroup = { name: generateGroupName(), buffs: buffsToCopy }
        buffConfigGroups.value.push(group)
        activeBuffConfigGroupIndex.value = buffConfigGroups.value.length - 1
        syncing = true
        buffs.value = buffsToCopy.map(b => ({
            id: idGenerator.generateId(),
            name: b.name,
            config: deepCopy(b.config),
            lock: b.lock
        }))
        nextTick(() => {
            syncing = false
        })
    }

    function deleteBuffConfigGroup(index: number) {
        if (buffConfigGroups.value.length <= 1) return
        buffConfigGroups.value.splice(index, 1)
        if (activeBuffConfigGroupIndex.value >= buffConfigGroups.value.length) {
            activeBuffConfigGroupIndex.value = buffConfigGroups.value.length - 1
        }
        restoreBuffsFromGroup(activeBuffConfigGroupIndex.value)
    }

    function renameBuffConfigGroup(index: number, name: string) {
        if (index < 0 || index >= buffConfigGroups.value.length) return
        buffConfigGroups.value[index].name = name
    }

    function reorderBuffConfigGroups(order: number[]) {
        const all = [...buffConfigGroups.value]
        const reordered = order.map(i => all[i]).filter(Boolean)
        if (reordered.length !== all.length) return
        const current = buffConfigGroups.value[activeBuffConfigGroupIndex.value]
        buffConfigGroups.value = reordered
        const newIndex = reordered.indexOf(current)
        activeBuffConfigGroupIndex.value = newIndex >= 0 ? newIndex : 0
    }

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
    }

    function deleteBuff(id: number) {
        const index = buffs.value.findIndex(e => e.id === id)
        buffs.value.splice(index, 1)
    }

    function toggleBuff(id: number) {
        const index = buffs.value.findIndex(e => e.id === id)
        const v = buffs.value[index].lock
        buffs.value[index].lock = !v
    }

    watch(buffs, () => {
        syncCurrentGroupFromBuffs()
    }, { deep: true })

    return {
        buffs,

        buffsInterface,

        buffConfigGroups,
        activeBuffConfigGroupIndex,

        addBuff,
        deleteBuff,
        toggleBuff,

        switchBuffConfigGroup,
        addBuffConfigGroup,
        deleteBuffConfigGroup,
        renameBuffConfigGroup,
        reorderBuffConfigGroups,
        syncCurrentGroupFromBuffs,
        restoreBuffsFromGroup,
    }
}
