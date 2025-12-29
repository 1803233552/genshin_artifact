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
        <!-- 调试信息 -->
        <!-- <div style="margin: 10px 0; padding: 10px; background: #f0f0f0; border-radius: 4px;">
          <small>调试信息: defaultThemes数量: {{ defaultThemes?.length || 0 }}</small>
        </div> -->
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
    </el-card>
    
    <!-- 自定义主题创建/编辑对话框 -->
    <el-dialog
      v-model="showCustomDialog"
      :title="editingTheme ? t('theme', 'editTitle') : t('theme', 'createTitle')"
      width="600px"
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
import { ref, reactive, nextTick, onMounted } from 'vue'
import { ElMessage, ElMessageBox } from 'element-plus'
import { Plus as IconPlus } from '@element-plus/icons-vue'
import { useThemeStore, type ThemeConfig } from '@/store/pinia/theme'
import { storeToRefs } from 'pinia'
import { useI18n } from "@/i18n/i18n"

const { t } = useI18n()
const themeStore = useThemeStore()
const { currentThemeId, defaultThemes, customThemes } = storeToRefs(themeStore)
const { setTheme: setStoreTheme, addCustomTheme, updateCustomTheme, deleteCustomTheme, applyTheme } = themeStore

// 调试信息
onMounted(() => {
  console.log('ThemeSelector mounted')
  console.log('defaultThemes:', defaultThemes.value)
  console.log('defaultThemes length:', defaultThemes.value?.length)
  console.log('customThemes:', customThemes.value)
  console.log('currentThemeId:', currentThemeId.value)
})

// 包装setTheme函数，确保立即应用主题
function setTheme(themeId: string) {
  setStoreTheme(themeId)
  // 延迟一帧确保DOM更新
  nextTick(() => {
    applyTheme()
  })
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
