import { defineStore } from 'pinia'
import { ref } from 'vue'

export const useTauriStore = defineStore('tauri', () => {
    const isTauri = (window as any).__TAURI_IPC__ || (window as any).__TAURI_METADATA__
    const alwaysOnTop = ref(localStorage.getItem('mona_always_on_top') === 'true')

    async function setAlwaysOnTop(val: boolean) {
        alwaysOnTop.value = val
        localStorage.setItem('mona_always_on_top', val.toString())
        if (isTauri) {
            const { appWindow } = await import('@tauri-apps/api/window')
            await appWindow.setAlwaysOnTop(val)
        }
    }

    async function toggleAlwaysOnTop() {
        await setAlwaysOnTop(!alwaysOnTop.value)
    }

    return {
        isTauri,
        alwaysOnTop,
        setAlwaysOnTop,
        toggleAlwaysOnTop
    }
})
