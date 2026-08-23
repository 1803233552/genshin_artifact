<template>
    <div v-if="isTauri" class="title-bar">
        <div class="drag-region" data-tauri-drag-region @dblclick="handleToggleMaximize">
            <div class="logo-area" data-tauri-drag-region>
                <div class="logo-box" v-if="hasLogo">
                    <img src="@/assets/logo.png" style="width: 16px; height: 16px;" />
                </div>
                <span class="window-title" data-tauri-drag-region>{{ windowTitle }}</span>
            </div>
        </div>
        <div class="window-controls">
            <!-- Always on Top Toggle -->
            <el-tooltip :content="t('setupPage.alwaysOnTop')" placement="bottom">
                <div class="control-btn pin-btn" @click="tauriStore.toggleAlwaysOnTop" :class="{ active: alwaysOnTop }">
                    <svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 384 512"
                        :style="{ fill: 'currentColor', transform: alwaysOnTop ? 'none' : 'rotate(45deg)', opacity: alwaysOnTop ? '1' : '0.6', transition: 'all 0.2s' }">
                        <path d="M32 32C32 14.33 46.33 0 64 0h256c17.7 0 32 14.33 32 32s-14.3 32-32 32h-29.5l11.4 148.2c36.7 19.9 65.6 53.2 79.5 94.7l1 3c3.2 9.7.7 20.5-5.3 28.8c-5.2 8.4-14.8 13.3-25.1 13.3H32c-10.29 0-19.95-4.9-25.96-13.3c-6.014-8.3-7.651-19.1-4.398-28.8l1.002-3c13.826-41.5 42.776-74.8 79.496-94.7L93.54 64H64c-17.67 0-32-14.33-32-32zm192 352v96c0 17.7-14.3 32-32 32s-32-14.3-32-32v-96h64z"/>
                    </svg>
                </div>
            </el-tooltip>

            <!-- Standard Window Controls -->
            <div class="control-btn" @click="handleMinimize">
                <el-icon :size="14"><i-ep-minus /></el-icon>
            </div>
            
            <div class="control-btn" @click="handleToggleMaximize">
                <el-icon :size="14">
                    <i-ep-copy-document v-if="isMaximized" />
                    <i-ep-full-screen v-else />
                </el-icon>
            </div>

            <div class="control-btn close-btn" @click="handleClose">
                <el-icon :size="14"><i-ep-close /></el-icon>
            </div>
        </div>
    </div>
</template>

<script setup lang="ts">
import { ref, onMounted, computed, onUnmounted } from 'vue'
import { useTauriStore } from '@/store/pinia/tauri'
import { useI18n } from '@/i18n/i18n'

const tauriStore = useTauriStore()
const { t } = useI18n()

const isTauri = tauriStore.isTauri
const alwaysOnTop = computed(() => tauriStore.alwaysOnTop)
const isMaximized = ref(false)
const windowTitle = computed(() => t('webName'))
const hasLogo = ref(true)

let appWindow: any = null

onMounted(async () => {
    if (isTauri) {
        const { appWindow: tauriWindow } = await import('@tauri-apps/api/window')
        appWindow = tauriWindow
        
        isMaximized.value = await appWindow.isMaximized()

        const unlisten = await appWindow.onResized(async () => {
            isMaximized.value = await appWindow.isMaximized()
        })
        
        onUnmounted(() => {
            if (unlisten) unlisten()
        })
    }
})

const handleMinimize = () => {
    if (appWindow) appWindow.minimize()
}

const handleToggleMaximize = async () => {
    if (appWindow) {
        await appWindow.toggleMaximize()
    }
}

const handleClose = async () => {
    if (appWindow) {
        try {
            // 若当前最小化，Windows 上 outer_size 会变成仅标题栏的小尺寸（~160x28），
            // 直接 save 会污染窗口状态。这里跳过 save，让后端 CloseRequested 处理（已对最小化态做过滤）。
            const minimized = await appWindow.isMinimized().catch(() => false)
            if (!minimized) {
                const { invoke } = await import('@tauri-apps/api/tauri')
                await invoke('save_window_state')
            }
        } catch (e) {
            console.error('Failed to save window state:', e)
        }
        await appWindow.close()
    }
}
</script>

<style scoped lang="scss">
.title-bar {
    height: 36px;
    padding: 4px 0 0 4px;
    background-color: var(--theme-background-color, #f5f7fa);
    display: flex;
    align-items: stretch;
    justify-content: space-between;
    user-select: none;
    transition: background-color 0.3s;
    overflow: hidden;
    position: relative;
    border-bottom: 1px solid var(--theme-border-color, rgba(0, 0, 0, 0.05));
    z-index: 10001;

    .drag-region {
        flex: 1;
        display: flex;
        align-items: center;
        min-width: 0;
    }

    .logo-area {
        margin-left: 8px;
        display: flex;
        align-items: center;
        flex: 1;
        height: 100%;

        .logo-box {
            margin-right: 8px;
            color: var(--theme-primary-color, #409EFF);
            display: flex;
            align-items: center;
        }
    }

    .window-title {
        font-size: 11px;
        font-weight: 500;
        color: var(--theme-text-color, #606266);
        opacity: 0.8;
        cursor: default;
    }

    .window-controls {
        display: flex;
        height: 100%;

        .control-btn {
            width: 46px;
            height: 100%;
            display: flex;
            align-items: center;
            justify-content: center;
            cursor: pointer;
            transition: all 0.2s;
            color: var(--theme-text-color, #606266);
            opacity: 0.7;

            &:hover {
                background-color: rgba(0, 0, 0, 0.05);
                opacity: 1;
            }

            &.pin-btn.active {
                color: var(--theme-primary-color, #409EFF);
                opacity: 1;
                background-color: rgba(64, 158, 255, 0.1);
            }

            &.close-btn:hover {
                background-color: #e81123;
                color: white;
                opacity: 1;
            }
        }
    }
}

html.dark {
    .title-bar {
        border-bottom-color: rgba(255, 255, 255, 0.05);
    }
    
    .control-btn:hover {
        background-color: rgba(255, 255, 255, 0.1);
    }
}
</style>
