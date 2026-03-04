/**
 * CutoffAlgo3 并行 Worker 脚本
 *
 * 每个 Worker 加载独立的 WASM 实例，处理分配给自己的任务范围。
 * 通过 workerCount 和 workerId 参数来划分搜索空间。
 */
async function init_wasm_in_worker() {
    const mona = await import("mona")

    self.onmessage = function (e) {
        try {
            const { optimizeConfig, artifacts, workerId, workerCount } = e.data

            // 将 worker 信息注入到配置中
            // CutoffAlgo3 会根据 worker_id 和 worker_count 只处理对应的 task 范围
            const config = {
                ...optimizeConfig,
                algorithm: "AStarV2",
                worker_id: workerId || 0,
                worker_count: workerCount || 1,
            }

            const results = mona.OptimizeSingleWasm.optimize(config, artifacts)

            self.postMessage({
                type: "results",
                data: {
                    results
                }
            })
        } catch (error) {
            self.postMessage({
                type: "error",
                message: error.toString()
            })
        }
    }

    self.postMessage({
        type: "ready"
    })
}

init_wasm_in_worker()
