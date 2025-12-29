// import computeArtifactPotential from "@alg/potential/compute_artifact_potential";
//
// self.addEventListener("message", event => {
//     let args = event.data.args;
//
//     let type = event.data.type;
//     if (type === "single") {
//         let result = [args[0], computeArtifactPotential.apply(null, args)];
//         self.postMessage({
//             message: "done",
//             result,
//         });
//     } else if (type === "all") {
//         let result = [];
//         let arts = args[0];
//
//         for (let art of arts) {
//             let value = computeArtifactPotential.call(null, art, ...args.slice(1));
//             result.push([art, value]);
//         }
//
//         self.postMessage({
//             message: "done",
//             result,
//         });
//     }
//
//
//     self.close();
// })

async function initWasm() {
    const mona = await import("mona")

    self.onmessage = function (e) {
        try {
            const pf = e.data.potentialFunctionInterface
            const artifacts = e.data.artifacts
            
            console.log("Worker received pf:", pf)
            console.log("Worker received artifacts count:", artifacts?.length)
            
            // 数据验证：检查是否有异常数据
            const invalidArtifacts = artifacts.filter(a => a.level > 20 || a.level < 0 || !Number.isInteger(a.level))
            let hasInvalidData = invalidArtifacts.length > 0
            
            if (hasInvalidData) {
                console.warn(`Found ${invalidArtifacts.length} invalid artifacts, using safe batch processing mode`)
                // 修复异常数据
                invalidArtifacts.forEach(artifact => {
                    if (artifact.level > 20) artifact.level = 20
                    if (artifact.level < 0) artifact.level = 0
                    if (!Number.isInteger(artifact.level)) artifact.level = Math.floor(artifact.level)
                })
                console.log(`Fixed invalid artifacts, switching to batch mode`)
            } else {
                console.log("All artifacts are valid, using high-performance single-pass mode")
            }
            
            // 根据数据质量选择处理模式
            if (!hasInvalidData && artifacts.length > 0) {
                // 高性能模式：一次性处理（类似原版）
                console.log("Starting high-performance processing...")
                try {
                    const results = mona.PotentialInterface.get_potential(artifacts, pf)
                    console.log("High-performance processing completed successfully")
                    self.postMessage({
                        type: "results",
                        data: {
                            results: results  // Rust端已经排序好了
                        }
                    })
                } catch (error) {
                    console.error("High-performance mode failed, falling back to batch mode:", error)
                    // 如果高性能模式失败，降级到批处理模式
                    hasInvalidData = true
                }
            }
            
            // 安全模式：批处理（有异常数据或高性能模式失败时）
            if (hasInvalidData) {
                console.log("Starting safe batch processing mode...")
                
                // 分批处理，每处理一批就报告进度
                const batchSize = 10
                const totalCount = artifacts.length
                let processedCount = 0
                let allResults = []
                let lastProgressTime = Date.now()
                
                async function processBatch(startIndex) {
                    const currentTime = Date.now()
                    const endIndex = Math.min(startIndex + batchSize, totalCount)
                    const batch = artifacts.slice(startIndex, endIndex)
                    
                    console.log(`Processing batch ${Math.floor(startIndex/batchSize) + 1}, artifacts ${startIndex}-${endIndex-1}`)
                    console.log(`Time since last progress: ${currentTime - lastProgressTime}ms`)
                    
                    try {
                        // 为每个圣遗物设置超时处理
                        const processWithTimeout = (artifactBatch, timeoutMs = 5000) => {
                            return new Promise((resolve, reject) => {
                                const timer = setTimeout(() => {
                                    reject(new Error(`Batch processing timeout after ${timeoutMs}ms`))
                                }, timeoutMs)
                                
                                try {
                                    const result = mona.PotentialInterface.get_potential(artifactBatch, pf)
                                    clearTimeout(timer)
                                    resolve(result)
                                } catch (error) {
                                    clearTimeout(timer)
                                    reject(error)
                                }
                            })
                        }
                        
                        // 首先尝试批量处理（带超时）
                        const batchResults = await processWithTimeout(batch, 5000)
                        allResults = allResults.concat(batchResults)
                        processedCount += batch.length
                        
                        console.log(`Batch processed successfully`)
                    } catch (batchError) {
                        console.warn("Batch processing failed, trying individual processing:", batchError)
                        
                        // 如果批量处理失败，逐个处理
                        for (let i = 0; i < batch.length; i++) {
                            const artifact = batch[i]
                            try {
                                console.log(`Processing artifact ${startIndex + i} individually, level: ${artifact.level}`)
                                
                                // 对单个圣遗物也设置超时
                                const result = await new Promise((resolve, reject) => {
                                    const timer = setTimeout(() => {
                                        reject(new Error(`Individual artifact timeout after 2000ms`))
                                    }, 2000)
                                    
                                    try {
                                        const res = mona.PotentialInterface.get_potential([artifact], pf)
                                        clearTimeout(timer)
                                        resolve(res)
                                    } catch (error) {
                                        clearTimeout(timer)
                                        reject(error)
                                    }
                                })
                                
                                allResults.push(result[0])
                                console.log(`Artifact ${startIndex + i} processed successfully`)
                            } catch (artifactError) {
                                console.error(`Error processing artifact ${startIndex + i}:`, artifactError)
                                // 跳过有问题的圣遗物，使用默认值
                                allResults.push([artifact.id || startIndex + i, 0])
                            }
                        }
                        processedCount += batch.length
                    }
                    
                    lastProgressTime = Date.now()
                    
                    // 报告进度
                    self.postMessage({
                        type: "progress",
                        processed: processedCount,
                        total: totalCount,
                        percentage: Math.round((processedCount / totalCount) * 100)
                    })
                    
                    // 如果还有更多要处理，继续下一批
                    if (endIndex < totalCount) {
                        // 使用 setTimeout 避免阻塞主线程
                        setTimeout(() => {
                            processBatch(endIndex).catch(error => {
                                console.error("Error in next batch:", error)
                                self.postMessage({
                                    type: "error",
                                    message: `处理下一批次时发生错误: ${error.message || "Unknown error"}`
                                })
                            })
                        }, 20)
                    } else {
                        // 全部完成，对最终结果进行排序（从高到低）
                        console.log("All batches processed, sorting results")
                        allResults.sort((a, b) => b[1] - a[1])
                        
                        console.log("Sending sorted results")
                        self.postMessage({
                            type: "results",
                            data: {
                                results: allResults
                            }
                        })
                    }
                }
                
                // 开始处理第一批
                processBatch(0).catch(error => {
                    console.error("Error in processBatch:", error)
                    self.postMessage({
                        type: "error",
                        message: `处理批次时发生错误: ${error.message || "Unknown error"}`
                    })
                })
            }
            
        } catch (error) {
            console.error("Worker error:", error)
            self.postMessage({
                type: "error",
                message: error.message || "Unknown error"
            })
        }
    }

    self.postMessage({
        type: "ready"
    })
}

initWasm().catch(e => {
    console.log("error from compute potential worker: " + e.toString())
})
