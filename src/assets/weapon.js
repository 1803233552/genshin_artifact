import _genWeaponData from "./_gen_weapon"
// import _weaponData from "!../../loaders/meta_loader.js?type=weapon!./meta"

// 临时隐藏的武器（不在 UI 列表中显示，也不参与遍历）
const HIDDEN_WEAPONS = new Set([
    "",
])

const weaponData = {}
for (const [key, value] of Object.entries(_genWeaponData)) {
    if (HIDDEN_WEAPONS.has(key)) continue
    weaponData[key] = value
}

export { weaponData }

let _weaponsByType = {
    "Sword": [],
    "Claymore": [],
    "Catalyst": [],
    "Polearm": [],
    "Bow": []
}
for (let weapon of Object.values(weaponData)) {
    const type = weapon.type
    if (Object.prototype.hasOwnProperty.call(_weaponsByType, type)) {
        _weaponsByType[type].push(weapon)
    }
}
for (let weaponType in _weaponsByType) {
    _weaponsByType[weaponType].sort((a, b) => {
        if (b.star !== a.star) {
            return b.star - a.star
        } else {
            // return a.chs.localeCompare(b.chs)
            return a.name.localeCompare(b.name)
        }
    });
}

export const weaponByType = _weaponsByType;