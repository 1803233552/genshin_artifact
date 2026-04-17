<template>
    <div>
        <el-input
            v-model="searchString"
            style="margin-bottom: 16px"
            :placeholder="t('misc.search')"
            clearable
        >
            <template slot="append">
                <i class="el-icon-search"></i>
            </template>
        </el-input>
        <el-tabs v-model="activeTab">
            <template
                v-for="genre in genres"
                :key="genre"
            >
                <el-tab-pane
                    :label="t('buffGenre', genre)"
                    :name="genre"
                    class="tab-pane mona-scroll"
                >
                    <!-- Character tab: two-column layout with character sidebar -->
                    <div v-if="genre === 'Character'" class="character-tab-layout">
                        <div class="character-sidebar mona-scroll">
                            <div
                                v-for="char in characterList"
                                :key="char.badge"
                                class="character-sidebar-item"
                                @click="handleClickCharacter(char.buffNames)"
                            >
                                <img :src="char.badge" class="character-sidebar-image" >
                                <span class="character-sidebar-name">{{ char.characterName }}</span>
                            </div>
                        </div>
                        <div class="character-buff-list mona-scroll">
                            <div
                                v-for="buff in buffByGenre[genre]"
                                :key="buff.name"
                                class="buff-item"
                                @click="handleClick(buff.name)"
                            >
                                <img :src="buff.badge" class="buff-image" >
                                <div class="detail-right">
                                    <p class="buff-name">{{ buff.title }}</p>
                                    <p class="buff-description" v-html="buff.description"></p>
                                </div>
                            </div>
                        </div>
                    </div>
                    <!-- Other tabs: original flat list -->
                    <template v-else>
                        <div
                            v-for="buff in buffByGenre[genre]"
                            :key="buff.name"
                            class="buff-item"
                            @click="handleClick(buff.name)"
                        >
                            <img :src="buff.badge" class="buff-image" >
                            <div class="detail-right">
                                <p class="buff-name">{{ buff.title }}</p>
                                <p class="buff-description" v-html="buff.description"></p>
                            </div>
                        </div>
                    </template>
                </el-tab-pane>
            </template>

        </el-tabs>
    </div>
</template>

<script setup lang="ts">
import { buffFlat } from "@buff"
import Fuse from "fuse.js"
import {useI18n} from "@/i18n/i18n";

const genres = [
    "Character",
    "Weapon",
    "Artifact",
    "Resonance",
    "Common",
]


// interface Props {
//     selectable: boolean,
// }
//
// const props = withDefaults(defineProps<Props>(), {
//     selectable: false
// })

interface Emits {
    (e: "select", buffName: string): void
    (e: "selectMultiple", buffNames: string[]): void
}

const emits = defineEmits<Emits>()

const { t, ta } = useI18n()


// tab
const activeTab = ref("Character")

// buffs
interface BuffInterface {
    name: string,
    description: string,
    title: string,
    genre: string,
    badge: string,
}

const buffsFlatWithLocale = computed((): BuffInterface[] => {
    let result: BuffInterface[] = []
    for (const item of buffFlat) {
        result.push({
            name: item.name,
            title: ta(item.nameLocale),
            description: item.description ? ta(item.description) : "",
            genre: item.genre,
            badge: item.badge
        })
    }

    return result
})

const searchString = ref("")

const filteredBuffFlat = computed((): BuffInterface[] => {
    if (searchString.value === "") {
        return buffsFlatWithLocale.value
    }
    const fuse = new Fuse(buffsFlatWithLocale.value, {
        keys: ["title", "description"]
    })
    const filtered = fuse.search(searchString.value)
    return filtered.map(x => x.item) as any
})

const buffByGenre = computed(() => {
    let temp: Record<string, BuffInterface[]> = {}
    for (let item of filteredBuffFlat.value) {
        if (!Object.prototype.hasOwnProperty.call(temp, item.genre)) {
            temp[item.genre] = []
        }
        temp[item.genre].push(item)
    }
    return temp
})

function handleClick(name: string) {
    // if (!props.selectable) {
        emits("select", name)
    // }
}

// Character grouping for character sidebar
interface CharacterGroup {
    badge: string,
    characterName: string,
    buffNames: string[],
}

const characterList = computed((): CharacterGroup[] => {
    const charBuffs = buffByGenre.value["Character"] || []
    const groupMap = new Map<string, CharacterGroup>()
    for (const buff of charBuffs) {
        if (!groupMap.has(buff.badge)) {
            // Extract character name from title: "角色名-「xxx」" or "角色名-xxx"
            const dashIndex = buff.title.indexOf("-")
            const charName = dashIndex > 0 ? buff.title.substring(0, dashIndex) : buff.title
            groupMap.set(buff.badge, {
                badge: buff.badge,
                characterName: charName,
                buffNames: [],
            })
        }
        groupMap.get(buff.badge)!.buffNames.push(buff.name)
    }
    return Array.from(groupMap.values())
})

function handleClickCharacter(buffNames: string[]) {
    emits("selectMultiple", buffNames)
}
</script>

<style lang="scss">
.tab-pane {
    max-height: 50vh;
}

.character-tab-layout {
    display: flex;
    gap: 8px;
    max-height: 50vh;

    .character-sidebar {
        flex: 0 0 120px;
        overflow-y: auto;
        border-right: 1px solid #e4e7ed;
        padding-right: 8px;

        .character-sidebar-item {
            display: flex;
            align-items: center;
            padding: 6px 4px;
            cursor: pointer;
            border-radius: 4px;

            &:hover {
                background: rgba(64, 158, 255, 0.15);
            }

            .character-sidebar-image {
                height: 32px;
                width: 32px;
                border-radius: 50%;
                flex-shrink: 0;
            }

            .character-sidebar-name {
                margin-left: 6px;
                font-size: 13px;
                white-space: nowrap;
                overflow: hidden;
                text-overflow: ellipsis;
            }
        }
    }

    .character-buff-list {
        flex: 1;
        overflow-y: auto;
    }
}

.buff-item {
    display: flex;
    //align-items: top;
    padding: 8px;
    cursor: pointer;

    &:hover {
        background: rgba(64, 158, 255, 0.15);
    }

    .buff-image {
        height: 48px;
        width: 48px;
        border-radius: 50%;
    }

    .buff-name {
        padding-left: 16px;
        margin: 0;
        font-weight: bold;
    }

    .buff-description {
        padding-left: 16px;
        margin-top: 4px;
        margin-bottom: 0;
    }
}
</style>