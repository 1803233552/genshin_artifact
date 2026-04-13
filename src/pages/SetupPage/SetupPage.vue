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

            <!-- WebDAV 云同步 (仅 Tauri) -->
            <template v-if="isTauri">
                <el-form-item>
                    <template #label>
                        <div class="setup-item-label">云同步 (WebDAV)</div>
                    </template>
                    <span style="color: #909399; font-size: 13px">功能测试中，请先做好数据备份。云存储可能有流量额度限制。</span>
                </el-form-item>

                <el-form-item label="WebDAV 地址">
                    <el-input v-model="webdavUrl" placeholder="https://dav.jianguoyun.com/dav/" />
                </el-form-item>
                <el-form-item label="用户名">
                    <el-input v-model="webdavUsername" placeholder="邮箱或用户名" />
                </el-form-item>
                <el-form-item label="密码">
                    <el-input v-model="webdavPassword" type="password" show-password placeholder="应用密码（非登录密码）" />
                </el-form-item>
                <el-form-item label="远程目录">
                    <el-input v-model="webdavFolder" placeholder="/genshin_artifact/" />
                </el-form-item>
                <el-form-item label="操作">
                    <div style="display: flex; gap: 8px; flex-wrap: wrap">
                        <el-button @click="handleTestWebDav" :loading="webdavTesting">测试连接</el-button>
                        <el-button type="primary" @click="handleSaveWebDavConfig">保存配置</el-button>
                        <el-button type="success" @click="handleWebDavBackup" :loading="webdavBacking" :disabled="webdavRestoring">备份到云端</el-button>
                        <el-button type="warning" @click="handleWebDavRestore" :loading="webdavRestoring" :disabled="webdavBacking">从云端恢复</el-button>
                    </div>
                </el-form-item>
                <el-form-item label="提示" v-if="!webdavUrl">
                    <span style="color: #909399; font-size: 13px">
                        推荐使用<el-link type="primary" href="https://www.jianguoyun.com" target="_blank">坚果云</el-link>（免费 WebDAV）。
                        在坚果云"账户信息 → 安全选项 → 第三方应用管理"中创建应用密码。
                    </span>
                </el-form-item>
            </template>

            <!-- 手动导出/导入数据 -->
            <el-form-item>
                <template #label>
                    <div class="setup-item-label">数据导出 / 导入</div>
                </template>
                <div style="display: flex; gap: 8px; flex-wrap: wrap">
                    <el-button type="primary" @click="handleExportData">导出全部数据</el-button>
                    <el-button type="warning" @click="handleImportData">导入数据文件</el-button>
                </div>
            </el-form-item>
            <el-form-item label="说明">
                <span style="color: #909399; font-size: 13px">
                    导出为 JSON 文件保存到本地，可用于手动备份或迁移数据到其他设备。
                </span>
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
import {
    loadWebDavConfig, saveWebDavConfig as persistWebDavConfig,
    testConnection, uploadBackup, downloadBackup, getRemoteInfo
} from '@/utils/webdav'

const { t, setLocale, locale } = useI18n()

/** 重启应用（Tauri 用 relaunch，Web 端用 location.reload） */
async function restartApp(delayMs = 0) {
    const doRestart = async () => {
        try {
            const { relaunch } = await import('@tauri-apps/api/process')
            await relaunch()
        } catch {
            location.reload()
        }
    }
    if (delayMs > 0) {
        return new Promise<void>(resolve => setTimeout(async () => { await doRestart(); resolve() }, delayMs))
    }
    await doRestart()
}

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

async function handleClearLocalStorage() {
    const webdavConfig = localStorage.getItem('mona_webdav_config')
    localStorage.clear()
    if (webdavConfig) localStorage.setItem('mona_webdav_config', webdavConfig)
    await localforage.clear()
    await restartApp()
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

// ========== WebDAV 云同步 ==========
const savedConfig = loadWebDavConfig()
const webdavUrl = ref(savedConfig?.url || '')
const webdavUsername = ref(savedConfig?.username || '')
const webdavPassword = ref(savedConfig?.password || '')
const webdavFolder = ref(savedConfig?.folder || '/genshin_artifact/')
const webdavTesting = ref(false)
const webdavBacking = ref(false)
const webdavRestoring = ref(false)
const webdavSyncing = computed(() => webdavBacking.value || webdavRestoring.value)

function getWebDavConfig() {
    return {
        url: webdavUrl.value,
        username: webdavUsername.value,
        password: webdavPassword.value,
        folder: webdavFolder.value,
        autoSync: false,
    }
}

/** 统计 localforage 数据摘要 */
async function collectLocalSummary() {
    const allData: Record<string, any> = {}
    let artifactCount = 0
    let presetCount = 0
    let kumiCount = 0
    let accountCount = 0

    await localforage.iterate((value: any, key: string) => {
        allData[key] = value
        if (key.startsWith('mona_account_artifacts_') && value) {
            const positions = ['flower', 'feather', 'sand', 'cup', 'head']
            for (const pos of positions) {
                if (Array.isArray(value[pos])) artifactCount += value[pos].length
            }
        } else if (key.startsWith('mona_account_presets_') && value) {
            if (Array.isArray(value)) presetCount += value.length
            else if (typeof value === 'object') presetCount += Object.keys(value).length
        } else if (key.startsWith('mona_account_kumi_') && value) {
            if (Array.isArray(value)) kumiCount += value.length
            else if (typeof value === 'object') kumiCount += Object.keys(value).length
        } else if (key === 'mona_accounts' && value) {
            accountCount = Array.isArray(value.allAccounts) ? value.allAccounts.length : 1
        }
    })

    return { allData, artifactCount, presetCount, kumiCount, accountCount }
}

/** 统计远程备份数据摘要 */
function summarizeRemoteData(data: any) {
    let artifactCount = 0
    let presetCount = 0
    let kumiCount = 0
    let accountCount = 0
    const timestamp = data?._timestamp || 0

    if (data?.indexedDB) {
        for (const [key, value] of Object.entries(data.indexedDB) as [string, any][]) {
            if (key.startsWith('mona_account_artifacts_') && value) {
                const positions = ['flower', 'feather', 'sand', 'cup', 'head']
                for (const pos of positions) {
                    if (Array.isArray(value[pos])) artifactCount += value[pos].length
                }
            } else if (key.startsWith('mona_account_presets_') && value) {
                if (Array.isArray(value)) presetCount += value.length
                else if (typeof value === 'object') presetCount += Object.keys(value).length
            } else if (key.startsWith('mona_account_kumi_') && value) {
                if (Array.isArray(value)) kumiCount += value.length
                else if (typeof value === 'object') kumiCount += Object.keys(value).length
            } else if (key === 'mona_accounts' && value) {
                accountCount = Array.isArray(value.allAccounts) ? value.allAccounts.length : 1
            }
        }
    }

    return { artifactCount, presetCount, kumiCount, accountCount, timestamp }
}

function formatTime(ts: number): string {
    if (!ts) return '未知'
    return new Date(ts).toLocaleString('zh-CN')
}

async function handleTestWebDav() {
    if (!webdavUrl.value || !webdavUsername.value || !webdavPassword.value) {
        ElMessage.warning('请填写完整的 WebDAV 配置')
        return
    }
    webdavTesting.value = true
    try {
        const result = await testConnection(getWebDavConfig())
        if (result.ok) {
            ElMessage.success(result.message)
        } else {
            ElMessage.error(result.message)
        }
    } catch (e) {
        ElMessage.error('连接失败: ' + String(e))
    } finally {
        webdavTesting.value = false
    }
}

function handleSaveWebDavConfig() {
    persistWebDavConfig(getWebDavConfig())
    ElMessage.success('WebDAV 配置已保存')
}

async function handleWebDavBackup() {
    const config = getWebDavConfig()
    if (!config.url || !config.username || !config.password) {
        ElMessage.warning('请先填写并保存 WebDAV 配置')
        return
    }
    if (webdavSyncing.value) return
    webdavBacking.value = true
    try {
        // 统计本地数据
        const local = await collectLocalSummary()

        // 安全检查：本地圣遗物为空时阻止覆盖
        if (local.artifactCount === 0) {
            try {
                await ElMessageBox.confirm(
                    `本地圣遗物数量为 0，可能是数据被清空。\n确认要将空数据备份到云端吗？`,
                    '备份安全警告',
                    { confirmButtonText: '确认备份', cancelButtonText: '取消', type: 'warning' }
                )
            } catch {
                webdavBacking.value = false
                return
            }
        }

        // 检查云端是否已有备份，对比数据
        let remoteData: any = null
        try {
            const remoteInfo = await getRemoteInfo(config)
            if (remoteInfo.exists) {
                remoteData = await downloadBackup(config)
            }
        } catch (e) {
            const errMsg = String(e)
            if (errMsg.includes('401') || errMsg.includes('403')) {
                ElMessage.error('WebDAV 认证失败，请检查用户名和密码')
                webdavBacking.value = false
                return
            }
            // 其他错误（网络超时等）继续执行备份
        }

        if (remoteData?.indexedDB) {
            const remote = summarizeRemoteData(remoteData)
            const lines = [
                `<b>数据对比（本地 → 云端）：</b>`,
                `<br>圣遗物：${local.artifactCount} → 覆盖云端 ${remote.artifactCount}`,
                `<br>预设：${local.presetCount} → 覆盖云端 ${remote.presetCount}`,
                `<br>套装：${local.kumiCount} → 覆盖云端 ${remote.kumiCount}`,
                `<br>账户数：${local.accountCount} → 覆盖云端 ${remote.accountCount}`,
                `<br><br>云端备份时间：${formatTime(remote.timestamp)}`,
            ]
            // 如果本地数据明显少于云端，追加警告
            if (local.artifactCount < remote.artifactCount * 0.5 && remote.artifactCount > 0) {
                lines.push(`<br><span style="color:#E6A23C">⚠ 本地圣遗物数量远少于云端，请确认是否要覆盖</span>`)
            }
            try {
                await ElMessageBox.confirm(
                    lines.join(''),
                    '确认备份到云端',
                    { dangerouslyUseHTMLString: true, confirmButtonText: '确认备份', cancelButtonText: '取消', type: 'info' }
                )
            } catch {
                webdavBacking.value = false
                return
            }
        }

        const loading = ElLoading.service({ lock: true, text: '正在备份到云端...', background: 'rgba(0,0,0,0.7)' })
        try {
        // 加入 localStorage 中的轻量设置
        const lsKeys = ['mona-lang', 'mona-theme', 'mona-custom-themes', 'mona_always_on_top', 'mona.enemyDefaults']
        const lsData: Record<string, string> = {}
        for (const k of lsKeys) {
            const v = localStorage.getItem(k)
            if (v !== null) lsData[k] = v
        }
        const payload = {
            _type: 'mona_cloud_backup',
            _version: 2,
            _timestamp: Date.now(),
            _artifactCount: local.artifactCount,
            _presetCount: local.presetCount,
            indexedDB: local.allData,
            localStorage: lsData,
        }
        await uploadBackup(config, payload)
        ElMessage.success('备份成功')
        } finally {
            loading.close()
        }
    } catch (e) {
        ElMessage.error('备份失败: ' + String(e))
    } finally {
        webdavBacking.value = false
    }
}

async function handleWebDavRestore() {
    const config = getWebDavConfig()
    if (!config.url || !config.username || !config.password) {
        ElMessage.warning('请先填写并保存 WebDAV 配置')
        return
    }
    if (webdavSyncing.value) return

    webdavRestoring.value = true
    try {
        // 先下载云端数据
        const data = await downloadBackup(config)
        if (!data) {
            ElMessage.warning('云端没有备份数据')
            webdavRestoring.value = false
            return
        }
        if (data._type !== 'mona_cloud_backup') {
            ElMessage.error('备份文件格式不正确')
            webdavRestoring.value = false
            return
        }

        // 统计本地 + 云端数据做对比
        const local = await collectLocalSummary()
        const remote = summarizeRemoteData(data)

        const lines = [
            `<b>数据对比（云端 → 本地）：</b>`,
            `<br>圣遗物：${remote.artifactCount} → 覆盖本地 ${local.artifactCount}`,
            `<br>预设：${remote.presetCount} → 覆盖本地 ${local.presetCount}`,
            `<br>套装：${remote.kumiCount} → 覆盖本地 ${local.kumiCount}`,
            `<br>账户数：${remote.accountCount} → 覆盖本地 ${local.accountCount}`,
            `<br><br>云端备份时间：${formatTime(remote.timestamp)}`,
            `<br><br>恢复将覆盖本地所有数据，确认继续？`,
        ]

        try {
            await ElMessageBox.confirm(
                lines.join(''),
                '从云端恢复',
                { dangerouslyUseHTMLString: true, confirmButtonText: '确认恢复', cancelButtonText: '取消', type: 'warning' }
            )
        } catch {
            webdavRestoring.value = false
            return
        }

        const loading = ElLoading.service({ lock: true, text: '正在从云端恢复...', background: 'rgba(0,0,0,0.7)' })
        try {
        // 恢复 IndexedDB — 直接覆盖写入，删除多余旧 key
        if (data.indexedDB) {
            const newKeys = new Set(Object.keys(data.indexedDB))
            // 获取当前所有 key
            const oldKeys = await localforage.keys()
            // 写入所有新数据（覆盖同名 key）
            for (const [key, value] of Object.entries(data.indexedDB)) {
                await localforage.setItem(key, value)
            }
            // 删除不在新数据中的旧 key
            for (const oldKey of oldKeys) {
                if (!newKeys.has(oldKey)) {
                    await localforage.removeItem(oldKey)
                }
            }
        }
        // 恢复 localStorage
        if (data.localStorage) {
            for (const [key, value] of Object.entries(data.localStorage)) {
                localStorage.setItem(key, value as string)
            }
        }
        ElMessage.success('恢复成功，应用即将重启')
        await restartApp(1500)
        } finally {
            loading.close()
        }
    } catch (e) {
        const errMsg = String(e)
        if (errMsg.includes('401') || errMsg.includes('403') || errMsg.includes('认证失败')) {
            ElMessage.error('WebDAV 认证失败，请检查用户名和密码')
        } else if (errMsg.includes('写入') || errMsg.includes('setItem') || errMsg.includes('QuotaExceeded')) {
            ElMessage.error('恢复过程中写入失败，本地数据可能不完整。请重新从云端恢复。')
        } else {
            ElMessage.error('恢复失败: ' + errMsg)
        }
    } finally {
        webdavRestoring.value = false
    }
}

// ========== 手动导出 / 导入 ===========

async function handleExportData() {
    const loading = ElLoading.service({ lock: true, text: '正在导出数据...', background: 'rgba(0,0,0,0.7)' })
    try {
        const local = await collectLocalSummary()
        const lsKeys = ['mona-lang', 'mona-theme', 'mona-custom-themes', 'mona_always_on_top', 'mona.enemyDefaults']
        const lsData: Record<string, string> = {}
        for (const k of lsKeys) {
            const v = localStorage.getItem(k)
            if (v !== null) lsData[k] = v
        }
        const payload = {
            _type: 'mona_cloud_backup',
            _version: 2,
            _timestamp: Date.now(),
            _artifactCount: local.artifactCount,
            _presetCount: local.presetCount,
            indexedDB: local.allData,
            localStorage: lsData,
        }
        const json = JSON.stringify(payload)

        if (isTauri) {
            // Tauri: use native save dialog
            const { save } = await import('@tauri-apps/api/dialog')
            const { writeTextFile } = await import('@tauri-apps/api/fs')
            const filePath = await save({
                defaultPath: `mona_backup_${new Date().toISOString().slice(0, 10)}.json`,
                filters: [{ name: 'JSON', extensions: ['json'] }],
            })
            if (filePath) {
                await writeTextFile(filePath, json)
                loading.close()
                ElMessage.success('导出成功')
            } else {
                loading.close()
            }
        } else {
            // Web: download via Blob
            const blob = new Blob([json], { type: 'application/json' })
            const url = URL.createObjectURL(blob)
            const a = document.createElement('a')
            a.href = url
            a.download = `mona_backup_${new Date().toISOString().slice(0, 10)}.json`
            a.click()
            URL.revokeObjectURL(url)
            loading.close()
            ElMessage.success('导出成功')
        }
    } catch (e) {
        loading.close()
        ElMessage.error('导出失败: ' + String(e))
    }
}

async function handleImportData() {
    let text: string

    if (isTauri) {
        const { open } = await import('@tauri-apps/api/dialog')
        const { readTextFile } = await import('@tauri-apps/api/fs')
        const filePath = await open({
            filters: [{ name: 'JSON', extensions: ['json'] }],
            multiple: false,
        })
        if (!filePath || Array.isArray(filePath)) return
        text = await readTextFile(filePath)
    } else {
        // Web: file picker via input
        const file = await new Promise<File | null>((resolve) => {
            const input = document.createElement('input')
            input.type = 'file'
            input.accept = '.json'
            input.onchange = () => resolve(input.files?.[0] ?? null)
            input.click()
        })
        if (!file) return
        text = await file.text()
    }

    const loading = ElLoading.service({ lock: true, text: '正在读取文件...', background: 'rgba(0,0,0,0.7)' })
    try {
        const data = JSON.parse(text)
        if (data._type !== 'mona_cloud_backup') {
            loading.close()
            ElMessage.error('文件格式不正确，请选择由本工具导出的备份文件')
            return
        }

        loading.close()

        // 统计对比
        const local = await collectLocalSummary()
        const remote = summarizeRemoteData(data)

        const lines = [
            `<b>文件数据 → 本地数据：</b>`,
            `<br>圣遗物：${remote.artifactCount} → 覆盖本地 ${local.artifactCount}`,
            `<br>预设：${remote.presetCount} → 覆盖本地 ${local.presetCount}`,
            `<br>套装：${remote.kumiCount} → 覆盖本地 ${local.kumiCount}`,
            `<br>账户数：${remote.accountCount} → 覆盖本地 ${local.accountCount}`,
            `<br><br>文件备份时间：${formatTime(remote.timestamp)}`,
            `<br><br>导入将覆盖本地所有数据，确认继续？`,
        ]

        try {
            await ElMessageBox.confirm(
                lines.join(''),
                '导入数据',
                { dangerouslyUseHTMLString: true, confirmButtonText: '确认导入', cancelButtonText: '取消', type: 'warning' }
            )
        } catch {
            return
        }

        const loading2 = ElLoading.service({ lock: true, text: '正在导入数据...', background: 'rgba(0,0,0,0.7)' })
        try {
        if (data.indexedDB) {
            const newKeys = new Set(Object.keys(data.indexedDB))
            const oldKeys = await localforage.keys()
            for (const [key, value] of Object.entries(data.indexedDB)) {
                await localforage.setItem(key, value)
            }
            for (const oldKey of oldKeys) {
                if (!newKeys.has(oldKey)) {
                    await localforage.removeItem(oldKey)
                }
            }
        }
        if (data.localStorage) {
            for (const [key, value] of Object.entries(data.localStorage)) {
                localStorage.setItem(key, value as string)
            }
        }
        ElMessage.success('导入成功，应用即将重启')
        await restartApp(1500)
        } finally {
            loading2.close()
        }
    } catch (e) {
        loading.close()
        const errMsg = String(e)
        if (errMsg.includes('写入') || errMsg.includes('setItem') || errMsg.includes('QuotaExceeded')) {
            ElMessage.error('导入过程中写入失败，本地数据可能不完整。请重新导入备份文件。')
        } else {
            ElMessage.error('导入失败: ' + errMsg)
        }
    }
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
