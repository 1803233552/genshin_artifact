<template>
    <div class="character-sponsor-page">
        <h2 class="title">角色赞助榜</h2>
        <p class="subtitle">感谢各位玩家对心爱角色的支持！点击角色卡片查看完整榜单。</p>

        <!-- 角色卡片网格 -->
        <div class="character-grid">
            <div 
                v-for="item in sponsorList" 
                :key="item.characterKey"
                class="character-card theme-card"
                @click="toggleCharacter(item.characterKey)"
            >
                <div class="character-avatar">
                    <img :src="getCharacterAvatar(item.characterKey)" :alt="getCharacterName(item.characterKey)" />
                </div>
                <div class="character-info">
                    <div class="character-name">{{ getCharacterName(item.characterKey) }}</div>
                    <div class="sponsor-count">{{ item.sponsors.length }} 位支持者</div>
                </div>
                <el-icon class="expand-icon" :class="{ expanded: expandedCharacter === item.characterKey }">
                    <i-ep-arrow-down />
                </el-icon>
            </div>
        </div>

        <!-- 展开的赞助榜单 -->
        <transition name="el-fade-in">
            <div v-if="expandedCharacter" class="sponsor-detail" :key="expandedCharacter">
                <div 
                    class="sponsor-backdrop" 
                    :style="{ backgroundImage: `url(${getCharacterSplash(expandedCharacter)})` }"
                >
                    <div class="sponsor-overlay">
                        <h3 class="detail-title">{{ getCharacterName(expandedCharacter) }} - 赞助榜单</h3>
                        <div class="sponsor-list">
                            <div 
                                v-for="(sponsor, index) in currentSponsors" 
                                :key="sponsor.name"
                                class="sponsor-item"
                            >
                                <div class="rank">{{ index + 1 }}</div>
                                <el-avatar 
                                    :size="80" 
                                    :src="sponsor.avatar"
                                    :icon="IconEpUser"
                                    class="sponsor-avatar"
                                />
                                <div class="sponsor-name">{{ sponsor.name }}</div>
                            </div>
                        </div>
                        <el-button @click="expandedCharacter = null" class="close-btn">收起</el-button>
                    </div>
                </div>
            </div>
        </transition>

        <!-- 说明提示 -->
        <!-- <el-card shadow="never" class="notice-card">
            <div class="notice-content">
                <el-icon class="notice-icon"><i-ep-info-filled /></el-icon>
                <div>
                    <p><strong>如何登上榜单？</strong></p>
                    <p>在赞助时备注："角色赞助-角色名称"（例如："角色赞助-兹白"），即可登上对应角色的榜单。</p>
                    <p class="small">榜单会在版本更新时同步，如有疏漏请联系 QQ 群：837711522</p>
                </div>
            </div>
            <div style="margin-top: 16px; text-align: center">
                <el-button type="primary" @click="open('https://afdian.com/a/WDDDW')">前往赞助</el-button>
            </div>
        </el-card> -->
    </div>
</template>

<script setup lang="ts">
import { ref, computed } from "vue"
import { characterSponsors } from "./characterSponsors"
import { characterData } from "@character"
import { useI18n } from "@/i18n/i18n"
import IconEpUser from "~icons/ep/user"

const { ta } = useI18n()

const expandedCharacter = ref<string | null>(null)
const sponsorList = computed(() => {
    return characterSponsors
        .filter(item => characterData[item.characterKey]) // 过滤掉不存在的角色
        
})

// 当前展开角色的赞助人列表
const currentSponsors = computed(() => {
    const item = sponsorList.value.find(item => item.characterKey === expandedCharacter.value)
    return item?.sponsors || []
})

function toggleCharacter(key: string) {
    expandedCharacter.value = expandedCharacter.value === key ? null : key
}

function getCharacterName(key: string): string {
    const data = characterData[key]
    if (!data) return key
    return ta(data.nameLocale) || data.chs || key
}

function getCharacterAvatar(key: string): string {
    const data = characterData[key]
    return data?.avatar || ""
}

function getCharacterSplash(key: string): string {
    const data = characterData[key]
    return data?.splash || ""
}

function open(url: string) {
    window.open(url, "_blank")
}
</script>

<style scoped lang="scss">
.character-sponsor-page {
    max-width: 1200px;
}

.title {
    margin: 0 0 8px 0;
    font-weight: normal;
}

.subtitle {
    color: var(--el-text-color-secondary);
    margin-bottom: 32px;
}

.character-grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(280px, 1fr));
    gap: 16px;
    margin-bottom: 32px;
}

.character-card {
    display: flex;
    align-items: center;
    padding: 16px;
    cursor: pointer;
    transition: 200ms;
    border: 1px solid var(--el-border-color);
    border-radius: 8px;

    &:hover {
        border-color: var(--el-color-primary);
        transform: translateY(-2px);
        box-shadow: 0 4px 12px rgba(0, 0, 0, 0.08);
    }

    .character-avatar {
        width: 60px;
        height: 60px;
        border-radius: 50%;
        overflow: hidden;
        margin-right: 12px;
        flex-shrink: 0;

        img {
            width: 100%;
            height: 100%;
            object-fit: cover;
        }
    }

    .character-info {
        flex: 1;

        .character-name {
            font-size: 16px;
            font-weight: bold;
            margin-bottom: 4px;
        }

        .sponsor-count {
            font-size: 13px;
            color: var(--el-text-color-secondary);
        }
    }

    .expand-icon {
        font-size: 18px;
        color: var(--el-text-color-secondary);
        transition: transform 0.3s;

        &.expanded {
            transform: rotate(180deg);
        }
    }
}

.sponsor-detail {
    margin-bottom: 32px;
}

.sponsor-backdrop {
    position: relative;
    border-radius: 8px;
    overflow: hidden;
    background-size: cover;
    background-position: center;
    min-height: 400px;
}

.sponsor-overlay {
    background: linear-gradient(
        to bottom,
        rgba(0, 0, 0, 0.7) 0%,
        rgba(0, 0, 0, 0.85) 100%
    );
    padding: 32px;
    min-height: 400px;
    display: flex;
    flex-direction: column;
}

.detail-title {
    color: white;
    margin: 0 0 24px 0;
    text-align: center;
    font-size: 24px;
}

.sponsor-list {
    flex: 1;
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(140px, 1fr));
    gap: 20px;
    margin-bottom: 24px;
}

.sponsor-item {
    background: rgba(255, 255, 255, 0.1);
    backdrop-filter: blur(10px);
    padding: 24px 16px;
    border-radius: 12px;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 12px;
    border: 1px solid rgba(255, 255, 255, 0.2);
    transition: transform 0.2s;

    &:hover {
        transform: scale(1.05);
        background: rgba(255, 255, 255, 0.15);
    }

    .rank {
        font-size: 24px;
        font-weight: bold;
        color: #ffd700;
        line-height: 1;
        margin-bottom: 4px;
        text-shadow: 0 2px 4px rgba(0, 0, 0, 0.5);
    }

    .sponsor-avatar {
        border: 2px solid rgba(255, 255, 255, 0.5);
        box-shadow: 0 4px 12px rgba(0, 0, 0, 0.3);
    }

    .sponsor-name {
        color: white;
        font-size: 16px;
        font-weight: 500;
        text-align: center;
        word-break: break-all;
    }
}

.close-btn {
    align-self: center;
}

.notice-card {
    .notice-content {
        display: flex;
        gap: 12px;
        align-items: flex-start;

        .notice-icon {
            font-size: 20px;
            color: var(--el-color-primary);
            margin-top: 2px;
        }

        p {
            margin: 4px 0;
            line-height: 1.6;
        }

        .small {
            font-size: 12px;
            color: var(--el-text-color-secondary);
        }
    }
}

@media (max-width: 768px) {
    .character-grid {
        grid-template-columns: 1fr;
    }

    .sponsor-list {
        grid-template-columns: repeat(auto-fill, minmax(110px, 1fr));
        gap: 12px;
    }

    .detail-title {
        font-size: 20px;
    }

    .sponsor-overlay {
        padding: 16px;
    }
}
</style>
