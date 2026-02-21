<template>
    <div class="help-page">
        <h2 class="title">{{ t("nav.help") }}</h2>

        <div class="section-title">{{ t("nav.help") }}</div>
        <div class="help-list">
            <div class="help-item theme-card" @click="$router.push('/help/export-tools')">
                <el-icon class="icon"><i-ep-aim /></el-icon>
                <div class="right">
                    <div class="item-title">{{ t("nav.exportTool") }}</div>
                    <div class="item-description">{{ t("helpPage.exportToolDescription") }}</div>
                </div>
            </div>
            <div class="help-item theme-card" @click="$router.push('/help/character-sponsor')">
                <el-icon class="icon"><i-ep-trophy /></el-icon>
                <div class="right">
                    <div class="item-title">{{ t("helpPage.characterSponsorTitle") }}</div>
                    <div class="item-description">{{ t("helpPage.characterSponsorDescription") }}</div>
                </div>
            </div>
            <div class="help-item theme-card" @click="$router.push('/help/about')">
                <el-icon class="icon"><i-ep-info-filled /></el-icon>
                <div class="right">
                    <div class="item-title">{{ t("helpPage.aboutTitle") }}</div>
                    <div class="item-description">{{ t("helpPage.aboutDescription") }}</div>
                </div>
            </div>
        </div>

        <div class="section-title" style="margin-top: 32px">{{ t("helpPage.videoTutorial") }}</div>
        <div class="help-list">
            <a href="https://www.bilibili.com/video/BV1Er4y1W79R/" target="_blank" class="help-item theme-card video">
                <el-icon class="icon"><i-fa6-brands-bilibili /></el-icon>
                <div class="right">
                    <div class="item-title">{{ t("helpPage.video1Title") }}</div>
                    <div class="item-description">{{ t("helpPage.video1Description") }}</div>
                </div>
            </a>
            <a href="https://www.bilibili.com/video/BV1Cta5zGEA2" target="_blank" class="help-item theme-card video">
                <el-icon class="icon"><i-fa6-brands-bilibili /></el-icon>
                <div class="right">
                    <div class="item-title">{{ t("helpPage.video2Title") }}</div>
                    <div class="item-description">{{ t("helpPage.video2Description") }}</div>
                </div>
            </a>
        </div>
    </div>
</template>

<script setup lang="ts">
import { useI18n } from "@/i18n/i18n"

const { t } = useI18n()
</script>

<style scoped lang="scss">
.title {
    margin: 0 0 24px 0;
    font-weight: normal;
}

.section-title {
    font-size: 20px;
    margin-bottom: 16px;
    color: var(--el-text-color-primary);
}

.help-list {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(360px, 1fr));
    gap: 24px;
}

.help-item {
    padding: 24px;
    display: flex;
    align-items: flex-start;
    gap: 16px;
    cursor: pointer;
    transition: 200ms;
    text-decoration: none;
    color: inherit;
    border: 1px solid var(--el-border-color);
    border-radius: 8px;

    &:hover {
        border-color: var(--el-color-primary);
        box-shadow: 0 4px 12px rgba(0, 0, 0, 0.1);
        transform: translateY(-2px);
    }

    &.video:hover .icon {
        color: #fb7299;
    }

    .icon {
        font-size: 32px;
        color: var(--el-color-primary);
        margin-top: 4px;
        transition: color 0.2s;
    }

    .item-title {
        font-size: 18px;
        margin-bottom: 8px;
        color: var(--el-text-color-primary);
    }

    .item-description {
        font-size: 14px;
        color: var(--el-text-color-secondary);
        line-height: 1.5;
    }
}
</style>
