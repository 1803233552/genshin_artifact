<template>
<!--    <div class="root-div">-->
    <!-- Custom Title Bar for Tauri Desktop -->
    <title-bar v-if="geSmall && tauriStore.isTauri" class="desktop-title-bar" />

    <aside class="nav-bar mona-scroll-hidden theme-card" v-if="geSmall"
        :class="{ 'with-title-bar': tauriStore.isTauri, 'glass-sidebar': hasBgImage, 'glass-dark': hasBgImage && isDarkTheme }"
        :style="hasBgImage ? { '--theme-card-background': isDarkTheme ? 'rgba(0,0,0,0.35)' : 'rgba(255,255,255,0.3)' } : {}"
    >
        <side-bar></side-bar>
    </aside>

    <el-drawer
        :title="t('nav.nav')"
        v-model="drawerVisible"
        direction="ltr"
        size="80%"
        v-if="!geSmall"
    >
        <div style="height: 100%; overflow: auto">
            <side-bar
                :do-route="false"
                @select="handleSelect"
            ></side-bar>
        </div>
    </el-drawer>

    <div class="header" v-if="!geSmall">
        <div class="flex-row" style="height: 100%">
            <el-button
                :icon="IconEpMenu"
                @click="drawerVisible = true"
                style="color: white"
                link
            ></el-button>
            <span class="header-title">{{ $route.meta.title }}</span>
        </div>
    </div>

    <div 
        class="main mona-scroll mona-scroll-auto-hide" 
        :class="{ mobile: !geSmall, notMobile: geSmall, 'with-title-bar': geSmall && tauriStore.isTauri, scrolling: isScrolling, 'glass-content': hasBgImage, 'glass-dark': hasBgImage && isDarkTheme }"
        @scroll="handleScroll"
    >
        <div class="main-view">
            <router-view v-slot="{ Component }">
                <template v-if="Component">
                    <transition mode="out-in" name="el-fade-in-linear">
                        <keep-alive>
                            <component :is="Component"></component>
                        </keep-alive>
<!--                        <keep-alive>-->
<!--                            <suspense>-->
<!--                                <component :is="Component"></component>-->

<!--                                <template #fallback>-->
<!--                                    <div class="loading-container">-->
<!--                                        <simple-loading></simple-loading>-->
<!--                                    </div>-->

<!--                                </template>-->
<!--                            </suspense>-->
<!--                        </keep-alive>-->
                    </transition>
                </template>
            </router-view>
        </div>


<!--            <keep-alive>-->
<!--                <router-view v-if="$route.meta.keepAlive" class="router-view"></router-view>-->
<!--            </keep-alive>-->
<!--            <router-view v-if="!$route.meta.keepAlive" class="router-view"></router-view>-->
<!--            <router-view class="router-view"></router-view>-->

        <mona-footer style="margin-top: 24px"></mona-footer>
    </div>
<!--    </div>-->
</template>

<script setup lang="ts">
import SideBar from "./SideBar.vue"
import { default as MonaFooter } from "./Footer.vue"
import TitleBar from "@/components/misc/TitleBar.vue"
import IconEpMenu from "~icons/ep/menu"
import {useRouter} from "vue-router"
import {useI18n} from "@/i18n/i18n"
import {useScreen} from "@/composables/screen"
import {useTauriStore} from "@/store/pinia/tauri"
import {useThemeStore} from "@/store/pinia/theme"
import {storeToRefs} from "pinia"

const { geSmall } = useScreen()
const tauriStore = useTauriStore()
const themeStore = useThemeStore()
const { backgroundImage, isDarkTheme } = storeToRefs(themeStore)
const hasBgImage = computed(() => !!backgroundImage.value)

const drawerVisible = ref(false)
const isScrolling = ref(false)
let scrollTimer: number | null = null

function handleScroll() {
    isScrolling.value = true
    if (scrollTimer) clearTimeout(scrollTimer)
    scrollTimer = window.setTimeout(() => {
        isScrolling.value = false
    }, 1500)
}

const router = useRouter()

function handleSelect(index: string) {
    drawerVisible.value = false
    router.push(index)
}

const { t } = useI18n()
</script>

<style scoped lang="scss">
$contentPadding: 24px;
$side-bar-width: 15%;
$header-height: 48px;
$title-bar-height: 32px;

.desktop-title-bar {
    position: fixed;
    top: 0;
    left: 0;
    right: 0;
    z-index: 10001;
}

.header {
    height: $header-height;
    background-color: #409EFF;
    padding-left: 16px;
    position: fixed;
    top: 0;
    width: 100vw;
    z-index: 2000;

    .header-title {
        color: white;
        margin-left: 16px;
    }
}

.main {
    padding: $contentPadding;
    background-color: transparent !important;
    color: var(--theme-text-color, #606266) !important;
    min-height: 100vh;
    transition: background-color 0.3s ease, color 0.3s ease;
    box-sizing: border-box;

    &.glass-content {
        background-color: rgba(255, 255, 255, 0.3) !important;
        backdrop-filter: blur(var(--theme-glass-blur)) saturate(1.5);
        -webkit-backdrop-filter: blur(var(--theme-glass-blur)) saturate(1.5);

        &.glass-dark {
            background-color: rgba(0, 0, 0, 0.35) !important;
        }
    }

    &.mobile {
        margin-top: 48px;
    }

    &.notMobile {
        margin-left: $side-bar-width;

        &.with-title-bar {
            margin-top: $title-bar-height;
            height: calc(100vh - #{$title-bar-height});
            min-height: calc(100vh - #{$title-bar-height});
            overflow: auto;
            position: relative;
        }

        .main-view {
            background-color: transparent !important;
            color: var(--theme-text-color, #606266) !important;
        }
    }
}

.nav-bar {
    width: $side-bar-width;
    height: 100vh;
    position: fixed;
    top: 0;
    bottom: 0;
    left: 0;
    border-right: 1px solid var(--theme-border-color, #EBEEF5);
    background-color: var(--theme-card-background, #fff);
    z-index: 101;

    &.glass-sidebar {
        background-color: rgba(255, 255, 255, 0.3) !important;
        backdrop-filter: blur(var(--theme-glass-blur)) saturate(1.5);
        -webkit-backdrop-filter: blur(var(--theme-glass-blur)) saturate(1.5);

        &.glass-dark {
            background-color: rgba(0, 0, 0, 0.35) !important;
        }
    }

    &.with-title-bar {
        top: $title-bar-height;
        height: calc(100vh - #{$title-bar-height});
    }
}

//@media only screen and (min-width: 992px) {
//    //.root-div {
//    //    display: flex;
//    //    align-items: flex-start;
//    //    //justify-content: flex-start;
//    //}
//    .main-view {
//        min-height: calc(100vh - 2 * #{$contentPadding});
//    }
//
//    .header {
//        display: none;
//    }
//
//    .nav-bar {
//        width: $side-bar-width;
//        height: 100vh;
//        position: fixed;
//        top: 0;
//        bottom: 0;
//        left: 0;
//    }
//
//    .main {
//        //flex: 1;
//        height: 100vh;
//        margin-left: $side-bar-width;
//        //min-height: 100vh;
//        padding: $contentPadding;
//        box-sizing: border-box;
//    }
//
//    .loading-container {
//        height: 100%;
//        display: flex;
//        align-items: center;
//        justify-content: center;
//    }
//
//    //.router-view {
//    //    min-height: 100%;
//    //    //padding: $contentPadding;
//    //    box-sizing: border-box;
//    //}
//}
//
//@media only screen and (max-width: 992px) {
//    .header {
//        height: $header-height;
//        background-color: #409EFF;
//        padding-left: 16px;
//        position: fixed;
//        top: 0;
//        width: 100vw;
//        z-index: 2000;
//
//        .header-title {
//            color: white;
//            margin-left: 16px;
//        }
//    }
//
//    .main {
//        margin-top: 48px;
//        padding: $contentPadding;
//    }
//
//    .main-view {
//        min-height: calc(100vh - #{$header-height} - 2 * #{$contentPadding});
//    }
//
//    .nav-bar {
//        display: none;
//    }
//
//    .router-view {
//        min-height: calc(100% - 48px);
//        padding: $contentPadding;
//        box-sizing: border-box;
//        overflow-x: hidden;
//    }
//}

</style>
