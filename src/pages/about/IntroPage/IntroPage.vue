<template>
    <div class="page-root">
        <section class="mini-program-hero">
            <div class="mini-program-content">
                <div class="mini-program-text">
                    <div class="mini-program-badge">微信小程序已上线</div>
                    <h1>手机上也能一键自动配装</h1>
                    <p>
                        「命定的星轨」现已支持微信小程序，
                        随时随地查看面板、自动配装、继续你的配装流程。
                    </p>
                    <ul class="mini-program-highlights">
                        <li>微信内即开即用</li>
                        <li>支持自动配装与面板查看</li>
                        <li>可搜索「命定的星轨」快速进入</li>
                    </ul>
                    <div class="mini-program-search">
                        微信搜索：<span>命定的星轨</span>
                    </div>
                </div>
                <div class="mini-program-qrcode">
                    <img :src="xcxImg" alt="命定的星轨微信小程序码">
                    <div class="mini-program-qrcode-tip">微信扫码立即体验</div>
                </div>
            </div>
        </section>

        <p
            class="title"
        >
            <span class="mona">{{ webTitle }}</span>
            V{{ version }}
        </p>

<!--        <el-button @click="handleTest"></el-button>-->

        <el-row :gutter="16">
            <el-col :sm="6" :xs="24" class="mb16">
                <use-case-item :text="t('intro.useCase1')" url="/calculate" :icon="IconFa6SolidCalculator"
                    :description="t('intro.useCase1Description')"
                ></use-case-item>
            </el-col>
            <el-col :sm="6" :xs="24" class="mb16">
                <use-case-item :text="t('intro.useCase2')" url="/team-optimization" :icon="IconFa6SolidUserGroup"
                               :description="t('intro.useCase2Description')"
                ></use-case-item>
            </el-col>
            <el-col :sm="6" :xs="24" class="mb16">
                <use-case-item :text="t('intro.useCase3')" url="/potential" :icon="IconFa6SolidRuler"
                               :description="t('intro.useCase3Description')"
                ></use-case-item>
            </el-col>
            <el-col :sm="6" :xs="24" class="mb16">
                <use-case-item :text="t('intro.useCase4')" url="/help/export-tools" :icon="IconFa6SolidFileExport"
                               :description="t('intro.useCase4Description')"
                ></use-case-item>
            </el-col>
        </el-row>

        <h2>{{ t("intro.opensource") }}</h2>
        <el-row :gutter="16">
            <el-col :xs="24" :sm="12" class="mb16">
                <use-case-item text="MONA" :icon="IconFa6BrandsGithub"
                               :description="t('intro.opensourceMonaDescription')"
                               @click="newPage('https://github.com/1803233552/genshin_artifact')"
                ></use-case-item>

            </el-col>
            <el-col :xs="24" :sm="12" class="mb16">
                <use-case-item text="Yas" :icon="IconFa6BrandsGithub"
                               :description="t('intro.opensourceYasDescription')"
                               @click="newPage('https://github.com/1803233552/yas')"
                ></use-case-item>
            </el-col>
        </el-row>

        <h2>{{ t("intro.feedback") }}</h2>
        <el-row :gutter="16">
            <el-col :xs="24" :sm="8" class="mb16">
                <use-case-item :text="t('intro.fbGithubIssue')" :icon="IconFa6BrandsGithub"
                               :description="t('intro.fbIssueDescription')"
                               @click="newPage('https://github.com/1803233552/genshin_artifact/issues')"
                ></use-case-item>
            </el-col>
            <el-col :xs="24" :sm="8" class="mb16">
                <use-case-item :text="t('intro.fbQQ')" :icon="IconFa6BrandsQQ"
                               :description="t('intro.fbQQDescription')"
                               @click="newPage('https://qm.qq.com/q/TAV0ovoeQ0')"
                ></use-case-item>
            </el-col>
            <el-col :xs="24" :sm="8" class="mb16">
                <use-case-item :text="t('intro.fbNGA')" :icon="IconFa6SolidComment"
                               :description="t('intro.fbNGADescription')"
                               @click="newPage('https://ngabbs.com/read.php?tid=44825398')"
                ></use-case-item>
            </el-col>
        </el-row>

        <h2>{{ t("intro.donate") }}</h2>
        <el-card style="margin-bottom: 16px" shadow="never">
            <el-alert
                :closable="false"
                :title="t('intro.donateMessage')"
            ></el-alert>
            <!-- 暂未开通 -->
            <div class="payment-grid">
                <!-- 现作者 -->
                <div class="payment-row">
                    <div class="payment-item">
                        <span>{{ t('intro.currentAuthorWechat') }}</span>
                        <img :src="imageMap.wechat" @click="showImageModal('wechat', t('intro.currentAuthorWechat'))">
                    </div>
                    <div class="payment-item">
                        <span>{{ t('intro.currentAuthorAlipay') }}</span>
                        <img :src="imageMap.alipay" @click="showImageModal('alipay', t('intro.currentAuthorAlipay'))">
                    </div>
                    <div class="payment-item">
                        <span>{{ t('intro.currentAuthorMiniProgram') }}</span>
                        <img :src="imageMap.xcx" @click="showImageModal('xcx', t('intro.currentAuthorMiniProgram'))">
                    </div>
                    <div class="payment-item">
                        <span>{{ t('intro.alipayRedPacket') }}</span>
                        <img :src="imageMap.alipayRedPacket" @click="showImageModal('alipayRedPacket', t('intro.currentAuthorMiniProgram'))">
                    </div>
                </div>
                
                <!-- 原作者 -->
                <div class="payment-row">
                    <div class="payment-item">
                        <span>{{ t('intro.originalAuthorWechat') }}</span>
                        <img :src="imageMap.wechat1" @click="showImageModal('wechat1', t('intro.originalAuthorWechat'))">
                    </div>
                    <div class="payment-item">
                        <span>{{ t('intro.originalAuthorAlipay') }}</span>
                        <img :src="imageMap.alipay1" @click="showImageModal('alipay1', t('intro.originalAuthorAlipay'))">
                    </div>
                </div>
                
                <!-- 红包单独一行居中 -->
                <!-- <div class="payment-row redpacket-row">
                    <div class="payment-item redpacket-item">
                        <span>{{ t('intro.alipayRedPacket') }}</span>
                        <img :src="imageMap.alipayRedPacket" @click="showImageModal('alipayRedPacket', t('intro.alipayRedPacket'))">
                    </div>
                </div> -->
            </div>
            
            <!-- 图片放大模态框 -->
            <el-dialog
                v-model="imageModalVisible"
                :title="modalImageTitle"
                width="500px"
                center
                :show-close="true"
                destroy-on-close
            >
                <div class="modal-image-container">
                    <img 
                        :src="modalImageSrc" 
                        alt="二维码" 
                        class="modal-image"
                        @load="handleImageLoad"
                        @error="handleImageError"
                    >
                </div>
                <template #footer>
                    <el-button @click="imageModalVisible = false">{{ t('intro.modalClose') }}</el-button>
                </template>
            </el-dialog>
        </el-card>
    </div>
</template>

<script setup lang="ts">
import { createFeedback } from "@/api/misc"

import IconFa6SolidUserGroup from "~icons/fa6-solid/user-group"
import IconFa6SolidFileExport from "~icons/fa6-solid/file-export"
import IconFa6SolidCalculator from "~icons/fa6-solid/calculator"
import IconFa6SolidRuler from "~icons/fa6-solid/ruler"
import IconFa6SolidComment from "~icons/fa6-solid/comment"
import IconFa6BrandsGithub from "~icons/fa6-brands/github"
import IconFa6BrandsQQ from "~icons/fa6-brands/qq"

import UseCaseItem from "./UseCaseItem.vue"
import {useRouter} from "vue-router"
import {useI18n} from "@/i18n/i18n"

// 导入图片
import wechatImg from './wechat.png'
import alipayImg from './alipay.png'
import wechat1Img from './wechat1.png'
import alipay1Img from './alipay1.png'
import alipayRedPacketImg from './alipayRedPacket.png'
import xcxImg from './xcx.png'


const version = process.env.MONA_VERSION
const webTitle = process.env.MONA_TITLE
const needMigrate = process.env.MONA_NEED_MIGRATE
const buildDate = process.env.MONA_BUILD_DATA
const host = location.hostname


const router = useRouter()

const { t } = useI18n()

function navigateTo(r: any) {
    router.push(r)
}

function newPage(url: string) {
    window.open(url, "_blank")
}


const feedback = ref("")

// 图片放大模态框相关
const imageModalVisible = ref(false)
const modalImageSrc = ref("")
const modalImageTitle = ref("")

// 图片路径映射
const imageMap = {
    wechat: wechatImg,
    alipay: alipayImg,
    xcx: xcxImg,
    wechat1: wechat1Img,
    alipay1: alipay1Img,
    alipayRedPacket: alipayRedPacketImg
}

function showImageModal(imageKey: string, title: string) {
    const imageSrc = imageMap[imageKey as keyof typeof imageMap]
    console.log('Opening modal with image:', imageKey, imageSrc)
    modalImageSrc.value = imageSrc
    modalImageTitle.value = title
    imageModalVisible.value = true
}

function handleImageLoad(event: Event) {
    const img = event.target as HTMLImageElement
    console.log('Image loaded successfully:', img.src, 'Size:', img.naturalWidth, 'x', img.naturalHeight)
}

function handleImageError(event: Event) {
    const img = event.target as HTMLImageElement
    console.error('Image failed to load:', img.src)
}

function handleClickSubmitFeedback() {
    if (feedback.value === "") {
        return
    }
    createFeedback(feedback.value)

    ElMessage.success({
        message: "已发送"
    })
}
</script>

<style lang="scss" scoped>
.page-root {
    //height: 100%;
    overflow: auto;

    -ms-overflow-style: none;
}

.page-root::-webkit-scrollbar {
    display: none;
}

.build-info {
    font-size: 12px;

}

.mb16 {
    margin-bottom: 16px;
}

.mini-program-hero {
    margin-bottom: 24px;
    padding: 28px 32px;
    border-radius: 20px;
    background:
        radial-gradient(circle at top left, rgba(214, 186, 126, 0.26), transparent 32%),
        radial-gradient(circle at bottom right, rgba(158, 196, 232, 0.18), transparent 30%),
        linear-gradient(135deg, #fbf7ef 0%, #f6f1e7 42%, #edf3fb 100%);
    border: 1px solid rgba(198, 163, 95, 0.22);
    box-shadow: 0 14px 34px rgba(92, 74, 44, 0.10);
    position: relative;
    overflow: hidden;

    &::before {
        content: "";
        position: absolute;
        inset: 0;
        background: linear-gradient(90deg, rgba(255, 255, 255, 0.32), transparent 25%, transparent 75%, rgba(255, 255, 255, 0.18));
        pointer-events: none;
    }
}

.mini-program-content {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 24px;
    position: relative;
    z-index: 1;
}

.mini-program-text {
    flex: 1;

    h1 {
        margin: 12px 0;
        font-size: 2rem;
        line-height: 1.2;
        color: #33425b;
        font-weight: 700;
        letter-spacing: 0.01em;
        text-shadow: 0 1px 0 rgba(255, 255, 255, 0.45);
    }

    p {
        margin: 0 0 16px;
        font-size: 1rem;
        line-height: 1.8;
        color: #5d6473;
        max-width: 720px;
    }
}

.mini-program-badge {
    display: inline-flex;
    align-items: center;
    padding: 6px 12px;
    border-radius: 999px;
    font-size: 0.875rem;
    font-weight: 600;
    color: #8b6735;
    background: rgba(214, 186, 126, 0.14);
    border: 1px solid rgba(198, 163, 95, 0.24);
    box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.45);
}

.mini-program-highlights {
    margin: 0 0 18px;
    padding-left: 18px;
    color: #495767;

    li {
        margin-bottom: 8px;
        line-height: 1.6;

        &::marker {
            color: #b08a52;
        }
    }
}

.mini-program-search {
    font-size: 1rem;
    color: #636d7c;

    span {
        display: inline-block;
        margin-left: 4px;
        font-weight: 700;
        color: #8d6730;
        background: linear-gradient(180deg, rgba(255, 251, 245, 0.95), rgba(247, 238, 222, 0.95));
        padding: 2px 10px;
        border-radius: 999px;
        border: 1px solid rgba(198, 163, 95, 0.22);
        box-shadow: 0 2px 8px rgba(176, 138, 82, 0.12);
    }
}

.mini-program-qrcode {
    width: 220px;
    min-width: 220px;
    text-align: center;

    img {
        width: 100%;
        max-width: 220px;
        border-radius: 16px;
        background: linear-gradient(180deg, #fffdf9, #f8f4ec);
        padding: 12px;
        box-sizing: border-box;
        border: 1px solid rgba(198, 163, 95, 0.18);
        box-shadow: 0 10px 24px rgba(111, 90, 53, 0.12);
    }
}

.mini-program-qrcode-tip {
    margin-top: 12px;
    font-size: 0.9rem;
    color: #7b6d59;
    font-weight: 500;
}

.payment-grid {
    display: flex;
    flex-direction: column;
    gap: 32px;
    margin-top: 20px;
    max-width: 800px;
}

.payment-row {
    display: grid;
    grid-template-columns: repeat(2, 1fr);
    gap: 24px;
    justify-items: center;
}

.redpacket-row {
    grid-template-columns: 1fr;
    justify-items: center;
}

.payment-item {
    display: flex;
    flex-direction: column;
    align-items: center;
    text-align: center;
    gap: 12px;
    width: 100%;
    max-width: 200px;

    span {
        font-weight: 600;
        font-size: 14px;
        line-height: 1.3;
    }

    img {
        width: 110px;
        height: 110px;
        display: block;
        border: 1px solid var(--el-border-color-lighter);
        border-radius: 8px;
        background: var(--el-bg-color);
        padding: 6px;
        box-shadow: 0 2px 8px var(--el-box-shadow-light);
        transition: transform 0.2s ease, box-shadow 0.2s ease;
        cursor: pointer;
        
        &:hover {
            transform: translateY(-2px);
            box-shadow: 0 4px 12px var(--el-box-shadow);
        }
    }
}

.redpacket-item {
    max-width: 200px;
}

.modal-image-container {
    display: flex;
    justify-content: center;
    align-items: center;
    padding: 20px;
    min-height: 200px;
}

.modal-image {
    max-width: 100%;
    max-height: 60vh;
    width: auto;
    height: auto;
    object-fit: contain;
    border-radius: 8px;
    box-shadow: 0 4px 16px var(--el-box-shadow);
    background: var(--el-bg-color);
}

/* 确保弹窗中的文本颜色适配主题 */
::v-deep(.el-dialog__title) {
    color: inherit !important;
}

::v-deep(.el-dialog__body) {
    color: inherit !important;
}

::v-deep(.el-dialog__footer .el-button) {
    color: inherit !important;
}

@media (max-width: 768px) {
    .mini-program-hero {
        padding: 20px;
    }

    .mini-program-content {
        flex-direction: column;
        align-items: flex-start;
    }

    .mini-program-text h1 {
        font-size: 1.6rem;
    }

    .mini-program-qrcode {
        width: 180px;
        min-width: 180px;
        align-self: center;

        img {
            max-width: 180px;
        }
    }

    .payment-grid {
        gap: 24px;
        max-width: 100%;
    }
    
    .payment-row {
        gap: 20px;
    }
    
    .payment-item img {
        width: 96px;
        height: 96px;
    }
}

@media (max-width: 480px) {
    .payment-row {
        grid-template-columns: 1fr;
        gap: 16px;
    }
    
    .payment-item {
        max-width: 180px;
    }
    
    .payment-item img {
        width: 90px;
        height: 90px;
    }
}

.title {
    font-size: 3rem;
    margin: 0;
    margin-bottom: 24px;
    padding: 0;
}

.item {
    cursor: pointer;
}

.item-title {
    font-weight: bold;
    font-size: 1.2rem;
    padding: 0;
    margin: 16px 0 0 0;
}

.icon {
    font-size: 1.5rem;
}

.card-title {
    font-size: 1.2rem;
    margin: 0 0 16px 0;
}

.big-card-title {
    margin: 0;
    padding: 0 0 16px 0;
    font-size: 1.5rem;
}

.data-source {
    margin: 0;
    margin-right: 10px;
    margin-top: 10px;
}

.mona {
    background: rgb(86,72,132);
    border-radius: 3px;
    color: white;
    padding: 0 8px;
}

.source-code-item {
    display: flex;
    flex-direction: column;
    justify-content: center;
    align-items: center;
    height: 15vh;
    border: 1px solid #00000011;
    cursor: pointer;

    &:hover {
        background: rgb(251, 249, 255);
    }
}
</style>