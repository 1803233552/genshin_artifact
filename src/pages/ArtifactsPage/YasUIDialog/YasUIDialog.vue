<template>
    <el-dialog
        title="使用YAS WebUI扫描圣遗物"
        :model-value="visible"
        width="80%"
        @update:modelValue="$emit('update:visible', $event)"
    >
        <div v-if="win7">
            <el-alert type="error" center show-icon :closable="false" title="当前系统版本过低">
                扫描功能（YAS/Irminsul）仅支持 Windows 10 及以上系统。Windows 7 由于系统 API 限制无法运行。
                <br /><br />
            </el-alert>
        </div>
        <div v-else :class="$style.webcapturer">
            <client-comp v-if="visible && !connected" :controls="controls" @done="onConnected" />
            <div v-if="connected" :class="[$style.uimain, step === 4 ? $style.uifull : '']">
                <div v-if="step === 2">
                    <el-progress type="circle" :percentage="statusProgress"></el-progress>
                    <br />
                    <div class="progress-text">
                        <div v-if="control" style="font-weight: bold; margin-bottom: 5px">
                            已连接: {{ control.type === 'irminsul' ? 'Irminsul 网络抓包' : '原神辅助插件' }}
                        </div>
                        {{ statusText }}
                    </div>
                </div>
                <div v-if="step === 3">
                    <el-form>
                        <el-form-item label="最小等级">
                            <el-input-number v-model="form['min-level']" placeholder="请输入最小等级" />
                        </el-form-item>
                        <el-form-item label="最小星级">
                            <el-input-number v-model="form['min-star']" placeholder="请输入最小星级" />
                        </el-form-item>
                        <el-form-item :label="control?.type === 'irminsul' ? '数据补全' : '扫描数量'">
                            <template v-if="control?.type === 'irminsul'">
                                <el-checkbox v-model="form['fake-4th']">补全5星圣遗物未激活词条</el-checkbox>
                            </template>
                            <template v-else>
                                <el-input-number v-model="form['number']" placeholder="请输入扫描数量" />
                                <br />
                                <small>0为无限制</small>
                            </template>
                        </el-form-item>
                        <div>
                            <el-checkbox v-model="importDeleteUnseen" style="margin-top: 12px"
                                >删除不存在的圣遗物</el-checkbox
                            >
                            <el-checkbox v-if="control?.type !== 'irminsul'" v-model="importBackupKumiDir" style="margin-top: 12px"
                                >备份“游戏中导入”收藏夹</el-checkbox>
                        </div>
                        <el-button class="start-btn start-gray" @click="startScan">
                            <div class="l">
                                <i-ep-check />
                            </div>
                            <div class="m">
                                <div class="t">{{ control?.type === 'irminsul' ? '开始抓包' : '开始扫描' }}</div>
                                <div class="d">{{ control?.type === 'irminsul' ? '点击后将自动开始网络监听...' : '点击后YAS将自动运行...' }}</div>
                            </div>
                            <div class="r">
                                <i-ep-arrow-right />
                            </div>
                        </el-button>
                        <el-divider v-if="control?.type === 'irminsul'">或</el-divider>
                        <el-button class="start-btn start-gray" @click="importFromClipboard">
                            <div class="l">
                                <i-ep-document-copy />
                            </div>
                            <div class="m">
                                <div class="t">读取剪贴板</div>
                                <div class="d">从剪贴板直接导入复制的 JSON 数据</div>
                            </div>
                            <div class="r">
                                <i-ep-arrow-right />
                            </div>
                        </el-button>
                    </el-form>
                </div>
                <div v-if="step === 4" style="width: 100%; height: 100%">
                    <div v-if="control?.type === 'irminsul'" :class="$style.irminsulHeader">
                        <div v-if="polling" style="display: flex; align-items: center; justify-content: center">
                            <span style="margin-right: 15px">已抓取: <b>{{ artifactCount }}</b> 个圣遗物</span>
                            <el-button type="primary" @click="polling = false">停止抓包并导入</el-button>
                        </div>
                        <div v-else>
                            抓取完成，共 {{ artifactCount }} 个圣遗物。
                        </div>
                    </div>
                    <textarea
                        ref="outputArea"
                        class="output"
                        :style="control?.type === 'irminsul' ? 'top: 50px; height: calc(100% - 50px)' : ''"
                        :value="output.join('\n')"
                        readonly
                    />
                </div>
            </div>
        </div>
    </el-dialog>
</template>

<script>
import ClientComp from './Client';
import { CocogoatWebControl, IrminsulControl } from './webcontrol';
import { importMonaJson } from '@util/artifacts';
import { ElMessage } from 'element-plus';

const isTauriRuntime = () => {
    if (typeof window === 'undefined') return false;
    if (window.__TAURI__ || window['__TAURI_INTERNALS__'] || window['__TAURI_IPC__']) return true;
    return typeof navigator !== 'undefined' && navigator.userAgent?.includes('Tauri');
};
const delay = (ms) => new Promise((resolve) => setTimeout(resolve, ms));
export default {
    components: {
        ClientComp,
    },
    props: {
        visible: {
            type: Boolean,
        },
    },
    emits: ['update:visible'],
    data() {
        const isTauri = isTauriRuntime();
        return {
            isTauri,
            controls: [new IrminsulControl(), new CocogoatWebControl()],
            control: null,
            connected: false,
            step: 1,
            statusText: '正在检查更新...',
            statusProgress: 0,
            form: {
                'min-level': 0,
                'min-star': 4,
                number: 0,
                'fake-4th': true,
            },
            output: [],
            artifactCount: 0,
            polling: false,
            importDeleteUnseen: false,
            importBackupKumiDir: false,
            hwnd: -1,
            win7: navigator.userAgent.includes('NT 6'),
            tauriListeners: [],
        };
    },
    watch: {
        visible(val) {
            if (val) {
                this.output = [];
                this.artifactCount = 0;
                this.polling = false;
                this.step = 1;

                if (this.isTauri) {
                    // 在 Tauri 下，我们也保持 connected 为 false，让用户在 Client.vue 中选择
                    this.connected = false;
                    this.control = null;
                } else if (this.control) {
                    this.connected = !!this.control.ws;
                    this.step = this.connected ? 2 : 1;
                }
            }
        },
        step(val) {
            if (val === 2) {
                if (this.control) {
                    this.loopForUpdate();
                } else {
                    this.step = 3;
                }
            }
        },
        output: {
            async handler(val) {
                await this.$nextTick();
                if (this.$refs.outputArea) {
                    this.$refs.outputArea.scrollTop = this.$refs.outputArea.scrollHeight;
                }
            },
            deep: true,
        },
    },
    beforeUnmount() {
        if (this.isTauri) {
            this.cleanupTauriListeners();
        }
    },
    methods: {
        onConnected({ hwnd, control }) {
            this.connected = true;
            this.step = 2;
            this.hwnd = hwnd;
            this.control = control;
        },
        async importFromClipboard() {
            try {
                const text = (await navigator.clipboard.readText()) || '';
                const trimmedText = text.trim();
                
                if (!trimmedText) {
                    ElMessage.error('剪贴板中没有内容');
                    return;
                }

                if (!trimmedText.startsWith('{') && !trimmedText.startsWith('[')) {
                    ElMessage.error('剪贴板内容似乎不是有效的 JSON 格式');
                    return;
                }

                let data = null;
                try {
                    data = JSON.parse(trimmedText);
                } catch (e) {
                    ElMessage.error(`解析 JSON 失败: ${e.message}`);
                    return;
                }

                // 简单的格式校验，确保包含典型的圣遗物字段或 mona 格式特征
                const isArray = Array.isArray(data);
                const hasArtifacts = data && (data.artifacts || (isArray && data.length > 0 && (data[0].set || data[0].setName)));
                
                if (!hasArtifacts) {
                    ElMessage.error('JSON 内容不符合圣遗物数据格式 (Mona/GOOD/Yas)');
                    return;
                }

                const result = importMonaJson(data, this.importDeleteUnseen, this.importBackupKumiDir);
                ElMessage.success(`导入完成：新增 ${result.add}，更新 ${result.upgrade}，跳过 ${result.skip}，删除 ${result.remove}`);
                this.$emit('update:visible', false);
            } catch (err) {
                ElMessage.error(`读取剪贴板失败: ${err.message || err}`);
                console.error('Clipboard import error:', err);
            }
        },
        cleanupTauriListeners() {
            this.tauriListeners.forEach((off) => {
                try {
                    off();
                } catch (e) {
                    console.warn('unlisten failed', e);
                }
            });
            this.tauriListeners = [];
        },
        buildCliArgs() {
            // YAS 不支持 fake-4th 参数，过滤掉
            const yasSupportedKeys = ['min-level', 'min-star', 'number'];
            return Object.keys(this.form)
                .filter((key) => yasSupportedKeys.includes(key))
                .reduce((acc, key) => {
                    if (this.form[key] === 0 && key !== 'number') return acc;
                    return acc + `--${key} ${this.form[key]} `;
                }, '')
                .trim();
        },
        async startScan() {
            this.step++;
            this.output = [];
            if (!this.control && this.isTauri) {
                await this.startScanViaTauri();
                return;
            }
            if (!this.control) {
                this.output.push('[YAS ERR!] 控制器未初始化');
                return;
            }
            if (this.control.type === 'irminsul') {
                this.output.push('[Irminsul STAT] 正在从网络流量监听圣遗物数据...');
                this.output.push('[Irminsul STAT] 请确保原神关闭，然后重新启动原神并登陆。');
                this.output.push('[Irminsul STAT] 监听中，您可以随时点击【停止抓包并导入】开始处理数据。');
                
                this.polling = true;
                this.artifactCount = 0;
                let lastCount = 0;
                let stableTicks = 0;
                while (this.polling && this.visible) {
                    try {
                        const status = await this.control.status();
                        if (status) {
                            this.artifactCount = status.artifact_count;
                            if (this.artifactCount > 0) {
                                if (this.artifactCount === lastCount) {
                                    stableTicks++;
                                } else {
                                    stableTicks = 0;
                                }
                                lastCount = this.artifactCount;
                                if (stableTicks >= 2) {
                                    this.output.push(`[Irminsul STAT] 数据抓取完成 (共 ${this.artifactCount} 个)，正在自动停止并导入...`);
                                    this.polling = false;
                                    break;
                                }
                            }
                        }
                    } catch (e) {
                        console.warn('Status poll failed', e);
                    }
                    await delay(1000);
                }

                if (!this.visible) return;

                this.output.push(`[Irminsul STAT] 正在导出抓取的 ${this.artifactCount} 个圣遗物...`);
                try {
                    const res = await this.control.export({
                        min_artifact_level: this.form['min-level'],
                        min_artifact_rarity: this.form['min-star'],
                        fake_initialize_4th_line: this.form['fake-4th'],
                    });
                    if (res.success && res.data) {
                        const data = JSON.parse(res.data);
                        const artCount = Array.isArray(data.artifacts) ? data.artifacts.length : 0;
                        const charCount = Array.isArray(data.characters) ? data.characters.length : 0;
                        const weapCount = Array.isArray(data.weapons) ? data.weapons.length : 0;
                        this.output.push(`[Irminsul STAT] GOOD 数据：${artCount} 圣遗物, ${charCount} 角色, ${weapCount} 武器`);
                        if (artCount === 0 && this.artifactCount > 0) {
                            this.output.push(`[Irminsul WARN] 抓包监测到 ${this.artifactCount} 个圣遗物，但导出为 0。可能原因：`);
                            this.output.push(`[Irminsul WARN]   1. Irminsul 的游戏数据库过旧，请尝试更新 Irminsul 后重试`);
                            this.output.push(`[Irminsul WARN]   2. 检查 Irminsul 日志文件获取详细诊断信息`);
                            this.output.push(`[Irminsul WARN]   3. Irminsul 暂不可用，您可以尝试使用 YAS 进行扫描`);
                        }
                        const result = importMonaJson(data, this.importDeleteUnseen, this.importBackupKumiDir);
                        this.output.push(`[Irminsul DONE] 导入完成：新增 ${result.add}，更新 ${result.upgrade}，跳过 ${result.skip}，删除 ${result.remove}`);
                        // 任务完成后退出 headless 模式的进程
                        await this.control.exit();
                    } else {
                        this.output.push(`[Irminsul ERR!] ${res.error || '导出失败'}`);
                    }
                } catch (e) {
                    this.output.push(`[Irminsul ERR!] ${e.message}`);
                }
                return;
            }
            this.control.ev.removeAllListeners('yas');
            this.control.ev.removeAllListeners('yas-output');
            this.control.ev.on('yas', async (data) => {
                this.output.push(`[YAS STAT] ${data}`);
                if (data === 'exit') {
                    this.output.push(`[YAS PROG] 正在获取圣遗物数据...`);
                    const res = await this.control.client.get('/api/yas');
                    if (res instanceof Error) {
                        this.output.push(`[YAS ERR!] 获取圣遗物数据失败，错误详情如下：\n${res.message}`);
                    } else {
                        const yasJson = res.data;
                        try {
                            const result = importMonaJson(yasJson, this.importDeleteUnseen, this.importBackupKumiDir);
                            this.output.push(`[YAS DONE] 圣遗物扫描完成：新增 ${result.add}，更新 ${result.upgrade}，跳过 ${result.skip}，删除 ${result.remove}`);
                        } catch (e) {
                            this.output.push(`[YAS ERR!] 导入圣遗物数据失败，错误详情如下：\n${res.message}`);
                        }
                    }
                }
            });
            this.control.ev.on('yas-output', (data) => {
                this.output.push(data);
            });
            if (this.hwnd > -1) {
                await this.control.activateWindow(this.hwnd);
            }
            this.control.wsInvoke('POST', '/api/yas', '', {
                argv: this.buildCliArgs(),
            });
        },
        async startScanViaTauri() {
            this.cleanupTauriListeners();
            try {
                const [{ listen }, { invoke }] = await Promise.all([
                    import('@tauri-apps/api/event'),
                    import('@tauri-apps/api/tauri'),
                ]);

                const unlistenOutput = await listen('yas-output', (event) => {
                    if (typeof event.payload === 'string') {
                        this.output.push(event.payload);
                    }
                });
                const unlistenStatus = await listen('yas', (event) => {
                    if (event.payload === 'exit') {
                        this.output.push(`[YAS PROG] 正在整理识别结果...`);
                    }
                });
                this.tauriListeners = [unlistenOutput, unlistenStatus];

                this.output.push('[YAS STAT] started');
                const result = await invoke('run_yas_artifact', {
                    argv: this.buildCliArgs(),
                });
                const importResult = importMonaJson(result, this.importDeleteUnseen, this.importBackupKumiDir);
                this.output.push(`[YAS DONE] 圣遗物扫描完成：新增 ${importResult.add}，更新 ${importResult.upgrade}，跳过 ${importResult.skip}，删除 ${importResult.remove}`);
            } catch (err) {
                const message = err?.message || err;
                this.output.push(`[YAS ERR!] ${message}`);
            } finally {
                this.cleanupTauriListeners();
            }
        },
        async loopForUpdate() {
            if (this.control && this.control.type === 'irminsul') {
                this.step = 3;
                return;
            }
            const msglist = {
                started: '正在检查更新...[0]',
                prechecking: '正在检查更新...[1]',
                prehashing: '正在检查更新...[2]',
                prechecksum: '正在检查更新...[3]',
                downloading: '正在下载更新...',
                checksum: '正在校验更新...',
                done: '更新完成',
                noupdate: '没有更新',
            };
            const res = await this.control.wsInvoke('POST', '/api/upgrade/yas');
            if (res.status === 201) {
                while (1) {
                    const {
                        body: { total, downloaded, msg },
                    } = await this.control.wsInvoke('GET', '/api/upgrade/yas');
                    if (msg === 'done' || msg === 'noupdate') {
                        this.statusText = msglist[msg] || msg;
                        this.statusProgress = 100;
                        await delay(500);
                        this.step = 3;
                        break;
                    } else {
                        const percent = Math.floor((downloaded / total) * 100) || 0;
                        this.statusProgress = percent;
                        if (msglist[msg]) {
                            this.statusText = msglist[msg] + '  ' + percent + '%';
                        } else {
                            this.statusText = 'ERROR: ' + msg;
                            await delay(2000);
                            this.step = 3;
                            break;
                        }
                    }
                    await delay(80);
                }
            } else {
                this.step = 3;
            }
        },
    },
};
</script>

<style lang="scss" module>
.webcapturer {
    text-align: center;
    :global {
        .output {
            width: 100%;
            box-sizing: border-box;
            font-family: Consolas, Monaco, Microsoft Yahei, monospace;
            color: #666;
            position: absolute;
            top: 65px;
            left: 0;
            right: 0;
            bottom: 0;
            height: 100%;
            border: 0;
            padding: 20px;
            border-top: 1px solid #eee;
            resize: none;
            overflow-y: scroll;
        }
        .start-btn {
            margin-top: 10px;
            height: 60px;
            text-align: left;
            font-size: 16px;
            transition: all 0.3s;
            width: 490px;
            max-width: 95%;
            box-sizing: border-box;
            &:hover {
                transform: translateY(-5px);
            }
            &.start-gray {
                --el-button-hover-text-color: #333;
                --el-button-hover-border-color: #aaa;
                --el-button-hover-bg-color: #fafafa;
            }
            & > span {
                display: flex;
                width: 100%;
                height: 100%;
                justify-content: flex-start;
            }

            .r {
                opacity: 0.8;
                svg {
                    font-size: 18px;
                    padding-top: 6px;
                }
            }

            .m {
                flex-grow: 1;
            }

            .l svg {
                width: 40px;
                height: 30px;
                padding-right: 10px;
                font-size: 30px;
                padding-top: 5px;
            }

            .d {
                font-size: 12px;
                margin-top: 3px;
                opacity: 0.8;
            }
        }
    }
}
.uimain {
    min-height: calc(10vh + 250px);
    display: flex;
    align-items: center;
    justify-content: center;
}
.uifull {
    display: block !important;
    position: relative;
    height: 500px;
}
.irminsulHeader {
    position: absolute;
    top: 0;
    left: 0;
    right: 0;
    height: 50px;
    background: #f8f9fa;
    display: flex;
    align-items: center;
    justify-content: center;
    z-index: 10;
    border-bottom: 1px solid #eee;
}
</style>
