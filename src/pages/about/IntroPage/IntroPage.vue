<template>
    <div class="page-root">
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
                               @click="newPage('https://qm.qq.com/q/33s1QwGQ9q')"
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