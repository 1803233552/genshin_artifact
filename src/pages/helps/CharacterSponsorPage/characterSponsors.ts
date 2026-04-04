/**
 * 角色赞助榜单
 * 
 * 数据结构说明：
 * - characterKey: 角色的内部标识（需要与项目中的角色命名一致）
 * - sponsors: 赞助人数组
 *   - name: 赞助人昵称
 *   - avatar: 可选，赞助人头像链接
 */

export interface Sponsor {
    name: string
    avatar?: string
}

export interface CharacterSponsor {
    characterKey: string  // 角色标识，如 "Zibai"
    sponsors: Sponsor[]
}

export const characterSponsors: CharacterSponsor[] = [
    {
        characterKey: "Zibai",
        sponsors: [
            { name: "ゼロゼロツー",avatar: "/sponsors/ゼロゼロツー.jpg" }
        ]
    },
    {
        characterKey: "Linnea",
        sponsors: [
            { name: "ゼロゼロツー", avatar: "/sponsors/ゼロゼロツー.jpg" }
        ]
    },
    // {
    //     characterKey: "Arlecchino",
    //     sponsors: [
    //         { name: "示例赞助者A" },
    //         { name: "示例赞助者B" },
    //     ]
    // },
    // 在此处继续添加其他角色的赞助信息...
]
