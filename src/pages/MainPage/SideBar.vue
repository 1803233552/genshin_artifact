<template>
    <div class="root">
        <el-menu
            :default-active="doRoute ? $route.fullPath : '/intro'"
            style="border: none"
            @select="doRoute ? undefined : handleSelect($event)"
            :mode="mode"
            :router="doRoute"
        >
            <el-menu-item index="/intro">
                <el-icon><i-ep-home-filled></i-ep-home-filled></el-icon>
                <span>{{ t("nav.home") }}</span>
            </el-menu-item>
            <el-menu-item index="/setup">
                <el-icon><i-ep-setting></i-ep-setting></el-icon>
                <span>{{ t("nav.setup") }}</span>
            </el-menu-item>
            <el-menu-item index="/theme">
                <el-icon><i-ep-brush></i-ep-brush></el-icon>
                <span>{{ t("nav.theme") }}</span>
            </el-menu-item>
            <el-menu-item index="/account">
                <el-icon><i-ep-user /></el-icon>
                <span>{{ t("nav.account") }} / {{ currentAccountName }}</span>
<!--                <div class="sync-icon">-->
<!--                    <el-icon>-->
<!--                        <i-ep-folder-checked v-if="syncStatus === 'synced'" />-->
<!--                        <i-ep-sort v-else-if="syncStatus === 'syncing'" />-->
<!--                        <i-ep-folder-remove v-else/>-->
<!--                    </el-icon>-->
<!--                </div>-->
            </el-menu-item>

            <el-menu-item-group>
                <template #title>
                    {{ t("nav.repo") }}
                </template>
                <el-menu-item index="/artifacts">
                    <el-icon><i-ep-help-filled /></el-icon>
                    {{ t("nav.artifact") }}
                </el-menu-item>
                <el-menu-item index="/artifacts-kumi">
                    <el-icon><i-ep-help-filled /></el-icon>
                    {{ t("nav.kumi") }}
                </el-menu-item>
                <el-menu-item index="/presets">
                    <el-icon><i-ep-menu /></el-icon>
                    {{ t("nav.preset") }}
                </el-menu-item>
            </el-menu-item-group>

            <el-menu-item-group>
                <template #title>
                    {{ t("nav.compute") }}
                </template>
                <el-menu-item index="/calculate">
                    <el-icon><i-ep-cpu /></el-icon>
                    {{ t("nav.calculate") }}
                </el-menu-item>
                <el-menu-item index="/team-optimization">
                    <el-icon><i-ep-cpu /></el-icon>
                    {{ t("nav.teamOptimize") }}
                </el-menu-item>
                <el-menu-item index="/potential">
                    <el-icon><i-ep-opportunity /></el-icon>
                    {{ t("nav.potential") }}
                </el-menu-item>
                <el-menu-item index="/best-set">
                    <el-icon><i-ep-medal /></el-icon>
                    {{ t("nav.bestSet") }}
                </el-menu-item>
                <el-menu-item index="/ranking">
                    <el-icon><i-ep-medal /></el-icon>
                    {{ t("nav.ranking") }}
                </el-menu-item>
                <el-menu-item index="/character">
                    <el-icon><i-ep-histogram /></el-icon>
                    {{ t("nav.monaDB") }}
                </el-menu-item>
            </el-menu-item-group>

            <el-menu-item-group>
                <template #title>{{ t("nav.other") }}</template>
                <el-menu-item index="/playground">
                    <el-icon><i-fa6-solid-terminal /></el-icon>
                    {{ t("nav.playground") }}
                </el-menu-item>
                <el-menu-item index="/dsl-doc">
                    <el-icon><i-ep-document /></el-icon>
                    {{ t("nav.dslDoc") }}
                </el-menu-item>
            </el-menu-item-group>

            <el-menu-item-group>
                <template #title>
                    {{ t("nav.about") }}
                </template>
                <el-menu-item index="/help">
                    <el-icon><i-ep-question-filled /></el-icon>
                    {{ t("nav.help") }}
                </el-menu-item>

                <el-menu-item index="/tomodachi">
                    <el-icon><i-ep-link /></el-icon>
                    {{ t("nav.link") }}
                </el-menu-item>

                <el-menu-item index="/help/character-sponsor">
                    <el-icon><i-ep-medal /></el-icon>
                    {{ t("helpPage.characterSponsorTitle") }}
                </el-menu-item>

                <el-menu-item index="/help/about">
                    <el-icon><i-ep-info-filled /></el-icon>
                    {{ t("helpPage.aboutTitle") }}
                </el-menu-item>
            </el-menu-item-group>
        </el-menu>
    </div>
</template>

<script lang="ts">
import { defineComponent, computed, onMounted } from "vue"
import {useI18n} from "@/i18n/i18n"
import { useAccountStore } from "@/store/pinia/account"
import { useTauriStore } from "@/store/pinia/tauri"

export default defineComponent({
    name: "SideBar",
    props: {
        items: {
            type: Array,
            default: () => [],
        },
        mode: {
            type: String,
            default: "vertical",
        },
        doRoute: {
            type: Boolean,
            default: true,
        },
        enableMinimize: {
            type: Boolean,
            default: false
        }
    },
    data() {
        return {
            minimized: false,
        }
    },
    methods: {
        handleSelect(index: string) {
            this.$emit("select", index)
        }
    },
    setup() {
        const { t } = useI18n()
        const accountStore = useAccountStore()
        const tauriStore = useTauriStore()

        return {
            t,
            syncStatus: accountStore.syncStatus,
            currentAccountName: accountStore.currentAccountName,
            isTauri: tauriStore.isTauri,
            alwaysOnTop: computed(() => tauriStore.alwaysOnTop),
            toggleAlwaysOnTop: tauriStore.toggleAlwaysOnTop,
        }
    }
})
</script>

<style scoped>

.item {
    padding: 0 32px;
}

.sync-icon {
    width: 100%;
    text-align: right;
}
</style>
