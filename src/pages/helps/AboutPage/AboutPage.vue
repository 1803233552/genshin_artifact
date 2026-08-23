<template>
    <div class="about-page">
        <h2 class="title">{{ t("helpPage.aboutTitle") }}</h2>

        <!-- 关于部分 -->
        <div class="section">
            <div class="section-header">{{ t("helpPage.aboutSection") }}</div>
            <div class="item-card theme-card">
                <div class="item-content">
                    <el-avatar :size="50" src="https://github.com/1803233552.png" />
                    <div class="item-text">
                        <div class="item-name">WDW</div>
                        <div class="item-desc">莫娜占卜铺的现作者</div>
                    </div>
                </div>
                <div class="item-actions">
                    <el-button @click="open('https://github.com/1803233552/genshin_artifact')">查看源代码</el-button>
                </div>
            </div>
            
            <div class="item-card theme-card">
                <div class="item-content">
                    <div class="item-logo">M</div>
                    <div class="item-text">
                        <div class="item-name">莫娜占卜铺</div>
                        <div class="item-desc">当前版本: V{{ version }}</div>
                    </div>
                </div>
                <div class="item-actions">
                    <el-button type="primary" @click="$router.push('/intro')">前往介绍页</el-button>
                </div>
            </div>
        </div>

        <!-- 特别鸣谢 -->
        <div class="section">
            <div class="section-header">{{ t("helpPage.thanksSection") }}</div>
            
            <div v-for="(item, index) in thanksList" :key="index" class="item-card theme-card">
                <div class="item-content">
                    <el-avatar :size="40" :src="item.avatar" />
                    <div class="item-text">
                        <div class="item-name">{{ item.name }}</div>
                        <div class="item-desc">{{ item.desc }}</div>
                    </div>
                </div>
                <div class="item-actions">
                    <el-button v-if="item.link" @click="open(item.link)">{{ item.buttonLabel || '访问地址' }}</el-button>
                </div>
            </div>
        </div>

        <!-- 赞助者 -->
        <div class="section">
            <div class="section-header">{{ t("helpPage.donatorSection") }}</div>
            <el-card shadow="never" class="donator-card">
                <p class="donator-thanks">感谢所有支持莫娜占卜铺的朋友们！</p>
                
                <!-- 赞助者名单展示 -->
                <div class="donator-list">
                    <span v-for="item in donators" :key="item.name" class="donator-name">{{ item.name }}</span>
                </div>

                <div class="donator-notice">
                    <el-icon class="notice-icon"><i-ep-info-filled /></el-icon>
                    <span>名单随版本更新。因支付平台局限，建议备注昵称。如有疏漏请联系QQ群：837711522</span>
                </div>

                <div class="donator-footer">
                    <p class="small">如果您也想支持本站，可以前往首页查看赞助方式。</p>
                    <el-button type="primary" @click="$router.push('/intro')">前往首页</el-button>
                </div>
            </el-card>
        </div>
    </div>
</template>

<script setup lang="ts">
import { useI18n } from "@/i18n/i18n"
import { donators } from "./donators"

const version = process.env.MONA_VERSION
const { t } = useI18n()


const open = (url: string) => {
    window.open(url, "_blank")
}

interface ThanksItem {
    name: string
    desc: string
    avatar: string
    link?: string
    buttonLabel?: string
}

const thanksList: ThanksItem[] = [
    {
        name: "原项目的开发者及相关贡献者",
        desc: "感谢原项目的开发者 wormtql 及所有贡献者们，莫娜占卜铺得以诞生离不开你们的努力！",
        avatar: "https://github.com/wormtql.png", // Using author avatar as placeholder for group
        link: "https://github.com/wormtql/genshin_artifact"
    },
    {
        name: "konkers",
        desc: "irminsul 导出器的作者",
        avatar: "https://github.com/konkers.png",
        link: "https://github.com/konkers/irminsul"
    },
    {
        name: "莫娜占卜铺 QQ 群友",
        desc: "感谢群内各位小伙伴的反馈、测试与鼓励！（群号：837711522，群号：1035783390）",
        avatar: "https://github.com/1803233552.png" // Using author avatar as placeholder for group
    }
]
</script>

<style scoped lang="scss">
.about-page {
    max-width: 1000px;
}

.title {
    margin: 0 0 24px 0;
    font-weight: normal;
}

.section {
    margin-bottom: 32px;
}

.section-header {
    font-size: 18px;
    margin-bottom: 16px;
    color: var(--el-color-primary);
    font-weight: bold;
}

.item-card {
    display: flex;
    justify-content: space-between;
    align-items: center;
    padding: 16px 24px;
    margin-bottom: 12px;
    border-radius: 8px;
    transition: 200ms;
    border: 1px solid var(--el-border-color);

    &:hover {
        transform: translateX(4px);
        border-color: var(--el-color-primary);
        box-shadow: 0 2px 8px rgba(0, 0, 0, 0.05);
    }

    .item-content {
        display: flex;
        align-items: center;
        gap: 16px;
    }

    .item-logo {
        width: 40px;
        height: 40px;
        background-color: var(--el-color-primary);
        color: white;
        display: flex;
        justify-content: center;
        align-items: center;
        border-radius: 50%;
        font-size: 20px;
        font-weight: bold;
    }

    .item-text {
        .item-name {
            font-size: 16px;
            font-weight: bold;
            margin-bottom: 4px;
        }
        .item-desc {
            font-size: 14px;
            color: var(--el-text-color-secondary);
        }
    }
}

.donator-card {
    text-align: center;
    color: var(--el-text-color-primary);
    
    .donator-thanks {
        font-size: 16px;
        margin-bottom: 24px;
    }

    .donator-list {
        display: flex;
        flex-wrap: wrap;
        justify-content: center;
        gap: 12px 24px;
        padding: 0 20px;
    }

    .donator-name {
        font-size: 14px;
        color: var(--el-text-color-regular);
        transition: 200ms;

        &:hover {
            color: var(--el-color-primary);
        }
    }

    .donator-notice {
        margin-top: 32px;
        display: inline-flex;
        align-items: center;
        gap: 8px;
        padding: 8px 16px;
        background-color: var(--theme-background-color);
        border-radius: 4px;
        font-size: 13px;
        color: var(--el-text-color-secondary);
        border: 1px solid var(--el-border-color);
        
        .notice-icon {
            color: var(--el-color-primary);
            font-size: 16px;
        }
    }

    .donator-footer {
        margin-top: 24px;
        
        .small {
            font-size: 12px;
            color: var(--el-text-color-secondary);
            margin-bottom: 12px;
        }
    }
}
</style>
