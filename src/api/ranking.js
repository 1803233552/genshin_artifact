/**
 * 练度排行榜 API 客户端
 * 与 genshin-ranking-backend 通信，接口协议与微信小程序 src/api/ranking.js 保持一致。
 */

// 候选后端地址（按优先级）
const RANKING_BASE_URLS = [
    'https://api.mddxg.icu',
    'https://api.180323.xyz',
]

/** 普通读接口超时（query/leaderboard/stats） */
const TIMEOUT_READ_MS = 15000

function buildStatusError(statusCode, data) {
    const serverMsg = (data && (data.error || data.message)) || ''
    let friendly
    switch (statusCode) {
        case 400:
            friendly = serverMsg || '请求参数有误'
            break
        case 401:
        case 403:
            friendly = serverMsg || '没有权限访问'
            break
        case 404:
            friendly = serverMsg || '资源不存在'
            break
        case 413:
            friendly = '请求体过大'
            break
        case 429:
            if (data && (data.retry_after || data.retryAfter)) {
                friendly = serverMsg || `请求过于频繁，请 ${data.retry_after || data.retryAfter} 秒后重试`
            } else {
                friendly = serverMsg || '请求过于频繁，请稍后重试'
            }
            break
        case 502:
            friendly = '上游数据源暂时异常，请稍后重试'
            break
        case 503:
            friendly = '服务暂时不可用，请稍后重试'
            break
        case 504:
            friendly = '请求超时，请稍后重试'
            break
        default:
            if (statusCode >= 500) friendly = '服务器错误，请稍后重试'
            else friendly = serverMsg || `请求失败 (HTTP ${statusCode})`
    }
    const err = new Error(friendly)
    err.statusCode = statusCode
    err.serverMessage = serverMsg
    const retryAfter = data && (data.retry_after !== undefined ? data.retry_after : data.retryAfter)
    if (retryAfter !== undefined) err.retryAfter = retryAfter
    err.isRateLimited = statusCode === 429
    err.isUpstream = statusCode === 502 || statusCode === 503 || statusCode === 504
    err.isClientError = statusCode >= 400 && statusCode < 500
    err.isServerError = statusCode >= 500
    return err
}

function buildNetworkError(errMsg) {
    const msg = errMsg || ''
    let friendly = '无法连接到排名服务'
    if (/timeout|abort/i.test(msg)) friendly = '请求超时，请稍后重试'
    else if (/fail|network|fetch/i.test(msg)) friendly = '网络异常或服务暂时不可用'
    const e = new Error(friendly)
    e.isNetworkError = true
    e.originalMessage = msg
    return e
}

/** 单 base 的实际网络请求 */
async function rawRequest(base, url, options = {}) {
    const { timeout = TIMEOUT_READ_MS, ...fetchOptions } = options
    const controller = new AbortController()
    const timer = setTimeout(() => controller.abort(), timeout)
    try {
        const resp = await fetch(base + url, {
            ...fetchOptions,
            signal: controller.signal,
        })
        const text = await resp.text()
        let data = null
        if (text) {
            try {
                data = JSON.parse(text)
            } catch (_) {
                data = text
            }
        }
        if (resp.ok) return data

        // 4xx：业务错误，不应 fallback（换域名也是同样结果），直接抛
        // 5xx 才考虑切换到下一个 base
        const err = buildStatusError(resp.status, data)
        err._fallbackable = resp.status >= 500
        throw err
    } catch (e) {
        if (e && e._fallbackable !== undefined) throw e
        const isTimeout = e && (e.name === 'AbortError' || /abort|timeout/i.test(String(e.message || '')))
        const err = buildNetworkError(isTimeout ? 'timeout' : (e && e.message) || 'fail')
        err._fallbackable = true
        throw err
    } finally {
        clearTimeout(timer)
    }
}

/** 多 base fallback：依次尝试候选地址，遇 5xx/网络错误自动切换 */
function request(url, options = {}) {
    let i = 0
    const tryNext = (lastErr) => {
        if (i >= RANKING_BASE_URLS.length) {
            return Promise.reject(lastErr || new Error('所有后端均不可用'))
        }
        const base = RANKING_BASE_URLS[i++]
        return rawRequest(base, url, options).catch((err) => {
            if (err && err._fallbackable && i < RANKING_BASE_URLS.length) {
                try {
                    console.warn('[ranking] base failed, trying next:', base, err.message || err)
                } catch (_) {}
                return tryNext(err)
            }
            throw err
        })
    }
    return tryNext(null)
}

/**
 * 通过 UID 刷新排名（后端拉取游戏数据 + WASM 计算，异步入队，202 返回）
 * 同 UID 30 秒节流，IP 10 次/分钟限流。
 * @param {number|string} uid
 */
export function refreshRank(uid) {
    return request('/api/v1/rank/refresh', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ uid: Number(uid) }),
    })
}

/**
 * 查询 UID 的排名
 * @param {number} uid
 * @param {string} [characterKey]
 * @param {string} [targetFunc]
 */
export function queryRank(uid, characterKey, targetFunc) {
    let url = `/api/v1/rank/query?uid=${uid}`
    if (characterKey) url += `&character_key=${encodeURIComponent(characterKey)}`
    if (targetFunc) url += `&target_func=${encodeURIComponent(targetFunc)}`
    return request(url)
}

/**
 * 获取排行榜（支持筛选）
 * @param {string} characterKey
 * @param {Object} [filters] - { target_func, sort_by, constellation, weapon_name, weapon_refine, artifact_sets }
 * @param {number} [page=1]
 * @param {number} [size=20]
 */
export function getLeaderboard(characterKey, filters = {}, page = 1, size = 20) {
    // 后端有 clamp，但前端也兜底避免请求过大
    const safeSize = Math.max(1, Math.min(Number(size) || 20, 100))
    const safePage = Math.max(1, Number(page) || 1)
    let url = `/api/v1/rank/leaderboard?character_key=${encodeURIComponent(characterKey)}&page=${safePage}&size=${safeSize}`
    if (filters.target_func) url += `&target_func=${encodeURIComponent(filters.target_func)}`
    if (filters.sort_by) url += `&sort_by=${encodeURIComponent(filters.sort_by)}`
    if (filters.constellation !== undefined && filters.constellation >= 0) url += `&constellation=${filters.constellation}`
    if (filters.weapon_name) url += `&weapon_name=${encodeURIComponent(filters.weapon_name)}`
    if (filters.weapon_refine !== undefined && filters.weapon_refine > 0) url += `&weapon_refine=${filters.weapon_refine}`
    if (filters.artifact_sets) url += `&artifact_sets=${encodeURIComponent(filters.artifact_sets)}`
    return request(url)
}

/**
 * 获取排行榜某条目的完整面板
 */
export function getRankProfile(uid, characterKey, targetFunc) {
    let url = `/api/v1/rank/profile?uid=${uid}&character_key=${encodeURIComponent(characterKey)}`
    if (targetFunc) url += `&target_func=${encodeURIComponent(targetFunc)}`
    return request(url)
}

/**
 * 获取统计数据
 * @param {string} characterKey
 * @param {string} [targetFunc]
 * @param {number} [uid]
 */
export function getRankStats(characterKey, targetFunc, uid) {
    let url = `/api/v1/rank/stats?character_key=${encodeURIComponent(characterKey)}`
    if (targetFunc) url += `&target_func=${encodeURIComponent(targetFunc)}`
    if (uid) url += `&uid=${uid}`
    return request(url)
}

/** 列出某角色可用的 target_function 名称 */
export function listTargetFunctions(characterKey) {
    return request(`/api/v1/rank/target-functions?key=${encodeURIComponent(characterKey)}`)
}
