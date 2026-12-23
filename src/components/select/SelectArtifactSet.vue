<template>
    <el-select
        @update:modelValue="emits('update:modelValue', $event)"
        :model-value="props.modelValue"
        :disabled="props.disabled"
        :multiple="props.multiple"
        :multiple-limit="props.multipleLimit"
        :placeholder="props.placeholder"
        :clearable="props.clearable"
    >
        <el-option
            v-if="props.anyOption"
            :label="t('misc.any')"
            value="any"
        >
        </el-option>
        <el-option
            v-for="item in allArtifactsName"
            :key="item.name"
            :label="ta(item.nameLocale)"
            :value="item.name"
        >
            <div class="item">
                <img :src="item.url" class="tn">
                <span>{{ ta(item.nameLocale) }}</span>
                <span v-if="props.showCount && artifactCountBySet[item.name]" style="margin-left: 4px; color: #909399">
                    ({{ artifactCountBySet[item.name] }})
                </span>
            </div>
        </el-option>
    </el-select>
</template>

<script setup lang="ts">
import { computed } from "vue"
import { artifactsData } from "@asset/artifacts"
import { getArtifactThumbnailURL } from "@util/utils"
import {useI18n} from "@/i18n/i18n"
import { useArtifactStore } from "@/store/pinia/artifact"

const artifactStore = useArtifactStore()

const artifactCountBySet = computed(() => {
    const counts: Record<string, number> = {}
    for (const art of artifactStore.artifacts.value.values()) {
        const setName = art.setName
        counts[setName] = (counts[setName] || 0) + 1
    }
    return counts
})

let allArtifacts = Object.values(artifactsData)
allArtifacts.sort((a: any, b: any) => {
    const starOrder = b.maxStar - a.maxStar
    if (starOrder !== 0) {
        return starOrder
    }
    return (b.internalId ?? 0) - (a.internalId ?? 0)
})
let allArtifactsName = allArtifacts.map((item: any) => {
    return {
        name: item.eng,
        // chs: item.chs,
        url: getArtifactThumbnailURL(item.eng),
        nameLocale: item.nameLocale,
    };
});
Object.freeze(allArtifactsName)


interface Emits {
    (e: "update:modelValue", value: string | string[]): void
}

const emits = defineEmits<Emits>()

interface Props {
    modelValue: string | string[],
    disabled?: boolean,
    anyOption?: boolean,
    multiple?: boolean,
    multipleLimit?: number,
    placeholder?: string,
    showCount?: boolean,
    clearable?: boolean,
}

const props = withDefaults(defineProps<Props>(), {
    modelValue: "",
    disabled: false,
    anyOption: false,
    multiple: false,
    multipleLimit: 2,
    placeholder: "Select",
    showCount: false,
    clearable: false,
})

const { t, ta } = useI18n()
</script>

<style scoped>
.tn {
    height: 80%;
    border-radius: 50%;
    display: inline-block;
    margin-right: 8px;
}

.item {
    display: flex;
    align-items: center;
    height: 100%;
}
</style>