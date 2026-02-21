<template>
    <div>
        <el-form label-width="120px" label-position="left">
            <el-form-item>
                <template #label>
                    <div class="setup-item-label">
<!--                        <el-icon class="icon" :size="20"><i-fa6-solid-language></i-fa6-solid-language></el-icon>-->
                        {{ t("misc.lang") }}
                    </div>
                </template>

                <el-select :model-value="locale" @update:modelValue="handleSetLocale($event)">
                    <el-option label="简体中文" value="zh-cn"></el-option>
                    <el-option label="English" value="en"></el-option>
                </el-select>
            </el-form-item>

            <el-form-item>
                <template #label>
                    <div class="setup-item-label">
                        {{ t("setupPage.storage") }}
                    </div>
                </template>
                <el-popconfirm @confirm="handleClearLocalStorage" :title="t('setupPage.confirmClear')">
                    <template #reference>
                        <el-button type="danger" :icon="IconEpDelete">{{ t("setupPage.clear") }}</el-button>
                    </template>
                </el-popconfirm>
            </el-form-item>

            <el-form-item>
                <template #label>
                    <div class="setup-item-label">
                        {{ t("setupPage.enemyDefaults") }}
                    </div>
                </template>
                <el-button type="primary" @click="showEnemyDefaults = true">{{ t('setupPage.edit') }}</el-button>
            </el-form-item>

            <el-form-item v-if="isTauri">
                <template #label>
                    <div class="setup-item-label">
                        {{ t("setupPage.alwaysOnTop") }}
                    </div>
                </template>
                <el-switch :model-value="alwaysOnTop" @update:model-value="handleSetAlwaysOnTop" />
            </el-form-item>

            <el-form-item v-if="isTauri">
                <template #label>
                    <div class="setup-item-label">
                        {{ t("setupPage.version") }}
                    </div>
                </template>
                <div style="display: flex; align-items: center; gap: 12px">
                    <el-tag type="info">V{{ version }}</el-tag>
                    <el-button type="primary" @click="handleCheckUpdate" :loading="checkingUpdate">
                        {{ t("setupPage.checkUpdate") }}
                    </el-button>
                </div>
            </el-form-item>
        </el-form>
        
        <el-dialog v-model="showEnemyDefaults" width="520px" :title="t('setupPage.enemyDefaults')">
            <enemy-config v-model="tempDefaults" />

            <template #footer>
                <el-button @click="handleRestoreFactory">{{ t('setupPage.restoreDefault') }}</el-button>
                <el-button type="primary" @click="handleSaveEnemyDefaults">{{ t('setupPage.save') }}</el-button>
            </template>
        </el-dialog>
    </div>
</template>

<script setup lang="ts">
import localforage from "localforage"
import {useI18n} from "@/i18n/i18n"
import IconEpDelete from "~icons/ep/delete"
import { ref, nextTick, onMounted, computed } from 'vue'
import { ElLoading, ElMessage, ElMessageBox } from 'element-plus'
import EnemyConfig from "@/pages/NewArtifactPlanPage/EnemyConfig.vue"
import { useEnemy } from "@/composables/enemy"
import { useTauriStore } from '@/store/pinia/tauri'

const { t, setLocale, locale } = useI18n()

const { loadDefaults, saveDefaults, getFactoryDefaults } = useEnemy()
const tauriStore = useTauriStore()

const isTauri = tauriStore.isTauri
const alwaysOnTop = computed(() => tauriStore.alwaysOnTop)

async function handleSetAlwaysOnTop(val: any) {
    await tauriStore.setAlwaysOnTop(val)
}

const version = process.env.MONA_VERSION

let showEnemyDefaults = ref(false)
let tempDefaults = ref(loadDefaults())

let checkingUpdate = ref(false)

async function handleCheckUpdate() {
    if (!isTauri) return

    checkingUpdate.value = true
    try {
        const { checkUpdate, installUpdate } = await import('@tauri-apps/api/updater')
        const { relaunch } = await import('@tauri-apps/api/process')

        const updateResult = await checkUpdate()
        if (updateResult.shouldUpdate) {
            const manifest = updateResult.manifest
            const newVersion = manifest?.version

            const body = (manifest?.body || t('setupPage', 'noUpdateContent')).replace(/\n/g, '<br>')
            const message = `${t('setupPage', 'updateFound').replace('{version}', newVersion ?? '')}<br><br><b>${t('setupPage', 'updateContent')}</b><br>${body}`

            ElMessageBox.confirm(
                message,
                t('setupPage', 'updateTitle'),
                {
                    dangerouslyUseHTMLString: true,
                    confirmButtonText: t('setupPage', 'updateNow'),
                    cancelButtonText: t('setupPage', 'skipVersion'),
                    type: 'info',
                    closeOnClickModal: false,
                    distinguishCancelAndClose: true
                }
            ).then(async () => {
                const loading = ElLoading.service({
                    lock: true,
                    text: t('setupPage', 'updating'),
                    background: 'rgba(0, 0, 0, 0.7)',
                })

                try {
                    await installUpdate()
                    await relaunch()
                } catch (e) {
                    loading.close()
                    ElMessage.error(t('setupPage', 'updateFail').replace('{error}', String(e)))
                }
            }).catch((action) => {
                if (action === 'cancel') {
                    if (newVersion) {
                        localStorage.setItem('mona_skipped_version', newVersion)
                        ElMessage({
                            message: t('setupPage', 'skippedHint').replace('{version}', newVersion),
                            type: 'success',
                        })
                    }
                }
            })
        } else {
            ElMessage.success(t('setupPage', 'alreadyLatest'))
        }
    } catch (e) {
        console.error('检查更新失败:', e)
        ElMessage.error(t('setupPage', 'checkUpdateFail'))
    } finally {
        checkingUpdate.value = false
    }
}

function handleClearLocalStorage() {
    localStorage.clear()
    localforage.clear()
}

async function handleSetLocale(lang: string) {
    const loading = ElLoading.service({
        fullscreen: true,
        lock: true,
        text: t("setupPage.loading"),
    })

    await nextTick()

    await setLocale(lang).finally(() => {
        loading.close()
    })
}

function handleSaveEnemyDefaults() {
    try {
        const ok = saveDefaults(tempDefaults.value)
        if (ok) {
            // close dialog first to remove overlay, then show message
            showEnemyDefaults.value = false
            // small delay to ensure dialog has closed and overlay removed
            setTimeout(() => {
                ElMessage.success(t('setupPage.saveSuccess'))
            }, 100)
        } else {
            ElMessage.error(t('setupPage.saveFail'))
        }
    } catch (e) {
        ElMessage.error(t('setupPage.saveFail'))
    }
}

function handleRestoreFactory() {
    // restore to built-in factory defaults (do not change persisted storage)
    tempDefaults.value = getFactoryDefaults()
}
</script>

<style scoped lang="scss">
.setup-item-label {
    display: flex;
    align-items: center;

    //.icon {
    //    //margin-right: 4px;
    //    width: 36px;
    //}
}
</style>
