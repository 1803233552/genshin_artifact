import {upgradePresetItem} from "@/utils/preset"
import {computed, reactive, type Ref, ref, watch} from "vue"
import {type IPreset} from "@/types/preset"

const VERSION = 3

function loadPresetOrDefault(payload: any) {
    if (!payload) {
        return {}
    } else {
        for (let name in payload) {
            let entry = payload[name]
            let item = entry.item

            try {
                entry.item = upgradePresetItem(item)
            } catch (e) {
                console.log("upgrade preset item failed")
                console.log(e)
            }
        }

        return payload
    }
}

export interface PresetEntry {
    name: string,
    item: IPreset,
    version: number,
    sortOrder?: number
}

function f() {
    const presets: Ref<Record<string, PresetEntry>> = ref(loadPresetOrDefault(null))

    function init(payload: any) {
        presets.value = loadPresetOrDefault(payload)
    }

    function addOrOverwrite(name: string, item: IPreset) {
        const existingSortOrder = presets.value[name]?.sortOrder
        const maxOrder = Object.values(presets.value).reduce((max, e) => Math.max(max, e.sortOrder ?? 0), 0)
        presets.value[name] = {
            name,
            item,
            version: VERSION,
            sortOrder: existingSortOrder ?? (maxOrder + 1)
        }
    }

    function getPreset(name: string): PresetEntry | undefined {
        return presets.value[name]
    }

    function deletePreset(name: string) {
        delete presets.value[name]
    }

    function renamePreset(oldName: string, newName: string) {
        console.log("Store renamePreset:", oldName, "->", newName);
        if (presets.value[oldName] && oldName !== newName) {
            const entry = presets.value[oldName]
            const item = entry.item
            item.name = newName // 同时也更新内部 item 的名字
            
            const newPresets = { ...presets.value }
            const newEntry = { ...entry, name: newName, item }
            delete newPresets[oldName]
            newPresets[newName] = newEntry
            presets.value = newPresets
            console.log("Store presets updated, size:", Object.keys(presets.value).length);
        }
    }

    function reorderPresets(orderedNames: string[]) {
        orderedNames.forEach((name, index) => {
            if (presets.value[name]) {
                presets.value[name] = { ...presets.value[name], sortOrder: index }
            }
        })
    }

    const allFlat = computed(() => {
        const entries = Object.values(presets.value)
        return [...entries].sort((a, b) => {
            const orderA = a.sortOrder ?? 0
            const orderB = b.sortOrder ?? 0
            if (orderA !== orderB) return orderA - orderB
            return a.name.localeCompare(b.name)
        })
    })

    const count = computed(() => {
        return Object.keys(presets.value).length;
    })

    return {
        presets,

        init,
        addOrOverwrite,
        deletePreset,
        getPreset,
        renamePreset,
        reorderPresets,

        allFlat,
        count
    }
}

const s = f()

export function watchContent() {
    return s.presets.value
}

// watch(() => {
//     return s.presets.value
// }, newValue => {
//     localStorage.setItem("presets5", JSON.stringify(newValue))
// }, {
//     deep: true
// })

export const usePresetStore = () => {
    return s
}
