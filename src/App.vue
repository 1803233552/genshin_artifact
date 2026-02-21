<template>
    <main-page></main-page>
</template>

<script setup lang="ts">
import MainPage from "@page/MainPage"
import { useThemeStore } from '@/store/pinia/theme'
import { useTauriStore } from '@/store/pinia/tauri'
import { onMounted } from 'vue'
import { ElMessageBox, ElLoading, ElMessage } from 'element-plus'

// 初始化主题系统
const themeStore = useThemeStore()
const tauriStore = useTauriStore()

// 检查更新逻辑 (仅限桌面端)
async function checkAppUpdate() {
    if (!tauriStore.isTauri) return

    try {
        const { checkUpdate, installUpdate } = await import('@tauri-apps/api/updater')
        const { relaunch } = await import('@tauri-apps/api/process')

        const updateResult = await checkUpdate()
        if (updateResult.shouldUpdate) {
            const manifest = updateResult.manifest;
            const newVersion = manifest?.version;

            // 检查用户是否点击过“跳过此版本”
            const skippedVersion = localStorage.getItem('mona_skipped_version')
            if (skippedVersion === newVersion) {
                console.log(`用户已跳过版本 ${newVersion}`)
                return
            }

            const body = (manifest?.body || '无更新说明').replace(/\n/g, '<br>')
            const message = `发现新版本 V${newVersion}，是否立即更新？<br><br><b>更新内容：</b><br>${body}`

            ElMessageBox.confirm(
                message,
                '软件更新',
                {
                    dangerouslyUseHTMLString: true,
                    confirmButtonText: '立即下载并安装',
                    cancelButtonText: '跳过此版本',
                    type: 'info',
                    closeOnClickModal: false,
                    distinguishCancelAndClose: true
                }
            ).then(async () => {
                const loading = ElLoading.service({
                    lock: true,
                    text: '正在下载并安装更新，请勿关闭程序...',
                    background: 'rgba(0, 0, 0, 0.7)',
                })

                try {
                    await installUpdate()
                    await relaunch()
                } catch (e) {
                    loading.close()
                    ElMessage.error(`更新失败: ${e}`)
                }
            }).catch((action) => {
                // 如果用户点击的是“跳过此版本”按钮 (cancel)
                if (action === 'cancel') {
                    if (newVersion) {
                        localStorage.setItem('mona_skipped_version', newVersion)
                        ElMessage({
                            message: `已为您跳过版本 ${newVersion} 的提醒`,
                            type: 'success',
                        })
                    }
                }
                // 如果是 'close' (点击X)，则不做任何记录，下次启动还会提醒
            })
        }
    } catch (e) {
        console.error('检查更新失败:', e)
    }
}

onMounted(() => {
    // 应用当前主题
    themeStore.applyTheme()

    // 窗口置顶
    if (tauriStore.isTauri && tauriStore.alwaysOnTop) {
        tauriStore.setAlwaysOnTop(true)
    }

    // 检查更新
    checkAppUpdate()
})
</script>

<style lang="scss">
//.el-scrollbar {
//    .el-scrollbar__bar {
//        opacity: 1!important;
//    }
//}
</style>