<template>
    <div :class="$style.client">
        <div class="client-content">
            <!-- 方案选择界面 -->
            <div v-if="selection && !loading" class="not-found">
                <div class="title">请选择扫描方案</div>
                <div class="content">
                    <template v-if="isTauri">
                    您可以使用内置的扫描方案，或者通过外部插件进行高级操作
                    <div class="absolute-area">
                        <el-button class="start-btn start-gray" @click="useBuiltInYas" style="margin-bottom: 12px">
                            <div class="l">
                                <i-ep-cpu />
                            </div>
                            <div class="m">
                                <div class="t">内置 YAS 扫描</div>
                                <div class="d">直接进行屏幕识图扫描(需要 Win10+ 及管理员权限)</div>
                            </div>
                            <div class="r">
                                <i-ep-arrow-right />
                            </div>
                        </el-button>
                        <el-button class="start-btn start-gray" @click="useBuiltInIrminsul" style="margin-bottom: 12px">
                            <div class="l">
                                <i-ep-connection />
                            </div>
                            <div class="m">
                                <div class="t">内置 Irminsul 抓包</div>
                                <div class="d">启用内置的网络抓包插件 (需要 Win10+ 及管理员权限)</div>
                            </div>
                            <div class="r">
                                <i-ep-arrow-right />
                            </div>
                        </el-button>
                        <el-button class="start-btn start-gray" @click="selection = false; enable(true)">
                            <div class="l">
                                <i-ep-link />
                            </div>
                            <div class="m">
                                <div class="t">连接至外部插件</div>
                                <div class="d">连接到已经在运行的 YAS 或 Irminsul 进程</div>
                            </div>
                            <div class="r">
                                <i-ep-arrow-right />
                            </div>
                        </el-button>
                    </div>
                    </template>
                    <template v-else>
                    请选择扫描方式
                    <div class="absolute-area">
                        <el-button class="start-btn start-gray" @click="enableByType('yas')" style="margin-bottom: 12px">
                            <div class="l">
                                <i-ep-cpu />
                            </div>
                            <div class="m">
                                <div class="t">YAS 扫描</div>
                                <div class="d">通过屏幕识图扫描圣遗物（需要运行 YAS 辅助插件）</div>
                            </div>
                            <div class="r">
                                <i-ep-arrow-right />
                            </div>
                        </el-button>
                        <el-button class="start-btn start-gray" @click="enableByType('irminsul')">
                            <div class="l">
                                <i-ep-connection />
                            </div>
                            <div class="m">
                                <div class="t">Irminsul 抓包</div>
                                <div class="d">通过网络抓包获取圣遗物数据（无需操作游戏窗口）</div>
                            </div>
                            <div class="r">
                                <i-ep-arrow-right />
                            </div>
                        </el-button>
                    </div>
                    </template>
                </div>
            </div>

            <div v-else-if="loading">
                <div :class="$style.loader">
                    <div class="loader-animation">
                        <span class="cssload-loader"><span class="cssload-loader-inner"></span></span>
                    </div>
                    <div class="loader-text">正在连接辅助插件 {{ controls.length > 1 ? '(YAS/Irminsul)' : '' }}</div>
                </div>
            </div>
            <div v-else-if="notFound" class="not-found">
                <div class="title">
                    {{ needUpdate ? '您的辅助插件版本过低' : '自动操作需要辅助插件' }}
                    <small v-if="needUpdate">(v{{ version }})</small>
                </div>
                <div class="content">
                    <!-- YAS 模式: 原始 cocogoat-control 流程 -->
                    <template v-if="selectedType === 'yas'">
                        由于浏览器限制，自动操作无法在网页完成
                        <a class="dlink" :href="cocogoatControlDownloadUrl" target="_blank">
                            如果插件没有自动启动，请点击此处下载并运行辅助插件
                        </a>
                        <div style="margin-top: 8px; font-size: 13px; color: #ff4d4f; font-weight: bold">
                            首次运行或下载更新后，请务必「右键以管理员身份运行」以完成系统初始化。
                        </div>
                        <div style="margin-top: 8px; font-size: 12px; color: #f56c6c; line-height: 1.4; font-weight: bold">
                            * 注意：扫描功能仅支持 Windows 10 1903 及以上系统。
                        </div>
                        <div class="absolute-area">
                            <el-button v-if="needUpdate" class="start-btn start-gray" @click="enable(false)">
                                <div class="l">
                                    <i-ep-check />
                                </div>
                                <div class="m">
                                    <div class="t">我已更新并重新运行辅助插件</div>
                                    <div class="d">记得同意控制键鼠的权限申请</div>
                                </div>
                                <div class="r">
                                    <i-ep-arrow-right />
                                </div>
                            </el-button>
                            <el-alert
                                v-else
                                center
                                show-icon
                                title="正在等待辅助插件，启动后将自动连接..."
                                :closable="false"
                            >
                            </el-alert>
                        </div>
                    </template>
                    <!-- Irminsul / 其他模式 -->
                    <template v-else>
                        由于系统权限限制，网络抓包及自动操作需要辅助插件支持
                        <a class="dlink" :href="irminsulDownloadUrl" target="_blank">
                            点击此处下载并运行 Irminsul 辅助插件
                        </a>
                        <div style="margin-top: 10px; font-size: 13px; color: #666">
                            Irminsul 支持网络抓包，无需操作游戏窗口。请在<b>游戏关闭</b>的状态下启动插件，然后再启动游戏并进入世界，即可自动同步圣遗物。
                        </div>
                        <div style="margin-top: 8px; font-size: 13px; color: #ff4d4f; font-weight: bold">
                            首次运行或下载更新后，请务必「右键以管理员身份运行」以完成系统初始化。
                        </div>
                        <div style="margin-top: 8px; font-size: 12px; color: #999; line-height: 1.4">
                            * 程序路径将被登记在系统中。如果后续移动了文件位置导致浏览器无法自动唤起，请在新位置重新以管理员权限运行一次即可。
                        </div>
                        <div style="margin-top: 8px; font-size: 12px; color: #f56c6c; line-height: 1.4; font-weight: bold">
                            * 注意：扫描功能仅支持 Windows 10 1903 及以上系统。
                        </div>
                        <div class="absolute-area">
                            <el-button v-if="isTauri" class="start-btn start-gray" @click="selection = true">
                                <div class="l">
                                    <i-ep-back />
                                </div>
                                <div class="m">
                                    <div class="t">返回方案选择</div>
                                    <div class="d">切换至内置扫描方案</div>
                                </div>
                                <div class="r">
                                    <i-ep-arrow-right />
                                </div>
                            </el-button>
                            <el-button class="start-btn start-gray" @click="enable(true)">
                                <div class="l">
                                    <i-ep-check />
                                </div>
                                <div class="m">
                                    <div class="t">
                                        {{ needUpdate ? '我已更新辅助插件' : '我已下载并准备就绪' }}
                                    </div>
                                    <div class="d">点击将尝试自动唤起并连接插件</div>
                                </div>
                                <div class="r">
                                    <i-ep-arrow-right />
                                </div>
                            </el-button>
                        </div>
                    </template>
                </div>
            </div>
            <div v-else-if="denied || gameNotFound" class="not-found">
                <div class="title">{{ denied ? '您已拒绝辅助插件的权限申请' : '未找到可用的原神游戏窗口' }}</div>
                <div class="content">
                    <div v-if="denied">
                        由于浏览器限制，自动操作无法在网页完成<br />
                        模拟键鼠操作需要您运行辅助插件并同意权限申请
                    </div>
                    <div v-else>
                        自动操仅支持原神PC客户端<br />
                        请重新检查是否启动原神
                    </div>
                    <div class="absolute-area">
                        <el-button class="start-btn start-gray" @click="enable(false)">
                            <div class="l">
                                <i-ep-check />
                            </div>
                            <div class="m">
                                <div class="t">点击重试</div>
                                <div class="d">记得同意控制键鼠的权限申请</div>
                            </div>
                            <div class="r">
                                <i-ep-arrow-right />
                            </div>
                        </el-button>
                    </div>
                </div>
            </div>
        </div>
    </div>
</template>

<script>
// import { ref, defineComponent, toRef, onMounted } from '@vue/composition-api';
// format: x.x.x
import { ref, defineComponent, toRef, onMounted, onBeforeUnmount } from 'vue';
import { ElNotification } from 'element-plus';

const IRMINSUL_METADATA_URL = 'https://gitee.com/a1803233552/genshin-artifact-updater/raw/main/irminsul.json';
const IRMINSUL_FALLBACK_DOWNLOAD_URL = 'https://gitee.com/a1803233552/genshin-artifact-updater/releases/download/irminsul0.2.1/irminsul.exe';
const COCOGOAT_CONTROL_DOWNLOAD_URL = 'https://gitee.com/a1803233552/genshin-artifact-updater/releases/download/cocogoat-control/cocogoat-control.exe';

async function fetchIrminsulMetadata() {
    const separator = IRMINSUL_METADATA_URL.includes('?') ? '&' : '?';
    const response = await fetch(`${IRMINSUL_METADATA_URL}${separator}t=${Math.floor(Date.now() / 3600000)}`, {
        cache: 'no-store',
    });
    if (!response.ok) {
        throw new Error(`HTTP ${response.status}`);
    }
    const metadata = await response.json();
    let downloadUrl;
    try {
        downloadUrl = new URL(metadata?.url);
    } catch (error) {
        throw new Error('Irminsul 下载地址无效');
    }
    if (
        !metadata ||
        typeof metadata.version !== 'string' ||
        !/^\d+\.\d+\.\d+(?:-[0-9A-Za-z.-]+)?$/.test(metadata.version) ||
        downloadUrl.protocol !== 'https:' ||
        downloadUrl.hostname !== 'gitee.com' ||
        downloadUrl.pathname !== '/a1803233552/genshin-artifact-updater/releases/download/irminsul-latest/irminsul.exe'
    ) {
        throw new Error('Irminsul 更新元数据格式无效');
    }
    return metadata;
}

export function versionCompare(a, b) {
    const aParts = a.split('.');
    const bParts = b.split('.');
    const len = Math.max(aParts.length, bParts.length);
    for (let i = 0; i < len; i++) {
        const aPart = parseInt(aParts[i], 10);
        const bPart = parseInt(bParts[i], 10);
        if (aPart === bPart) {
            continue;
        }
        if (aPart === undefined) {
            return -1;
        }
        if (bPart === undefined) {
            return 1;
        }
        return aPart - bPart > 0 ? 1 : -1;
    }
    return 0;
}

export default defineComponent({
    props: {
        controls: {
            type: Array,
            required: true,
        },
    },
    emits: ['done'],
    setup(props, { emit }) {
        const controls = toRef(props, 'controls');
        const loading = ref(true);
        const notFound = ref(false);
        const denied = ref(false);
        const gameNotFound = ref(false);
        const needUpdate = ref(false);
        const version = ref('');
        let destroyed = false;
        const activeControl = ref(null);
        const isTauri = ref(typeof window !== 'undefined' && (window.__TAURI__ || navigator.userAgent?.toLowerCase().includes('tauri')));
        const selection = ref(true);
        const selectedType = ref(null);
        const waiting = ref(false);
        const irminsulDownloadUrl = ref(IRMINSUL_FALLBACK_DOWNLOAD_URL);
        let irminsulMetadataPromise = null;
        const getIrminsulMetadata = () => {
            if (!irminsulMetadataPromise) {
                irminsulMetadataPromise = fetchIrminsulMetadata().catch((error) => {
                    console.warn('[irminsul] 获取更新元数据失败，将跳过版本提示', error);
                    return null;
                });
            }
            return irminsulMetadataPromise;
        };
        onBeforeUnmount(() => {
            destroyed = true;
        });
        const useBuiltInYas = () => {
            emit('done', { hwnd: -1, control: null });
        };
        const useBuiltInIrminsul = async () => {
            if (isChecking) return;
            try {
                const { invoke } = await import('@tauri-apps/api/tauri');
                loading.value = true;
                notFound.value = false;
                selection.value = false;
                
                await invoke('run_irminsul');
                // 启动后等待 5 秒，确保进程初始化及 UAC 流程处理
                setTimeout(() => {
                    enable(false); // 此处不需要 force=true，因为我们已经手动启动了
                }, 5000);
            } catch (e) {
                console.error(e);
                loading.value = false;
                selection.value = true;
                alert('启动内置 Irminsul 失败: ' + (e.message || e));
            }
        };
        const enableByType = (type) => {
            selectedType.value = type;
            selection.value = false;
            waiting.value = false;
            enable(true);
        };
        let isChecking = false;
        const enable = async (force = false) => {
            if (destroyed || (isChecking && !force)) return;

            isChecking = true;
            // YAS 模式 (Web): 使用原始的 cocogoat-control 自动轮询流程
            if (selectedType.value === 'yas' && !isTauri.value) {
                const yasControl = controls.value.find(c => c.type === 'yas');
                if (!yasControl) { isChecking = false; return; }

                if (!waiting.value) loading.value = true;
                denied.value = false;

                let alive = await yasControl.check();
                if (!alive && !waiting.value) await yasControl.launch();
                alive = await yasControl.check();

                if (!alive) {
                    console.log('[webcontrol] ping timeout');
                    waiting.value = true;
                    notFound.value = true;
                    loading.value = false;
                    needUpdate.value = false;
                    isChecking = false;
                    setTimeout(enable, 2000);
                    return;
                } else if (versionCompare(yasControl.version, '1.2.5') < 0) {
                    needUpdate.value = true;
                    notFound.value = true;
                    loading.value = false;
                    version.value = yasControl.version;
                    isChecking = false;
                    return;
                } else {
                    needUpdate.value = false;
                    try {
                        loading.value = true;
                        const authorized = await yasControl.authorize();
                        if (authorized) {
                            let windows = await yasControl.listWindows();
                            windows = windows.filter(
                                (w) => w.title.includes('原神') || w.title.toLowerCase().includes('genshin'),
                            );
                            if (windows.length === 0) {
                                notFound.value = false;
                                loading.value = false;
                                gameNotFound.value = true;
                                isChecking = false;
                                return;
                            }
                            emit('done', { hwnd: windows[0].hWnd, control: yasControl });
                        } else {
                            console.log('denied');
                            denied.value = true;
                        }
                        notFound.value = false;
                    } catch (e) {
                        notFound.value = true;
                        console.log(e);
                    }
                }
                loading.value = false;
                isChecking = false;
                return;
            }

            // Irminsul / Tauri / 其他模式: 保持当前逻辑            // 如果是用户手动点击“我已准备就绪”，显示加载中
            if (force) {
                loading.value = true;
                notFound.value = false;
                selection.value = false;
            }
            denied.value = false;

            try {
                let aliveControl = null;
                // 1. 先探测当前是否有已运行的实例
                const controlsToCheck = selectedType.value
                    ? controls.value.filter(c => c.type === selectedType.value)
                    : controls.value;
                for (const c of controlsToCheck) {
                    if (await c.check()) {
                        aliveControl = c;
                        if (c.type === 'irminsul') break; 
                    }
                }

                // 2. 如果没找到运行中的，且是 Web 端强制触发，则尝试协议唤起
                if (!aliveControl && force && !isTauri.value) {
                    const targetType = selectedType.value || 'irminsul';
                    const target = controls.value.find((c) => c.type === targetType);
                    if (target) {
                        await target.launch();
                        await new Promise((r) => setTimeout(r, 2000));
                        if (await target.check()) {
                            aliveControl = target;
                        }
                    }
                }

                // 3. 再次确认控制权
                if (!aliveControl) {
                    console.log('[webcontrol] no plugin active');
                    notFound.value = true;
                    loading.value = false;
                    if (!selectedType.value) {
                        selection.value = true;
                    }
                    return;
                }
                
                // 4. 插件已在线，进入授权和窗口检查流程
                const w = aliveControl;
                activeControl.value = w;

                // Irminsul 版本更新提示（远端元数据失败时跳过，不影响正常流程）
                if (w.type === 'irminsul' && w.version) {
                    const metadata = await getIrminsulMetadata();
                    if (metadata) {
                        irminsulDownloadUrl.value = metadata.url;
                        if (versionCompare(w.version, metadata.version) < 0) {
                            ElNotification({
                                title: 'Irminsul 有新版本',
                                dangerouslyUseHTMLString: true,
                                message: `当前版本: v${w.version}，最新版本: v${metadata.version}<br/><a href="${metadata.url}" target="_blank" rel="noopener noreferrer" style="color: #409eff; text-decoration: underline;">点击下载更新</a>`,
                                type: 'warning',
                                duration: 0,
                            });
                        }
                    }
                }

                if (w.type !== 'irminsul' && versionCompare(w.version, '1.2.5') < 0) {
                    needUpdate.value = true;
                    notFound.value = true;
                    loading.value = false;
                    version.value = w.version;
                    return;
                } else {
                    needUpdate.value = false;
                    // 必须先获取授权
                    const authorized = await w.authorize();
                    if (authorized) {
                        let windows = await w.listWindows();
                        if (w.type !== 'irminsul') {
                            windows = windows.filter(
                                (w) => w.title.includes('原神') || w.title.toLowerCase().includes('genshin'),
                            );
                        }
                        // 校验插件返回的窗口信息，确保插件环境正常
                        if (windows.length === 0 && w.type !== 'irminsul') {
                            notFound.value = false;
                            loading.value = false;
                            gameNotFound.value = true;
                            return;
                        }
                        emit('done', { hwnd: windows[0]?.hWnd || -1, control: w });
                    } else {
                        console.log('denied');
                        denied.value = true;
                        loading.value = false;
                    }
                    notFound.value = false;
                }
            } catch (e) {
                console.error(e);
                notFound.value = true;
                loading.value = false;
            } finally {
                isChecking = false;
                // 注意：如果 emit('done') 了，组件通常会被父组件卸载，这里的 loading 变更没关系
            }
        };
        onMounted(() => {
            loading.value = false;
            getIrminsulMetadata().then((metadata) => {
                if (metadata) irminsulDownloadUrl.value = metadata.url;
            });
        });
        return {
            loading,
            notFound,
            enable,
            denied,
            gameNotFound,
            needUpdate,
            version,
            isTauri,
            selection,
            selectedType,
            useBuiltInYas,
            useBuiltInIrminsul,
            enableByType,
            irminsulDownloadUrl,
            cocogoatControlDownloadUrl: COCOGOAT_CONTROL_DOWNLOAD_URL,
        };
    },
});
</script>

<style lang="scss" module>
.client {
    padding-top: 10vh;
    :global {
        .client-content {
            min-height: 250px;
            position: relative;
            padding-bottom: 20px;
            .absolute-area {
                margin-top: 20px;
            }
        }
        .not-found {
            .title {
                font-size: 23px;
                margin-bottom: 10px;
            }

            a {
                color: #555;
                text-decoration: none;
                &.dlink {
                    margin-top: 8px;
                    display: block;
                    color: #0068b7;
                }
            }
        }
    }
}
.loader {
    width: 200px;
    color: #666;
    text-align: center;
    font-size: 14px;
    margin: 0 auto;
    padding-top: 50px;
    :global {
        .loader-text {
            padding-top: 15px;
        }
        .cssload-loader {
            display: block;
            margin: 0 auto;
            width: 30px;
            height: 30px;
            position: relative;
            border: 3px solid #333;
            &:local {
                animation: scanner-cssload-loader 2.3s infinite ease;
            }
        }
        .cssload-loader-inner {
            vertical-align: top;
            display: inline-block;
            width: 100%;
            background-color: #333;
            &:local {
                animation: scanner-cssload-loader-inner 2.3s infinite ease-in;
            }
        }
    }
}
@keyframes scanner-cssload-loader {
    0% {
        transform: rotate(0deg);
    }

    25% {
        transform: rotate(180deg);
    }

    50% {
        transform: rotate(180deg);
    }

    75% {
        transform: rotate(360deg);
    }

    100% {
        transform: rotate(360deg);
    }
}
@keyframes scanner-cssload-loader-inner {
    0% {
        height: 0%;
    }

    25% {
        height: 0%;
    }

    50% {
        height: 100%;
    }

    75% {
        height: 100%;
    }

    100% {
        height: 0%;
    }
}
</style>
