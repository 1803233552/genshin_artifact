/**
 * CutoffAlgo3 并行 Web Worker 管理器
 *
 * 用法:
 *   import { optimizeParallel } from './optimize_artifact_parallel'
 *   const results = await optimizeParallel(optimizeConfig, artifacts, { workerCount: 4 })
 *
 * 原理:
 *   将圣遗物搜索空间划分为 N 个独立的任务块，分配给 N 个 Web Worker 并行执行。
 *   每个 Worker 加载独立的 WASM 实例，处理自己的任务范围，最后合并结果取 Top-K。
 *
 *   典型加速比: 在 4 核 CPU 上约 3-4x, 8 核约 5-7x (受限于任务均匀性和 warm-up 开销)
 */

/**
 * @param {object} optimizeConfig - 优化配置 (character, weapon, target_function, constraint, etc.)
 * @param {Array} artifacts - 圣遗物数据数组
 * @param {object} options
 * @param {number} [options.workerCount] - Worker 数量, 默认为 navigator.hardwareConcurrency 或 4
 * @param {number} [options.topK=100] - 返回的最优结果数量
 * @returns {Promise<Array>} - Top-K 优化结果, 按 value 降序排列
 */
export async function optimizeParallel(optimizeConfig, artifacts, options = {}) {
    const workerCount = options.workerCount || navigator.hardwareConcurrency || 4
    const topK = options.topK || 100

    // 修改配置使用 AStarV2 算法
    const config = {
        ...optimizeConfig,
        algorithm: "AStarV2"
    }

    // 创建 Workers
    const workers = []
    const readyPromises = []

    for (let i = 0; i < workerCount; i++) {
        const worker = new Worker(
            new URL('./optimize_artifact_worker.js', import.meta.url),
            { type: 'module' }
        )

        const readyPromise = new Promise((resolve) => {
            const handler = (e) => {
                if (e.data.type === 'ready') {
                    worker.removeEventListener('message', handler)
                    resolve()
                }
            }
            worker.addEventListener('message', handler)
        })

        workers.push(worker)
        readyPromises.push(readyPromise)
    }

    // 等待所有 Worker 加载 WASM 完成
    await Promise.all(readyPromises)

    // 分发任务给每个 Worker
    const resultPromises = workers.map((worker, i) => {
        return new Promise((resolve, reject) => {
            worker.onmessage = (e) => {
                if (e.data.type === 'results') {
                    resolve(e.data.data.results)
                } else if (e.data.type === 'error') {
                    reject(new Error(e.data.message))
                }
            }
            worker.onerror = reject

            worker.postMessage({
                optimizeConfig: config,
                artifacts,
                workerId: i,
                workerCount,
            })
        })
    })

    // 等待所有 Worker 完成
    let allResults
    try {
        const partialResults = await Promise.all(resultPromises)
        // 合并所有 Worker 的结果
        allResults = partialResults.flat()
    } finally {
        // 终止所有 Worker
        workers.forEach(w => w.terminate())
    }

    // 排序并取 Top-K
    allResults.sort((a, b) => b.value - a.value)

    // 去重 (相同圣遗物组合)
    const seen = new Set()
    const deduplicated = []
    for (const result of allResults) {
        const key = [result.flower, result.feather, result.sand, result.goblet, result.head]
            .sort()
            .join(',')
        if (!seen.has(key)) {
            seen.add(key)
            deduplicated.push(result)
        }
        if (deduplicated.length >= topK) break
    }

    // 重新计算 ratio
    const maxValue = deduplicated.length > 0 ? deduplicated[0].value : 1
    for (const r of deduplicated) {
        r.ratio = r.value / maxValue
    }

    return deduplicated
}
