<template>
  <div class="theme-selector">
    <el-card class="theme-card">
      <template #header>
        <div class="card-header">
          <span>{{ t('theme', 'title') }}</span>
        </div>
      </template>
      
      <!-- 预设主题选择 -->
      <div class="theme-section">
        <h4>{{ t('theme', 'presets') }}</h4>
        <div class="theme-grid">
          <div
            v-for="theme in defaultThemes"
            :key="theme.id"
            class="theme-item"
            :class="{ active: currentThemeId === theme.id }"
            @click="setTheme(theme.id)"
          >
            <div
              class="theme-preview"
              :style="{
                background: theme.backgroundColor,
                color: theme.textColor,
                border: `2px solid ${theme.primaryColor}`
              }"
            >
              <div class="preview-content">
                <div class="preview-header" :style="{ background: theme.primaryColor }"></div>
                <div class="preview-card" :style="{ background: theme.cardBackground }"></div>
              </div>
            </div>
            <span class="theme-name">{{ theme.name }}</span>
          </div>
        </div>
      </div>
      
      <!-- 自定义主题 -->
      <div class="theme-section">
        <div class="section-header">
          <h4>{{ t('theme', 'custom') }}</h4>
          <el-button type="primary" size="small" @click="createNewTheme">
            <el-icon><IconPlus /></el-icon>
            {{ t('theme', 'create') }}
          </el-button>
        </div>
        
        <div class="theme-grid" v-if="customThemes.length > 0">
          <div
            v-for="theme in customThemes"
            :key="theme.id"
            class="theme-item"
            :class="{ active: currentThemeId === theme.id }"
          >
            <div
              class="theme-preview"
              :style="{
                background: theme.backgroundColor,
                color: theme.textColor,
                border: `2px solid ${theme.primaryColor}`
              }"
              @click="setTheme(theme.id)"
            >
              <div class="preview-content">
                <div class="preview-header" :style="{ background: theme.primaryColor }"></div>
                <div class="preview-card" :style="{ background: theme.cardBackground }"></div>
              </div>
            </div>
            <div class="theme-actions">
              <span class="theme-name">{{ theme.name }}</span>
              <div class="action-buttons">
                <el-button size="small" @click="editTheme(theme)">{{ t('theme', 'edit') }}</el-button>
                <el-button size="small" type="danger" @click="deleteTheme(theme.id)">{{ t('theme', 'delete') }}</el-button>
              </div>
            </div>
          </div>
        </div>
        
        <el-empty v-else :description="t('theme', 'noCustom')" />
      </div>

      <!-- 自定义背景图片 -->
      <div class="theme-section">
        <h4>{{ t('theme', 'backgroundImage') }}</h4>

        <!-- 当前背景预览 -->
        <div v-if="backgroundImage" class="image-upload-container">
          <div class="image-preview">
            <img :src="backgroundImage" alt="背景预览" />
            <div class="preview-actions">
              <el-button size="small" @click="pickImage">{{ t('theme', 'changeBg') || '更换图片' }}</el-button>
              <el-button size="small" type="danger" @click="clearBg">{{ t('theme', 'removeBg') || '移除背景' }}</el-button>
            </div>
          </div>
        </div>

        <!-- 上传区域 -->
        <div v-else class="image-upload-container">
          <div class="upload-area" @click="pickImage">
            <el-icon class="upload-icon"><IconPlus /></el-icon>
            <div class="upload-text">
              <p>{{ t('theme', 'uploadHint') || '点击选择背景图片' }}</p>
              <p class="upload-hint">{{ t('theme', 'uploadLimit') || '支持 JPG / PNG，建议不超过 2MB' }}</p>
            </div>
          </div>
        </div>

        <!-- 不透明度调节 -->
        <div v-if="backgroundImage" style="margin-top: 15px;">
          <span style="font-size: 13px; color: var(--theme-text-color, #606266);">
            {{ t('theme', 'bgOpacity') || '背景不透明度' }}: {{ Math.round(backgroundOpacity * 100) }}%
          </span>
          <el-slider
            :model-value="backgroundOpacity * 100"
            :min="5"
            :max="100"
            :step="5"
            @input="(v: number) => themeStore.previewBackgroundOpacity(v / 100)"
            @change="(v: number) => themeStore.setBackgroundOpacity(v / 100)"
          />
        </div>

        <!-- 毛玻璃模糊度调节 -->
        <div v-if="backgroundImage" style="margin-top: 15px;">
          <span style="font-size: 13px; color: var(--theme-text-color, #606266);">
            {{ t('theme', 'glassBlur') || '毛玻璃模糊度' }}: {{ Math.round(glassBlur) }}px
          </span>
          <el-slider
            :model-value="glassBlur"
            :min="0"
            :max="50"
            :step="1"
            @input="(v: number) => themeStore.previewGlassBlur(v)"
            @change="(v: number) => themeStore.setGlassBlur(v)"
          />
        </div>

        <!-- 恢复默认值 -->
        <div v-if="backgroundImage" style="margin-top: 10px; text-align: right;">
          <el-button size="small" text @click="resetBgDefaults">
            {{ t('theme', 'resetDefaults') || '恢复默认' }}
          </el-button>
        </div>

        <!-- 隐藏的文件选择器 -->
        <input
          ref="fileInputRef"
          type="file"
          accept="image/jpeg,image/png,image/webp"
          style="display: none;"
          @change="onFileChange"
        />
      </div>
    </el-card>
    
    <!-- 自定义主题创建/编辑对话框 -->
    <el-dialog
      v-model="showCustomDialog"
      :title="editingTheme ? t('theme', 'editTitle') : t('theme', 'createTitle')"
      width="600px"
      append-to-body
      modal-class="content-area-dialog"
    >
      <el-form :model="themeForm" label-width="120px">
        <el-form-item :label="t('theme', 'name')">
          <el-input v-model="themeForm.name" />
        </el-form-item>
        
        <el-form-item :label="t('theme', 'primaryColor')">
          <div style="display: flex; align-items: center; gap: 10px;">
            <el-color-picker v-model="themeForm.primaryColor" />
            <el-input v-model="themeForm.primaryColor" placeholder="#RRGGBB" style="width: 120px;" />
          </div>
        </el-form-item>
        
        <el-form-item :label="t('theme', 'backgroundColor')">
          <div style="display: flex; align-items: center; gap: 10px;">
            <el-color-picker v-model="themeForm.backgroundColor" />
            <el-input v-model="themeForm.backgroundColor" placeholder="#RRGGBB" style="width: 120px;" />
          </div>
        </el-form-item>
        
        <el-form-item :label="t('theme', 'textColor')">
          <div style="display: flex; align-items: center; gap: 10px;">
            <el-color-picker v-model="themeForm.textColor" />
            <el-input v-model="themeForm.textColor" placeholder="#RRGGBB" style="width: 120px;" />
          </div>
        </el-form-item>
        
        <el-form-item :label="t('theme', 'cardBackground')">
          <div style="display: flex; align-items: center; gap: 10px;">
            <el-color-picker v-model="themeForm.cardBackground" />
            <el-input v-model="themeForm.cardBackground" placeholder="#RRGGBB" style="width: 120px;" />
          </div>
        </el-form-item>
        
        <el-form-item :label="t('theme', 'borderColor')">
          <div style="display: flex; align-items: center; gap: 10px;">
            <el-color-picker v-model="themeForm.borderColor" />
            <el-input v-model="themeForm.borderColor" placeholder="#RRGGBB" style="width: 120px;" />
          </div>
        </el-form-item>
      </el-form>
      
      <template #footer>
        <span class="dialog-footer">
          <el-button @click="closeDialog">{{ t('misc', 'cancel') }}</el-button>
          <el-button type="primary" @click="saveTheme">{{ t('misc', 'confirm') }}</el-button>
        </span>
      </template>
    </el-dialog>
  </div>
</template>

<script setup lang="ts">
import { ref, reactive } from 'vue'
import { ElMessage, ElMessageBox } from 'element-plus'
import { Plus as IconPlus } from '@element-plus/icons-vue'
import { useThemeStore, type ThemeConfig } from '@/store/pinia/theme'
import { storeToRefs } from 'pinia'
import { useI18n } from "@/i18n/i18n"

const { t } = useI18n()
const themeStore = useThemeStore()
const { currentThemeId, defaultThemes, customThemes, backgroundImage, backgroundOpacity, glassBlur } = storeToRefs(themeStore)
const { setTheme: setStoreTheme, addCustomTheme, updateCustomTheme, deleteCustomTheme } = themeStore

// 包装setTheme函数
function setTheme(themeId: string) {
  setStoreTheme(themeId)
}

const showCustomDialog = ref(false)
const editingTheme = ref<ThemeConfig | null>(null)

const themeForm = reactive({
  name: '',
  primaryColor: '#409EFF',
  backgroundColor: '#f5f7fa',
  textColor: '#606266',
  cardBackground: '#ffffff',
  borderColor: '#EBEEF5'
})

function resetForm() {
  Object.assign(themeForm, {
    name: '',
    primaryColor: '#409EFF',
    backgroundColor: '#f5f7fa',
    textColor: '#606266',
    cardBackground: '#ffffff',
    borderColor: '#EBEEF5'
  })
}

function createNewTheme() {
  editingTheme.value = null
  resetForm()
  showCustomDialog.value = true
}

function editTheme(theme: ThemeConfig) {
  editingTheme.value = theme
  Object.assign(themeForm, theme)
  showCustomDialog.value = true
}

function closeDialog() {
  showCustomDialog.value = false
  editingTheme.value = null
  resetForm()
}

function saveTheme() {
  if (!themeForm.name.trim()) {
    ElMessage.error(t('theme', 'nameRequired'))
    return
  }
  
  const themeData: Omit<ThemeConfig, 'id'> & { id?: string } = {
    name: themeForm.name,
    primaryColor: themeForm.primaryColor,
    backgroundColor: themeForm.backgroundColor,
    textColor: themeForm.textColor,
    cardBackground: themeForm.cardBackground,
    borderColor: themeForm.borderColor
  }
  
  if (editingTheme.value) {
    // 编辑现有主题
    updateCustomTheme(editingTheme.value.id, themeData)
    ElMessage.success(t('theme', 'updateSuccess'))
  } else {
    // 创建新主题
    const newTheme: ThemeConfig = {
      ...themeData,
      id: 'custom_' + Date.now()
    }
    addCustomTheme(newTheme)
    ElMessage.success(t('theme', 'createSuccess'))
  }
  
  closeDialog()
}

async function deleteTheme(themeId: string) {
  try {
    await ElMessageBox.confirm(
      t('theme', 'deleteConfirm'),
      t('theme', 'warning'),
      {
        confirmButtonText: t('misc', 'confirm'),
        cancelButtonText: t('misc', 'cancel'),
        type: 'warning'
      }
    )
    
    deleteCustomTheme(themeId)
    ElMessage.success(t('theme', 'deleteSuccess'))
  } catch {
    // 用户取消删除
  }
}

// === 背景图片相关 ===
const fileInputRef = ref<HTMLInputElement | null>(null)
const MAX_IMAGE_SIZE = 2 * 1024 * 1024 // 2MB

function pickImage() {
  fileInputRef.value?.click()
}

function onFileChange(e: Event) {
  const input = e.target as HTMLInputElement
  const file = input.files?.[0]
  if (!file) return

  // 清空 input 以便同一文件可再次选择
  input.value = ''

  if (file.size > MAX_IMAGE_SIZE) {
    ElMessage.warning(t('theme', 'fileTooLarge') || '图片过大，请选择 2MB 以内的图片')
    return
  }

  const reader = new FileReader()
  reader.onload = () => {
    const dataUrl = reader.result as string
    themeStore.setBackgroundImage(dataUrl)
    ElMessage.success(t('theme', 'bgSetSuccess') || '背景图片已设置')
  }
  reader.onerror = () => {
    ElMessage.error(t('theme', 'bgSetFail') || '读取图片失败')
  }
  reader.readAsDataURL(file)
}

function clearBg() {
  themeStore.clearBackgroundImage()
  ElMessage.success(t('theme', 'bgRemoved') || '背景图片已移除')
}

function resetBgDefaults() {
  themeStore.setBackgroundOpacity(0.35)
  themeStore.setGlassBlur(0)
}
</script>

<style scoped lang="scss">
.theme-card {
  margin: 20px 0;
}

.card-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
}

.theme-section {
  margin-bottom: 30px;
  
  h4 {
    margin: 0 0 15px 0;
    color: var(--theme-text-color, #606266);
  }
}

.section-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  margin-bottom: 15px;
  
  h4 {
    margin: 0;
  }
}

.theme-grid {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(200px, 1fr));
  gap: 15px;
}

.theme-item {
  cursor: pointer;
  transition: transform 0.2s;
  
  &:hover {
    transform: translateY(-2px);
  }
  
  &.active .theme-preview {
    box-shadow: 0 4px 12px rgba(64, 158, 255, 0.3);
  }
}

.theme-preview {
  width: 100%;
  height: 120px;
  border-radius: 8px;
  overflow: hidden;
  position: relative;
  transition: all 0.3s;
  margin-bottom: 8px;
}

.preview-content {
  width: 100%;
  height: 100%;
  position: relative;
}

.preview-header {
  width: 100%;
  height: 25%;
  opacity: 0.9;
}

.preview-card {
  position: absolute;
  bottom: 10px;
  left: 10px;
  right: 10px;
  height: 40%;
  border-radius: 4px;
  opacity: 0.9;
}

.theme-name {
  display: block;
  text-align: center;
  font-size: 14px;
  color: var(--theme-text-color, #606266);
  margin-bottom: 8px;
}

.theme-actions {
  text-align: center;
}

.action-buttons {
  display: flex;
  gap: 8px;
  justify-content: center;
}

.dialog-footer {
  display: flex;
  gap: 10px;
}

.image-upload-container {
  .upload-area {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    padding: 30px;
    border: 2px dashed var(--el-border-color-lighter);
    border-radius: 8px;
    background: var(--el-fill-color-lighter);
    transition: all 0.3s;
    
    &:hover {
      border-color: var(--el-color-primary);
      background: var(--el-color-primary-light-9);
    }
  }
  
  .upload-icon {
    font-size: 48px;
    color: var(--el-text-color-placeholder);
    margin-bottom: 10px;
  }
  
  .upload-text {
    text-align: center;
    
    p {
      margin: 0;
      color: var(--el-text-color-regular);
      
      &.upload-hint {
        font-size: 12px;
        color: var(--el-text-color-placeholder);
        margin-top: 5px;
      }
    }
  }
  
  .image-preview {
    margin-top: 15px;
    
    img {
      width: 100%;
      max-height: 200px;
      object-fit: contain;
      border-radius: 8px;
      border: 1px solid var(--el-border-color);
    }
    
    .preview-actions {
      margin-top: 10px;
      text-align: center;
    }
  }
}

@media only screen and (max-width: 768px) {
  .theme-grid {
    grid-template-columns: repeat(auto-fill, minmax(150px, 1fr));
  }
  
  .theme-preview {
    height: 100px;
  }
}
</style>
