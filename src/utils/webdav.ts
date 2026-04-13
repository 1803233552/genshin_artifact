/**
 * WebDAV 云同步客户端
 * 使用 Tauri HTTP 客户端绕过 CORS（仅 Tauri 桌面端可用）
 */

const SYNC_FILENAME = 'mona_backup.json'
const SYNC_CONFIG_KEY = 'mona_webdav_config'

export interface WebDavConfig {
    url: string       // WebDAV 服务器地址，如 https://dav.jianguoyun.com/dav/
    username: string
    password: string
    folder: string    // 远程目录，如 /genshin_artifact/
    autoSync: boolean
}

export function loadWebDavConfig(): WebDavConfig | null {
    const raw = localStorage.getItem(SYNC_CONFIG_KEY)
    if (!raw) return null
    try {
        return JSON.parse(raw)
    } catch {
        return null
    }
}

export function saveWebDavConfig(config: WebDavConfig) {
    localStorage.setItem(SYNC_CONFIG_KEY, JSON.stringify(config))
}

export function clearWebDavConfig() {
    localStorage.removeItem(SYNC_CONFIG_KEY)
}

function normalizePath(url: string, folder: string): string {
    const base = url.replace(/\/+$/, '')
    const dir = folder.replace(/^\/+/, '').replace(/\/+$/, '')
        .split('/').filter(Boolean).map(encodeURIComponent).join('/')
    return dir ? `${base}/${dir}` : base
}

async function httpRequest(url: string, method: string, headers: Record<string, string>, body?: string): Promise<{ status: number; data: string }> {
    const { fetch: tauriFetch, Body, ResponseType } = await import('@tauri-apps/api/http')
    const options: any = {
        method,
        headers,
        responseType: ResponseType.Text,
    }
    if (body !== undefined) {
        options.body = Body.text(body)
    }
    const res = await tauriFetch(url, { ...options, timeout: { secs: 30, nanos: 0 } })
    return { status: res.status, data: res.data as string }
}

function authHeader(config: WebDavConfig): Record<string, string> {
    const encoder = new TextEncoder()
    const bytes = encoder.encode(`${config.username}:${config.password}`)
    let binary = ''
    for (const b of bytes) {
        binary += String.fromCharCode(b)
    }
    const token = btoa(binary)
    return { Authorization: `Basic ${token}` }
}

/** 确保远程目录存在（逐级 MKCOL） */
async function ensureFolder(config: WebDavConfig): Promise<void> {
    if (!config.folder || config.folder === '/') return
    const parts = config.folder.replace(/^\/+|\/+$/g, '').split('/').filter(Boolean)
    let currentPath = ''
    for (const part of parts) {
        currentPath += '/' + part
        const folderUrl = normalizePath(config.url, currentPath) + '/'
        const res = await httpRequest(folderUrl, 'MKCOL', authHeader(config))
        // 201 = created, 405 = already exists — both OK
        if (res.status !== 201 && res.status !== 405) {
            const check = await httpRequest(folderUrl, 'PROPFIND', {
                ...authHeader(config),
                Depth: '0',
            })
            if (check.status >= 400) {
                throw new Error(`无法创建远程目录 ${currentPath}，状态码: ${res.status}`)
            }
        }
    }
}

/** 测试连接，返回状态描述 */
export async function testConnection(config: WebDavConfig): Promise<{ ok: boolean; message: string }> {
    try {
        const folderUrl = normalizePath(config.url, config.folder) + '/'
        const res = await httpRequest(folderUrl, 'PROPFIND', {
            ...authHeader(config),
            Depth: '0',
        })
        if (res.status >= 200 && res.status < 300) {
            return { ok: true, message: '连接成功' }
        }
        if (res.status === 401 || res.status === 403) {
            return { ok: false, message: '认证失败，请检查用户名和密码' }
        }
        if (res.status === 404) {
            return { ok: false, message: '目录不存在' }
        }
        return { ok: false, message: `服务器返回 ${res.status}` }
    } catch {
        return { ok: false, message: '无法连接到服务器' }
    }
}

export interface SyncMeta {
    version: number
    timestamp: number
    accountCount: number
    artifactCount: number
}

/** 上传备份到 WebDAV */
export async function uploadBackup(config: WebDavConfig, data: any): Promise<void> {
    await ensureFolder(config)
    const fileUrl = normalizePath(config.url, config.folder) + '/' + SYNC_FILENAME
    const payload = JSON.stringify(data)
    const res = await httpRequest(fileUrl, 'PUT', {
        ...authHeader(config),
        'Content-Type': 'application/json',
    }, payload)
    if (res.status >= 400) {
        throw new Error(`上传失败，状态码: ${res.status}`)
    }
}

/** 从 WebDAV 下载备份 */
export async function downloadBackup(config: WebDavConfig): Promise<any | null> {
    const fileUrl = normalizePath(config.url, config.folder) + '/' + SYNC_FILENAME
    const res = await httpRequest(fileUrl, 'GET', authHeader(config))
    if (res.status === 404) return null
    if (res.status >= 400) {
        throw new Error(`下载失败，状态码: ${res.status}`)
    }
    try {
        return JSON.parse(res.data)
    } catch {
        throw new Error('云端备份文件损坏，无法解析')
    }
}

/** 获取远程备份的元信息（不下载完整数据） */
export async function getRemoteInfo(config: WebDavConfig): Promise<{ exists: boolean; lastModified?: string }> {
    const fileUrl = normalizePath(config.url, config.folder) + '/' + SYNC_FILENAME
    const res = await httpRequest(fileUrl, 'PROPFIND', {
        ...authHeader(config),
        Depth: '0',
    })
    if (res.status === 404 || (res.status === 207 && /HTTP\/1\.1\s+404/.test(res.data))) {
        return { exists: false }
    }
    if (res.status === 401 || res.status === 403) {
        throw new Error(`认证失败，状态码: ${res.status}`)
    }
    if (res.status >= 400) {
        return { exists: false }
    }
    // 从 PROPFIND XML 提取 lastmodified（兼容不同命名空间前缀）
    const match = res.data.match(/<(?:\w+:)?getlastmodified>([^<]+)<\/(?:\w+:)?getlastmodified>/i)
    return {
        exists: true,
        lastModified: match?.[1],
    }
}
