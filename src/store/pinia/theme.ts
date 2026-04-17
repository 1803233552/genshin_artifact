import { defineStore } from 'pinia'
import { ref, computed } from 'vue'

export interface ThemeConfig {
  id: string
  name: string
  primaryColor: string
  backgroundColor: string
  textColor: string
  cardBackground: string
  borderColor: string
  backgroundImage?: string   // 自定义背景图片 (base64 data URL 或普通 URL)
  backgroundOpacity?: number // 背景图片不透明度 0~1
}

const defaultThemes: ThemeConfig[] = [
  {
    id: 'default',
    name: '默认主题',
    primaryColor: '#409EFF',
    backgroundColor: '#f5f7fa',
    textColor: '#606266',
    cardBackground: '#ffffff',
    borderColor: '#EBEEF5'
  },
  {
    id: 'dark',
    name: '暗黑主题',
    primaryColor: '#409EFF',
    backgroundColor: '#1d1e1f',
    textColor: '#e4e7ed',
    cardBackground: '#2c2c2c',
    borderColor: '#4c4d4f'
  },
  {
    id: 'genshin',
    name: '原神主题',
    primaryColor: '#00d4ff',
    backgroundColor: '#141627',
    textColor: '#f0f6fc',
    cardBackground: 'rgba(255, 255, 255, 0.1)',
    borderColor: 'rgba(255, 255, 255, 0.2)'
  },
  {
    id: 'mondstadt',
    name: '蒙德主题',
    primaryColor: '#61c23c',
    backgroundColor: '#e8f5e8',
    textColor: '#2c3e3c',
    cardBackground: 'rgba(255, 255, 255, 0.9)',
    borderColor: 'rgba(97, 194, 60, 0.3)'
  },
  {
    id: 'liyue',
    name: '璃月主题',
    primaryColor: '#f4a247',
    backgroundColor: '#fdf6e3',
    textColor: '#5d4e37',
    cardBackground: 'rgba(255, 255, 255, 0.9)',
    borderColor: 'rgba(244, 162, 71, 0.3)'
  },
  {
    id: 'inazuma',
    name: '稻妻主题',
    primaryColor: '#8b5cf6',
    backgroundColor: '#f3e8ff',
    textColor: '#4c1d95',
    cardBackground: 'rgba(255, 255, 255, 0.9)',
    borderColor: 'rgba(139, 92, 246, 0.3)'
  },
  {
    id: 'sumeru',
    name: '须弥主题',
    primaryColor: '#16a34a',
    backgroundColor: '#f0fdf4',
    textColor: '#14532d',
    cardBackground: 'rgba(255, 255, 255, 0.9)',
    borderColor: 'rgba(34, 197, 94, 0.3)'
  },
  {
    id: 'fontaine',
    name: '枫丹主题',
    primaryColor: '#0ea5e9',
    backgroundColor: '#f0f9ff',
    textColor: '#0c4a6e',
    cardBackground: 'rgba(255, 255, 255, 0.9)',
    borderColor: 'rgba(14, 165, 233, 0.3)'
  },
  {
    id: 'natlan',
    name: '纳塔主题',
    primaryColor: '#dc2626',
    backgroundColor: '#fef2f2',
    textColor: '#7f1d1d',
    cardBackground: 'rgba(255, 255, 255, 0.9)',
    borderColor: 'rgba(220, 38, 38, 0.3)'
  },
  {
    id: 'zhongli',
    name: '钟离主题',
    primaryColor: '#d97706',
    backgroundColor: '#451a03',
    textColor: '#fbbf24',
    cardBackground: 'rgba(217, 119, 6, 0.1)',
    borderColor: 'rgba(217, 119, 6, 0.3)'
  },
  {
    id: 'venti',
    name: '温迪主题',
    primaryColor: '#10b981',
    backgroundColor: '#ecfdf5',
    textColor: '#064e3b',
    cardBackground: 'rgba(255, 255, 255, 0.9)',
    borderColor: 'rgba(16, 185, 129, 0.3)'
  },
  {
    id: 'raiden',
    name: '雷电将军主题',
    primaryColor: '#7c3aed',
    backgroundColor: '#1e1b4b',
    textColor: '#c4b5fd',
    cardBackground: 'rgba(124, 58, 237, 0.1)',
    borderColor: 'rgba(124, 58, 237, 0.3)'
  },
  {
    id: 'nahida',
    name: '纳西妲主题',
    primaryColor: '#84cc16',
    backgroundColor: '#f7fee7',
    textColor: '#365314',
    cardBackground: 'rgba(255, 255, 255, 0.9)',
    borderColor: 'rgba(132, 204, 22, 0.3)'
  },
  {
    id: 'furina',
    name: '芙宁娜主题',
    primaryColor: '#06b6d4',
    backgroundColor: '#cffafe',
    textColor: '#164e63',
    cardBackground: 'rgba(255, 255, 255, 0.9)',
    borderColor: 'rgba(6, 182, 212, 0.3)'
  },
  {
    id: 'hutao',
    name: '胡桃主题',
    primaryColor: '#ef4444',
    backgroundColor: '#1f1f1f',
    textColor: '#fca5a5',
    cardBackground: 'rgba(239, 68, 68, 0.1)',
    borderColor: 'rgba(239, 68, 68, 0.3)'
  },
  {
    id: 'ganyu',
    name: '甘雨主题',
    primaryColor: '#3b82f6',
    backgroundColor: '#eff6ff',
    textColor: '#1e3a8a',
    cardBackground: 'rgba(255, 255, 255, 0.9)',
    borderColor: 'rgba(59, 130, 246, 0.3)'
  },
  {
    id: 'xiao',
    name: '魈主题',
    primaryColor: '#0d9488',
    backgroundColor: '#042f2e',
    textColor: '#5eead4',
    cardBackground: 'rgba(13, 148, 136, 0.1)',
    borderColor: 'rgba(13, 148, 136, 0.3)'
  },
  {
    id: 'ayaka',
    name: '神里绫华主题',
    primaryColor: '#8b5cf6',
    backgroundColor: '#faf5ff',
    textColor: '#581c87',
    cardBackground: 'rgba(255, 255, 255, 0.9)',
    borderColor: 'rgba(139, 92, 246, 0.3)'
  },
  {
    id: 'kazuha',
    name: '枫原万叶主题',
    primaryColor: '#f59e0b',
    backgroundColor: '#fffbeb',
    textColor: '#78350f',
    cardBackground: 'rgba(255, 255, 255, 0.9)',
    borderColor: 'rgba(245, 158, 11, 0.3)'
  },
  {
    id: 'albedo',
    name: '阿贝多主题',
    primaryColor: '#06b6d4',
    backgroundColor: '#f0fdfa',
    textColor: '#134e4a',
    cardBackground: 'rgba(255, 255, 255, 0.9)',
    borderColor: 'rgba(6, 182, 212, 0.3)'
  },
  {
    id: 'childe',
    name: '达达利亚主题',
    primaryColor: '#2563eb',
    backgroundColor: '#1e3a8a',
    textColor: '#93c5fd',
    cardBackground: 'rgba(37, 99, 235, 0.1)',
    borderColor: 'rgba(37, 99, 235, 0.3)'
  }
]

export const useThemeStore = defineStore('theme', () => {
  const currentThemeId = ref(localStorage.getItem('mona-theme') || 'default')
  const customThemes = ref<ThemeConfig[]>(JSON.parse(localStorage.getItem('mona-custom-themes') || '[]'))
  const defaultThemesRef = ref(defaultThemes)

  // === 背景图片 ===
  const backgroundImage = ref(localStorage.getItem('mona-bg-image') || '')
  const backgroundOpacity = ref(parseFloat(localStorage.getItem('mona-bg-opacity') || '0.35'))
  const glassBlur = ref(parseFloat(localStorage.getItem('mona-glass-blur') || '18'))
  
  const allThemes = computed(() => [...defaultThemesRef.value, ...customThemes.value])
  
  const currentTheme = computed(() => {
    return allThemes.value.find(theme => theme.id === currentThemeId.value) || defaultThemesRef.value[0]
  })

  const isDarkTheme = computed(() => {
    const bg = currentTheme.value.backgroundColor
    // Parse hex color and check luminance
    const m = bg.match(/^#([0-9a-f]{2})([0-9a-f]{2})([0-9a-f]{2})/i)
    if (!m) return false
    const r = parseInt(m[1], 16), g = parseInt(m[2], 16), b = parseInt(m[3], 16)
    return (r * 299 + g * 587 + b * 114) / 1000 < 128
  })
  
  const cssVariables = computed(() => {
    const theme = currentTheme.value
    return {
      '--theme-primary-color': theme.primaryColor,
      '--theme-background-color': theme.backgroundColor,
      '--theme-text-color': theme.textColor,
      '--theme-card-background': theme.cardBackground,
      '--theme-border-color': theme.borderColor
    }
  })
  
  function setTheme(themeId: string) {
    if (allThemes.value.find(theme => theme.id === themeId)) {
      currentThemeId.value = themeId
      localStorage.setItem('mona-theme', themeId)
      applyTheme()
    }
  }
  
  function addCustomTheme(theme: ThemeConfig) {
    customThemes.value.push(theme)
    localStorage.setItem('mona-custom-themes', JSON.stringify(customThemes.value))
  }
  
  function updateCustomTheme(themeId: string, updates: Partial<ThemeConfig>) {
    const index = customThemes.value.findIndex(theme => theme.id === themeId)
    if (index !== -1) {
      customThemes.value[index] = { ...customThemes.value[index], ...updates }
      localStorage.setItem('mona-custom-themes', JSON.stringify(customThemes.value))
      if (currentThemeId.value === themeId) {
        applyTheme()
      }
    }
  }
  
  function deleteCustomTheme(themeId: string) {
    const index = customThemes.value.findIndex(theme => theme.id === themeId)
    if (index !== -1) {
      customThemes.value.splice(index, 1)
      localStorage.setItem('mona-custom-themes', JSON.stringify(customThemes.value))
      if (currentThemeId.value === themeId) {
        setTheme('default')
      }
    }
  }

  /** 设置背景图片 (接受 data URL 或普通 URL) */
  function setBackgroundImage(dataUrl: string) {
    backgroundImage.value = dataUrl
    localStorage.setItem('mona-bg-image', dataUrl)
    applyTheme()
  }

  /** 清除背景图片 */
  function clearBackgroundImage() {
    backgroundImage.value = ''
    localStorage.removeItem('mona-bg-image')
    applyTheme()
  }

  /** 设置背景图片不透明度 (0~1)，完整持久化 */
  function setBackgroundOpacity(val: number) {
    backgroundOpacity.value = Math.max(0, Math.min(1, val))
    localStorage.setItem('mona-bg-opacity', String(backgroundOpacity.value))
    applyTheme()
  }

  /** 拖动时仅更新背景不透明度 CSS 变量（轻量） */
  function previewBackgroundOpacity(val: number) {
    backgroundOpacity.value = Math.max(0, Math.min(1, val))
    document.documentElement.style.setProperty('--theme-background-opacity', String(backgroundOpacity.value))
  }

  /** 设置毛玻璃模糊度 (0~50 px)，完整持久化 */
  function setGlassBlur(val: number) {
    glassBlur.value = Math.max(0, Math.min(50, val))
    localStorage.setItem('mona-glass-blur', String(glassBlur.value))
    applyTheme()
  }

  /** 拖动时仅更新毛玻璃模糊度 CSS 变量（轻量） */
  function previewGlassBlur(val: number) {
    glassBlur.value = Math.max(0, Math.min(50, val))
    document.documentElement.style.setProperty('--theme-glass-blur', `${glassBlur.value}px`)
  }
  
  function applyTheme() {
    const theme = currentTheme.value
    const root = document.documentElement
    
    // 应用CSS变量
    Object.entries(cssVariables.value).forEach(([key, value]) => {
      root.style.setProperty(key, value)
    })
    
    // 强制应用背景颜色
    document.body.style.setProperty('background-color', theme.backgroundColor, 'important')
    
    // 强制更新文字颜色
    document.body.style.setProperty('color', theme.textColor, 'important')

    // 应用背景图片（通过 CSS 变量，由 global.scss 的 #app::after 渲染）
    const appEl = document.getElementById('app')
    if (backgroundImage.value) {
      root.style.setProperty('--theme-background-image', `url(${backgroundImage.value})`)
      root.style.setProperty('--theme-background-opacity', String(backgroundOpacity.value))
      root.style.setProperty('--theme-glass-blur', `${glassBlur.value}px`)
      appEl?.classList.add('has-bg-image')
    } else {
      root.style.setProperty('--theme-background-image', 'none')
      root.style.setProperty('--theme-background-opacity', '0')
      root.style.setProperty('--theme-glass-blur', '0px')
      appEl?.classList.remove('has-bg-image')
    }

    // 覆盖 Element Plus CSS 变量，使 Teleport 组件（对话框、下拉框等）也跟随主题
    root.style.setProperty('--el-text-color-primary', theme.textColor)
    root.style.setProperty('--el-text-color-regular', theme.textColor)
    root.style.setProperty('--el-border-color', theme.borderColor)
    root.style.setProperty('--el-border-color-light', theme.borderColor)
    root.style.setProperty('--el-bg-color-overlay', theme.backgroundColor)
    root.style.setProperty('--el-fill-color-light', 'transparent')
    root.style.setProperty('--el-fill-color-blank', theme.cardBackground)
  }
  
  // Initialize theme on store creation
  if (typeof window !== 'undefined') {
    // 延迟应用主题，确保DOM已加载
    setTimeout(() => {
      applyTheme()
    }, 50)
  }
  
  return {
    currentThemeId,
    currentTheme,
    allThemes,
    defaultThemes: defaultThemesRef,
    customThemes,
    cssVariables,
    isDarkTheme,
    backgroundImage,
    backgroundOpacity,
    glassBlur,
    setTheme,
    addCustomTheme,
    updateCustomTheme,
    deleteCustomTheme,
    setBackgroundImage,
    clearBackgroundImage,
    setBackgroundOpacity,
    previewBackgroundOpacity,
    setGlassBlur,
    previewGlassBlur,
    applyTheme
  }
})
