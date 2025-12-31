export function useEnemy() {
    const STORAGE_KEY = "mona.enemyDefaults"

    const BASE_DEFAULTS = {
        level: 90,
        electro_res: 0.1,
        pyro_res: 0.1,
        hydro_res: 0.1,
        cryo_res: 0.1,
        geo_res: 0.1,
        anemo_res: 0.1,
        dendro_res: 0.1,
        physical_res: 0.1
    }

    function getFactoryDefaults() {
        return Object.assign({}, BASE_DEFAULTS)
    }

    function loadDefaults() {
        try {
            const raw = localStorage.getItem(STORAGE_KEY)
            if (!raw) return getFactoryDefaults()
            const parsed = JSON.parse(raw)
            return Object.assign({}, BASE_DEFAULTS, parsed)
        } catch (e) {
            return getFactoryDefaults()
        }
    }

    function saveDefaults(obj: Record<string, any>) {
        try {
            localStorage.setItem(STORAGE_KEY, JSON.stringify(obj))
            // broadcast change so other consumers can update
            try {
                window.dispatchEvent(new CustomEvent("mona:enemyDefaultsChanged", { detail: obj }))
            } catch (e) {
                // ignore
            }
            return true
        } catch (e) {
            return false
        }
    }

    const enemyConfig = ref(loadDefaults())

    const enemyInterface = computed(() => {
        return enemyConfig.value
    })

    // listen for external default changes
    if (typeof window !== "undefined") {
        window.addEventListener("mona:enemyDefaultsChanged", () => {
            enemyConfig.value = loadDefaults()
        })
    }

    return {
        enemyConfig,
        enemyInterface,
        // expose save/load for settings UI
        saveDefaults,
        loadDefaults,
        getFactoryDefaults,
    }
}