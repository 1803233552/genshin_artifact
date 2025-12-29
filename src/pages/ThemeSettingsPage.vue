<template>
  <div class="theme-settings-page">
    <div class="page-header">
      <h2>{{ t('theme', 'title') }}</h2>
      <p class="page-description">{{ t('theme', 'description') }}</p>
      
      <!-- 测试按钮 -->
      <!-- <div class="test-buttons" style="margin: 20px 0;">
        <el-button @click="testDarkTheme" type="primary">测试暗黑主题</el-button>
        <el-button @click="testDefaultTheme">测试默认主题</el-button>
        <el-button @click="forceApplyTheme" type="success">强制应用当前主题</el-button>
        <el-button @click="checkMainStyles" type="info">检查.main类样式</el-button>
        <el-button @click="testLoading" type="warning">测试加载页面</el-button>
      </div> -->
    </div>
    
    <theme-selector />
  </div>
</template>

<script setup lang="ts">
import ThemeSelector from '@/components/ThemeSelector.vue'
import { useI18n } from "@/i18n/i18n"
import { useThemeStore } from '@/store/pinia/theme'
import { ElLoading } from 'element-plus'

const { t } = useI18n()
const themeStore = useThemeStore()

// 测试函数
function testDarkTheme() {
  themeStore.setTheme('dark')
  setTimeout(() => {
    themeStore.applyTheme()
    // 强制应用到所有页面元素
    forceApplyToAllElements()
    console.log('Applied dark theme')
  }, 100)
}

function testDefaultTheme() {
  themeStore.setTheme('default')
  setTimeout(() => {
    themeStore.applyTheme()
    // 强制应用到所有页面元素
    forceApplyToAllElements()
    console.log('Applied default theme')
  }, 100)
}

function forceApplyTheme() {
  themeStore.applyTheme()
  forceApplyToAllElements()
  console.log('Force applied current theme:', themeStore.currentTheme.name)
}

function forceApplyToAllElements() {
  const theme = themeStore.currentTheme
  
  // 强制应用到主要容器
  const mainElements = document.querySelectorAll('.main, .main-view, .page-root')
  mainElements.forEach(el => {
    if (el instanceof HTMLElement) {
      el.style.setProperty('background-color', theme.backgroundColor, 'important')
      el.style.setProperty('color', theme.textColor, 'important')
    }
  })
  
  // 强制应用到所有卡片
  const cardElements = document.querySelectorAll('.el-card, .theme-card')
  cardElements.forEach(el => {
    if (el instanceof HTMLElement) {
      el.style.setProperty('background-color', theme.cardBackground, 'important')
      el.style.setProperty('color', theme.textColor, 'important')
      el.style.setProperty('border-color', theme.borderColor, 'important')
    }
  })
}

function checkMainStyles() {
  const mainElement = document.querySelector('.main')
  if (mainElement) {
    const computedStyles = window.getComputedStyle(mainElement)
    const backgroundColor = computedStyles.backgroundColor
    const color = computedStyles.color
    
    console.log('=== .main 类样式检查 ===')
    console.log('元素:', mainElement)
    console.log('背景色:', backgroundColor)
    console.log('文字色:', color)
    console.log('当前主题:', themeStore.currentTheme.name)
    console.log('期望背景色:', themeStore.currentTheme.backgroundColor)
    console.log('期望文字色:', themeStore.currentTheme.textColor)
    
    // 检查CSS变量
    const root = document.documentElement
    const themeBackgroundColor = root.style.getPropertyValue('--theme-background-color')
    const themeTextColor = root.style.getPropertyValue('--theme-text-color')
    
    console.log('CSS变量 --theme-background-color:', themeBackgroundColor)
    console.log('CSS变量 --theme-text-color:', themeTextColor)
    
    // 检查类名
    console.log('元素类名:', mainElement.className)
    console.log('===========================')
  } else {
    console.log('未找到 .main 元素')
  }
}

function testLoading() {
  const loading = ElLoading.service({
    text: t('misc', 'monaLoading'),
    lock: true,
    fullscreen: true
  })
  
  setTimeout(() => {
    loading.close()
  }, 3000)
}
</script>

<style scoped lang="scss">
.theme-settings-page {
  max-width: 1200px;
  margin: 0 auto;
  padding: 20px;
}

.page-header {
  text-align: center;
  margin-bottom: 30px;
  
  h2 {
    color: var(--theme-primary-color, #409EFF);
    margin-bottom: 10px;
  }
  
  .page-description {
    color: var(--theme-text-color, #606266);
    opacity: 0.8;
  }
}
</style>
