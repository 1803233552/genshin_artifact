<template>
    <main-page></main-page>
</template>

<script setup>
import MainPage from "@page/MainPage"
import { useThemeStore } from '@/store/pinia/theme'
import { onMounted } from 'vue'

// 初始化主题系统
const themeStore = useThemeStore()

onMounted(() => {
    // 应用当前主题
    themeStore.applyTheme()
})
</script>

<style lang="scss">
//.el-scrollbar {
//    .el-scrollbar__bar {
//        opacity: 1!important;
//    }
//}
</style>