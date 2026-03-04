/**
 * Parallel optimization using multiple Web Workers.
 *
 * Each worker loads an independent WASM instance and processes a slice of the
 * task space (determined by worker_id / worker_count). Results are merged and
 * deduplicated on the main thread.
 */
export function wasmSingleOptimizeParallel(optimizeConfig, artifacts, timeout = 600000) {
    // Use physical core count: for compute-bound WASM, hyper-threading adds ~0-10%
    // benefit but doubles initialization overhead (each worker loads WASM + computes heuristics).
    // ceiling(logicalCores / 2) gives physical core count for SMT CPUs.
    const logicalCores = navigator.hardwareConcurrency || 4
    const workerCount = Math.max(1, Math.ceil(logicalCores / 2))
    const topK = 100

    return new Promise((resolve, reject) => {
        const timer = setTimeout(() => {
            cleanup()
            reject("计算超时")
        }, timeout)

        const workers = []
        const readyCount = { value: 0 }
        const resultChunks = []
        let doneCount = 0
        let hasErrored = false

        function cleanup() {
            clearTimeout(timer)
            workers.forEach(w => w.terminate())
        }

        // Spawn N workers, each is an independent WASM instance
        for (let i = 0; i < workerCount; i++) {
            const worker = new Worker(
                new URL("@worker/optimize_artifact.js", import.meta.url)
            )

            workers.push(worker)

            worker.onerror = (e) => {
                if (!hasErrored) {
                    hasErrored = true
                    cleanup()
                    reject("并行计算发生错误: " + (e.message || e))
                }
            }

            worker.onmessage = (e) => {
                if (e.data.type === "ready") {
                    readyCount.value++

                    // Once all workers are ready, send tasks
                    if (readyCount.value === workerCount) {
                        for (let j = 0; j < workerCount; j++) {
                            const workerConfig = {
                                ...optimizeConfig,
                                algorithm: "AStarV2",
                                worker_id: j,
                                worker_count: workerCount,
                            }

                            workers[j].postMessage({
                                optimizeConfig: workerConfig,
                                artifacts,
                            })
                        }
                    }
                } else if (e.data.type === "results") {
                    resultChunks.push(e.data.data.results || [])
                    doneCount++

                    // All workers finished — merge results
                    if (doneCount === workerCount) {
                        cleanup()

                        const allResults = resultChunks.flat()
                        allResults.sort((a, b) => b.value - a.value)

                        // Deduplicate by artifact id set
                        const seen = new Set()
                        const deduplicated = []
                        for (const r of allResults) {
                            const key = [r.flower, r.feather, r.sand, r.goblet, r.head]
                                .filter(x => x != null)
                                .sort()
                                .join(",")
                            if (!seen.has(key)) {
                                seen.add(key)
                                deduplicated.push(r)
                            }
                            if (deduplicated.length >= topK) break
                        }

                        // Recalculate ratio
                        const maxValue = deduplicated.length > 0 ? deduplicated[0].value : 1
                        for (const r of deduplicated) {
                            r.ratio = r.value / maxValue
                        }

                        resolve(deduplicated)
                    }
                }
            }
        }
    })
}
