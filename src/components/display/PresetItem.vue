<template>
    <div class="item br-3" @click="$emit('click')">
        <div class="header">
            <span class="fs-12">{{ props.name }}</span>
            <div v-if="toolbar" class="buttons flex-row">
<!--                <el-button-->
<!--                    v-if="props.calculateIcon"-->
<!--                    :icon="IconEpCPU"-->
<!--                    text-->
<!--                    size="small"-->
<!--                    circle-->
<!--                    @click.stop="$emit('cpu')"-->
<!--                    class="button"-->
<!--                    title="快速计算"-->
<!--                ></el-button>-->
                <el-button
                    :icon="IconEpDelete"
                    text
                    size="small"
                    circle
                    @click.stop="$emit('delete')"
                    class="button"
                    :title="t('misc.del')"
                ></el-button>
                <el-button
                    :icon="IconEpEdit"
                    text
                    size="small"
                    circle
                    @click.stop="$emit('rename')"
                    class="button"
                    :title="t('misc.rename')"
                ></el-button>
                <el-button
                    :icon="IconFa6SolidDownload"
                    text
                    size="small"
                    circle
                    @click.stop="$emit('download')"
                    class="button"
                    :title="t('misc.export')"
                ></el-button>
            </div>
        </div>
        <div class="body">
            <div class="detail-div fs-12">
                <img :src="characterAvatar" class="c-avatar br-50p">
<!--                <span>{{ characterChs }}</span>-->
                <span>{{ ta(characterLocaleIndex) }}</span>
            </div>
            <div class="detail-div fs-12">
                <img :src="wData?.url || FALLBACK_BADGE" class="w-avatar br-50p">
<!--                <span>{{ wData.chs }}</span>-->
                <span>{{ ta(weaponNameIndex) }}</span>
            </div>
            <div class="detail-div fs-12">
                <img :src="tfData?.badge || FALLBACK_BADGE" class="tf-avatar br-50p">
<!--                <span>{{ tfData.chs }}</span>-->
                <span>{{ ta(tfNameIndex) }}</span>
            </div>
        </div>
    </div>
</template>

<script setup lang="ts">
import { characterData } from "@character"
import { weaponData } from "@weapon"
import { targetFunctionData } from "@targetFunction"

import IconFa6SolidDownload from "~icons/fa6-solid/download"
import IconEpDelete from "~icons/ep/delete"
import IconEpEdit from "~icons/ep/edit"
import IconEpCPU from "~icons/ep/cpu"
import {IPreset} from "@/types/preset"
import {useI18n} from "@/i18n/i18n";


const { t, ta } = useI18n()

interface Props {
    item: IPreset,
    name: string,
    toolbar?: boolean,
    calculateIcon?: boolean,
}

const props = withDefaults(defineProps<Props>(), {
    toolbar: true,
    calculateIcon: true,
    name: "name",
})

const FALLBACK_BADGE = "data:image/gif;base64,R0lGODlhAQABAAD/ACwAAAAAAQABAAACADs="
const UNKNOWN_LABEL = "[无效数据]"

const characterName = computed(() => {
    return props.item?.character?.name ?? ""
})

const characterMeta = computed(() => {
    return characterData[characterName.value]
})

const characterLocaleIndex = computed(() => {
    return characterMeta.value?.nameLocale ?? UNKNOWN_LABEL
})

const characterAvatar = computed(() => {
    const data = characterMeta.value
    return data?.avatar ?? FALLBACK_BADGE
})

const characterChs = computed(() => {
    const data = characterMeta.value
    return data?.chs ?? UNKNOWN_LABEL
})

// const cData = computed(() => {
//     return characterData[characterName]
// })

const wData = computed(() => {
    return weaponData[props.item?.weapon?.name] ?? null
})

const weaponNameIndex = computed(() => {
    return wData.value?.nameLocale ?? UNKNOWN_LABEL
})

const tfData = computed(() => {
    return targetFunctionData[props.item?.targetFunction?.name] ?? null
})

const tfNameIndex = computed(() => {
    return tfData.value?.nameLocale ?? UNKNOWN_LABEL
})
</script>

<style lang="scss" scoped>
.item {
    border: 1px solid #00000011;
    display: inline-block;
    transition: 300ms;

    &:hover {
        background-color: #00000008;
        cursor: pointer;
    }

    .header {
        height: 32px;
        border-bottom: 1px solid #00000011;

        span {
            line-height: 32px;
            padding: 4px 8px;
            color: var(--theme-text-color, #123456);
        }

        .buttons {
            float: right;
            height: 32px;

            .button {
                margin: 0;
            }
        }
    }

    .body {
        padding: 8px;
        //display: flex;
        display: grid;
        gap: 4px;
        grid-template-columns: repeat(3, 1fr);

        .detail-div {
            display: flex;
            flex-direction: column;
            align-items: center;
            text-align: center;

            span {
                padding-top: 8px;
            }
        }
    }
    
}

.c-avatar, .w-avatar, .tf-avatar {
    display: block;
    height: 64px;
    width: 64px;
    border: 1px solid #e9e9e9;
}
</style>