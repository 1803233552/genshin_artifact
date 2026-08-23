import _genCharacterData from "./_gen_character"
// import _characterData from "!../../loaders/meta_loader.js?type=character!./meta"

// 临时隐藏的角色（不在 UI 列表中显示，也不参与遍历）
const HIDDEN_CHARACTERS = new Set([
    "",
])

const _characterData = {}
for (const [key, value] of Object.entries(_genCharacterData)) {
    if (HIDDEN_CHARACTERS.has(key)) continue
    _characterData[key] = value
}

Object.freeze(_characterData)
export const characterData = _characterData

let _charactersByElement = {
    Pyro: [],
    Cryo: [],
    Anemo: [],
    Electro: [],
    Hydro: [],
    Geo: [],
    Dendro: [],
}
for (let character of Object.values(characterData)) {
    if (Object.prototype.hasOwnProperty.call(_charactersByElement, character.element)) {
        _charactersByElement[character.element].push(character)
    } else {
        console.log(character)
    }
}
for (let ele in _charactersByElement) {
    _charactersByElement[ele].sort((a, b) => {
        return b.star - a.star;
    })
}
Object.freeze(_charactersByElement)

export const characterByElement = _charactersByElement;