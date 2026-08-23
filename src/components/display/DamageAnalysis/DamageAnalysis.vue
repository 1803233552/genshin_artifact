<template>
    <div style="margin-bottom: 16px;" class="flex-row">
        <el-radio-group v-model="damageType" style="margin-right: 24px;">
            <el-radio-button label="normal">{{ normalDamageName }}</el-radio-button>
            <el-radio-button v-if="showMeltOption" label="melt">融化</el-radio-button>
            <el-radio-button v-if="showVaporizeOption" label="vaporize">蒸发</el-radio-button>
            <el-radio-button v-if="showSpreadOption" label="spread">蔓激化</el-radio-button>
            <el-radio-button v-if="showAggravateOption" label="aggravate">超激化</el-radio-button>
            <el-radio-button v-if="showMoonElectroOption" label="moonelectro">月感电</el-radio-button>
            <el-radio-button v-if="showDirectMoonElectroOption" label="direct_moonelectro">直伤月感电</el-radio-button>
            <el-radio-button v-if="showDirectMoonbloomOption" label="direct_moonbloom">直伤月绽放</el-radio-button>
            <el-radio-button v-if="showMoonCrystallizeOption" label="mooncrystallize">月结晶</el-radio-button>
            <el-radio-button v-if="showDirectMoonCrystallizeOption" label="direct_mooncrystallize">直伤月结晶</el-radio-button>
            <el-radio-button v-if="showDirectStellarConductOption" label="direct_stellarconduct">直伤星超导</el-radio-button>
            <el-radio-button v-if="showDirectStellarSwirlOption" label="direct_stellarswirl">直伤星扩散</el-radio-button>
            <el-radio-button v-if="showStellarSwirlReactionOption" label="stellarswirl_anemo">反应星扩散·风</el-radio-button>
            <el-radio-button v-if="showStellarSwirlReactionOption" label="stellarswirl_cryo">反应星扩散·冰</el-radio-button>
        </el-radio-group>

        <span class="damage-display" v-if="damageType === 'normal'">
            <template v-if="isShield">
                <span style="font-size: 14px; color: #606266; margin-right: 8px">吸收量(同元素 / 其他):</span>
                <span title="对同元素/物理吸收">{{ Math.round(damageShieldMatch) }}</span>
                <span style="font-size: 14px; margin: 0 4px; color: #909399">/</span>
                <span title="对其他元素/物理吸收" style="color: #909399; font-size: 18px">{{ Math.round(damageShieldOther) }}</span>
            </template>
            <template v-else>
                {{ Math.round(damageNormal) }}
            </template>
        </span>
        <span class="damage-display" v-if="damageType === 'melt'">{{ Math.round(damageMelt) }}</span>
        <span class="damage-display" v-if="damageType === 'vaporize'">{{ Math.round(damageVaporize) }}</span>
        <span class="damage-display" v-if="damageType === 'spread'">{{ Math.round(damageSpread) }}</span>
        <span class="damage-display" v-if="damageType === 'aggravate'">{{ Math.round(damageAggravate) }}</span>
        <span class="damage-display" v-if="damageType === 'moonelectro'">{{ Math.round(damageMoonElectro) }}</span>
        <span class="damage-display" v-if="damageType === 'direct_moonelectro'">{{ Math.round(damageDirectMoonElectro) }}</span>
        <span class="damage-display" v-if="damageType === 'direct_moonbloom'">{{ Math.round(damageDirectMoonbloom) }}</span>
        <span class="damage-display" v-if="damageType === 'mooncrystallize'">{{ Math.round(damageMoonCrystallize) }}</span>
        <span class="damage-display" v-if="damageType === 'direct_mooncrystallize'">{{ Math.round(damageDirectMoonCrystallize) }}</span>
        <span class="damage-display" v-if="damageType === 'direct_stellarconduct'">{{ Math.round(damageDirectStellarConduct) }}</span>
        <span class="damage-display" v-if="damageType === 'direct_stellarswirl'">{{ Math.round(damageDirectStellarSwirl) }}</span>
        <span class="damage-display" v-if="damageType === 'stellarswirl_anemo'">{{ Math.round(damageStellarSwirlAnemo) }}</span>
        <span class="damage-display" v-if="damageType === 'stellarswirl_cryo'">{{ Math.round(damageStellarSwirlCryo) }}</span>
    </div>

    <div class="header-row mona-scroll mona-scroll-auto-hide" style="overflow-x: auto; margin-bottom: 16px;">
        <div>
            <div class="big-title base-damage-region" :title="Math.round(baseDamageSpread * 100000) / 100000" v-if="damageType === 'spread'">{{ baseRegionName }}</div>
            <div class="big-title base-damage-region" :title="Math.round(baseDamageAggravate * 100000) / 100000" v-else-if="damageType === 'aggravate'">{{ baseRegionName }}</div>
            <div class="big-title base-damage-region" :title="Math.round(baseDamageMoonElectro * 100000) / 100000" v-else-if="damageType === 'moonelectro'">{{ baseRegionName }}</div>
            <div class="big-title base-damage-region" :title="Math.round(baseDamageDirectMoonElectro * 100000) / 100000" v-else-if="damageType === 'direct_moonelectro'">{{ baseRegionName }}</div>
            <div class="big-title base-damage-region" :title="Math.round(baseDamageMoonbloom * 100000) / 100000" v-else-if="damageType === 'direct_moonbloom'">{{ baseRegionName }}</div>
            <div class="big-title base-damage-region" :title="Math.round(baseDamageMoonCrystallize * 100000) / 100000" v-else-if="damageType === 'mooncrystallize'">{{ baseRegionName }}</div>
            <div class="big-title base-damage-region" :title="Math.round(baseDamageDirectMoonCrystallize * 100000) / 100000" v-else-if="damageType === 'direct_mooncrystallize'">{{ baseRegionName }}</div>
            <div class="big-title base-damage-region" :title="Math.round(baseDamageDirectStellarConduct * 100000) / 100000" v-else-if="damageType === 'direct_stellarconduct'">{{ baseRegionName }}</div>
            <div class="big-title base-damage-region" :title="Math.round(baseDamageDirectStellarSwirl * 100000) / 100000" v-else-if="damageType === 'direct_stellarswirl'">{{ baseRegionName }}</div>
            <div class="big-title base-damage-region" :title="Math.round(baseDamageStellarSwirlReaction * 100000) / 100000" v-else-if="isStellarSwirlReaction">{{ baseRegionName }}</div>
            <div class="big-title base-damage-region" :title="Math.round(baseDamage * 100000) / 100000" v-else>{{ baseRegionName }}</div>
            <div class="header-row">
                <damage-analysis-util
                    v-if="atkRatioState.length > 0"
                    :arr="atkState"
                    title="攻击力"
                ></damage-analysis-util>
                <damage-analysis-util
                    v-if="atkRatioState.length > 0"
                    :arr="atkRatioState"
                    title="攻击力倍率"
                ></damage-analysis-util>
                <damage-analysis-util
                    v-if="defRatioState.length > 0"
                    :arr="defState"
                    title="防御力"
                ></damage-analysis-util>
                <damage-analysis-util
                    v-if="defRatioState.length > 0"
                    :arr="defRatioState"
                    title="防御力倍率"
                ></damage-analysis-util>
                <damage-analysis-util
                    v-if="hpRatioState.length > 0"
                    :arr="hpState"
                    title="生命值"
                ></damage-analysis-util>
                <damage-analysis-util
                    v-if="hpRatioState.length > 0"
                    :arr="hpRatioState"
                    title="生命值倍率"
                ></damage-analysis-util>
                <damage-analysis-util
                    v-if="emRatioState.length > 0"
                    :arr="emState"
                    title="元素精通"
                ></damage-analysis-util>
                <damage-analysis-util
                    v-if="emRatioState.length > 0"
                    :arr="emRatioState"
                    title="元素精通倍率"
                ></damage-analysis-util>
                <damage-analysis-util
                    v-if="!hasConfiguredStatScaling && damageType === 'direct_moonelectro' && directMoonElectroRatioState.length > 0"
                    :arr="directMoonElectroRatioState"
                    title="直伤月感电倍率"
                ></damage-analysis-util>
                <damage-analysis-util
                    v-if="!hasConfiguredStatScaling && damageType === 'direct_moonbloom' && directMoonbloomRatioState.length > 0"
                    :arr="directMoonbloomRatioState"
                    title="直伤月绽放倍率"
                ></damage-analysis-util>
                <damage-analysis-util
                    v-if="!hasConfiguredStatScaling && damageType === 'direct_stellarconduct' && directStellarConductRatioState.length > 0"
                    :arr="directStellarConductRatioState"
                    title="直伤星超导倍率"
                ></damage-analysis-util>
                <damage-analysis-util
                    v-if="damageType === 'direct_stellarconduct' && directStellarConductExtraDamageState.length > 0"
                    :arr="directStellarConductExtraDamageState"
                    title="直伤星超导基础额外伤害"
                ></damage-analysis-util>
                <damage-analysis-util
                    v-if="!hasConfiguredStatScaling && damageType === 'direct_stellarswirl' && directStellarSwirlRatioState.length > 0"
                    :arr="directStellarSwirlRatioState"
                    title="直伤星扩散倍率"
                ></damage-analysis-util>
                <damage-analysis-util
                    v-if="damageType === 'direct_stellarswirl' && directStellarSwirlExtraDamageState.length > 0"
                    :arr="directStellarSwirlExtraDamageState"
                    title="直伤星扩散基础额外伤害"
                ></damage-analysis-util>
                <damage-analysis-util
                    v-if="extraDamageState.length > 0"
                    :arr="extraDamageState"
                    title="其他"
                ></damage-analysis-util>
                <damage-analysis-util
                    v-if="independentDamageMultiplierState.length > 0 && damageType !== 'moonelectro' && damageType !== 'direct_moonelectro' && damageType !== 'direct_moonbloom' && damageType !== 'mooncrystallize' && damageType !== 'direct_mooncrystallize' && damageType !== 'direct_stellarconduct' && damageType !== 'direct_stellarswirl' && !isStellarSwirlReaction"
                    :arr="independentDamageMultiplierState"
                    title="造成原本伤害%"
                ></damage-analysis-util>
                <div v-if="damageType === 'spread'" style="min-width: 100px">
                    <div class="big-title quicken-region">蔓激化基础伤害</div>
                    <div class="header-row" style="height: 100%; display: flex; align-items: center; justify-content: center">
                        <span>{{ Math.round(baseDamageQuicken * 100000) / 100000 }}</span>
                    </div>
                </div>
                <div v-if="damageType === 'aggravate'" style="min-width: 100px">
                    <div class="big-title quicken-region">超激化基础伤害</div>
                    <div class="header-row" style="height: 100%; display: flex; align-items: center; justify-content: center">
                        <span>{{ Math.round(baseDamageQuicken * 100000) / 100000 }}</span>
                    </div>
                </div>
                <div v-if="damageType === 'moonelectro'" style="min-width: 100px">
                    <div class="big-title quicken-region">月感电基础伤害</div>
                    <div class="header-row" style="height: 100%; display: flex; align-items: center; justify-content: center">
                        <span>{{ Math.round(baseDamageMoonQuicken * 100000) / 100000 }}</span>
                    </div>
                </div>
                <div v-if="damageType === 'direct_moonelectro'" style="min-width: 100px">
                    <div class="big-title quicken-region">直伤月感电基础伤害</div>
                    <div class="header-row" style="height: 100%; display: flex; align-items: center; justify-content: center">
                        <span>{{ Math.round(baseDamageMoonQuicken * 100000) / 100000 }}</span>
                    </div>
                </div>
                <div v-if="damageType === 'direct_moonbloom'" style="min-width: 100px">
                    <div class="big-title quicken-region">直伤月绽放基础伤害</div>
                    <div class="header-row" style="height: 100%; display: flex; align-items: center; justify-content: center">
                        <span>{{ Math.round(baseDamageMoonbloom * 100000) / 100000 }}</span>
                    </div>
                </div>
                <div v-if="damageType === 'mooncrystallize'" style="min-width: 100px">
                    <div class="big-title quicken-region">月结晶基础伤害</div>
                    <div class="header-row" style="height: 100%; display: flex; align-items: center; justify-content: center">
                        <span>{{ Math.round(baseDamageMoonCrystallize * 100000) / 100000 }}</span>
                    </div>
                </div>
                <div v-if="damageType === 'direct_mooncrystallize'" style="min-width: 100px">
                    <div class="big-title quicken-region">直伤月结晶基础伤害</div>
                    <div class="header-row" style="height: 100%; display: flex; align-items: center; justify-content: center">
                        <span>{{ Math.round(baseDamageDirectMoonCrystallize * 100000) / 100000 }}</span>
                    </div>
                </div>
                <div v-if="damageType === 'direct_moonelectro'" style="min-width: 100px">
                    <div class="big-title quicken-region">直伤月感电基础倍率</div>
                    <div class="header-row" style="height: 100%; display: flex; align-items: center; justify-content: center">
                        <span>{{ Math.round(3.0 * 100000) / 100000 }}</span>
                    </div>
                </div>
                <div v-if="damageType === 'direct_mooncrystallize'" style="min-width: 100px">
                    <div class="big-title quicken-region">直伤月结晶基础倍率</div>
                    <div class="header-row" style="height: 100%; display: flex; align-items: center; justify-content: center">
                        <span>{{ Math.round(1.6 * 100000) / 100000 }}</span>
                    </div>
                </div>
                <div v-if="damageType === 'direct_stellarconduct'" style="min-width: 100px">
                    <div class="big-title quicken-region">直伤星超导基础倍率</div>
                    <div class="header-row" style="height: 100%; display: flex; align-items: center; justify-content: center">
                        <span>{{ Math.round(stellarConductBaseMultiplier * 1000) / 1000 }}</span>
                    </div>
                </div>
                <div v-if="damageType === 'direct_stellarswirl'" style="min-width: 100px">
                    <div class="big-title quicken-region">直伤星扩散基础倍率</div>
                    <div class="header-row" style="height: 100%; display: flex; align-items: center; justify-content: center">
                        <span>{{ Math.round(stellarSwirlBaseMultiplier * 1000) / 1000 }}</span>
                    </div>
                </div>
                <div v-if="isStellarSwirlReaction" style="min-width: 100px">
                    <div class="big-title quicken-region">反应星扩散基础倍率</div>
                    <div class="header-row" style="height: 100%; display: flex; align-items: center; justify-content: center">
                        <span>{{ stellarSwirlReactionBaseMultiplier }}</span>
                    </div>
                </div>
                <damage-analysis-util
                    v-if="damageType === 'spread'"
                    :arr="spreadState"
                    title="蔓激化伤害提升"
                ></damage-analysis-util>
                <damage-analysis-util
                    v-if="damageType === 'aggravate'"
                    :arr="aggravateState"
                    title="超激化伤害提升"
                ></damage-analysis-util>
                <damage-analysis-util
                    v-if="damageType === 'moonelectro'"
                    :arr="moonElectroState"
                    title="月感电伤害提升"
                ></damage-analysis-util>
                <damage-analysis-util
                    v-if="damageType === 'direct_moonelectro'"
                    :arr="directMoonElectroState"
                    title="直伤月感电增伤"
                ></damage-analysis-util>
                <damage-analysis-util
                    v-if="damageType === 'moonelectro' || damageType === 'direct_moonelectro'"
                    :arr="enhanceMoonReactionState"
                    title="月曜反应增伤"
                ></damage-analysis-util>
                <damage-analysis-util
                    v-if="(damageType === 'moonelectro' || damageType === 'direct_moonelectro') && moonReactionDamageMultiplierState.length > 0"
                    :arr="moonReactionDamageMultiplierState"
                    title="月曜反应-造成原本伤害%"
                ></damage-analysis-util>
                <damage-analysis-util
                    v-if="damageType === 'moonelectro' || damageType === 'direct_moonelectro'"
                    :arr="moonElectroBaseState"
                    title="月感电基础伤害提升"
                ></damage-analysis-util>
                <damage-analysis-util
                    v-if="damageType === 'direct_moonelectro'"
                    :arr="directMoonElectroExtraFixedState"
                    title="直伤月感电固定伤害"
                ></damage-analysis-util>
                <damage-analysis-util
                    v-if="damageType === 'direct_moonbloom'"
                    :arr="directMoonbloomState"
                    title="直伤月绽放增伤"
                ></damage-analysis-util>
                <damage-analysis-util
                    v-if="damageType === 'direct_moonbloom'"
                    :arr="enhanceMoonReactionState"
                    title="月曜反应增伤"
                ></damage-analysis-util>
                <damage-analysis-util
                    v-if="damageType === 'direct_moonbloom' && moonReactionDamageMultiplierState.length > 0"
                    :arr="moonReactionDamageMultiplierState"
                    title="月曜反应-造成原本伤害%"
                ></damage-analysis-util>
                <damage-analysis-util
                    v-if="damageType === 'direct_moonbloom'"
                    :arr="moonbloomBaseState"
                    title="月绽放基础伤害提升%"
                ></damage-analysis-util>
                <damage-analysis-util
                    v-if="damageType === 'direct_moonbloom'"
                    :arr="moonbloomVeilState"
                    title="月绽放伪秘之帷增伤%"
                ></damage-analysis-util>
                <damage-analysis-util
                    v-if="damageType === 'direct_moonbloom'"
                    :arr="directMoonbloomExtraEmRatioState"
                    title="月绽放额外提升倍率"
                ></damage-analysis-util>
                <damage-analysis-util
                    v-if="damageType === 'direct_moonbloom'"
                    :arr="moonbloomBaseDamageState"
                    title="月绽放基础伤害加成"
                ></damage-analysis-util>
                <damage-analysis-util
                    v-if="damageType === 'direct_moonbloom'"
                    :arr="directMoonbloomExtraFixedState"
                    title="月绽放额外固定伤害"
                ></damage-analysis-util>
                <damage-analysis-util
                    v-if="damageType === 'mooncrystallize'"
                    :arr="mooncrystallizeState"
                    title="月结晶伤害提升"
                ></damage-analysis-util>
                <damage-analysis-util
                    v-if="damageType === 'direct_mooncrystallize'"
                    :arr="directMoonCrystallizeState"
                    title="直伤月结晶增伤"
                ></damage-analysis-util>
                <damage-analysis-util
                    v-if="damageType === 'mooncrystallize' || damageType === 'direct_mooncrystallize'"
                    :arr="enhanceMoonReactionState"
                    title="月曜反应增伤"
                ></damage-analysis-util>
                <damage-analysis-util
                    v-if="(damageType === 'mooncrystallize' || damageType === 'direct_mooncrystallize') && moonReactionDamageMultiplierState.length > 0"
                    :arr="moonReactionDamageMultiplierState"
                    title="月曜反应-造成原本伤害%"
                ></damage-analysis-util>
                <damage-analysis-util
                    v-if="damageType === 'mooncrystallize' || damageType === 'direct_mooncrystallize'"
                    :arr="mooncrystallizeBaseState"
                    title="月结晶基础提升%"
                ></damage-analysis-util>
                <damage-analysis-util
                    v-if="damageType === 'direct_mooncrystallize'"
                    :arr="directMoonCrystallizeExtraEmRatioState"
                    title="月结晶额外提升倍率"
                ></damage-analysis-util>
                <damage-analysis-util
                    v-if="damageType === 'direct_mooncrystallize'"
                    :arr="directMoonCrystallizeExtraDefRatioState"
                    title="月结晶额外提升倍率(DEF)"
                ></damage-analysis-util>
                <damage-analysis-util
                    v-if="damageType === 'direct_mooncrystallize'"
                    :arr="moonCrystallizeBaseDamageState"
                    title="月结晶基础伤害加成"
                ></damage-analysis-util>
                <damage-analysis-util
                    v-if="damageType === 'mooncrystallize' || damageType === 'direct_mooncrystallize'"
                    :arr="directMoonCrystallizeExtraFixedState"
                    title="月结晶额外固定伤害"
                ></damage-analysis-util>
                <damage-analysis-util
                    v-if="damageType === 'direct_stellarconduct'"
                    :arr="directStellarConductState"
                    title="直伤星超导增伤"
                ></damage-analysis-util>
                <damage-analysis-util
                    v-if="(damageType === 'direct_stellarconduct' || damageType === 'direct_stellarswirl' || isStellarSwirlReaction) && stellarGlimmerReactionDamageMultiplierState.length > 0"
                    :arr="stellarGlimmerReactionDamageMultiplierState"
                    title="星烁反应-造成原本伤害%"
                ></damage-analysis-util>
                <damage-analysis-util
                    v-if="damageType === 'direct_stellarconduct'"
                    :arr="stellarConductBaseState"
                    title="星超导基础提升%"
                ></damage-analysis-util>
                <damage-analysis-util
                    v-if="damageType === 'direct_stellarconduct'"
                    :arr="directStellarConductExtraFixedState"
                    title="直伤星超导固定伤害"
                ></damage-analysis-util>
                <damage-analysis-util
                    v-if="damageType === 'direct_stellarswirl' || isStellarSwirlReaction"
                    :arr="directStellarSwirlState"
                    title="星扩散增伤"
                ></damage-analysis-util>
                <damage-analysis-util
                    v-if="damageType === 'direct_stellarswirl' || isStellarSwirlReaction"
                    :arr="stellarSwirlBaseState"
                    title="星扩散基础提升%"
                ></damage-analysis-util>
                <damage-analysis-util
                    v-if="damageType === 'direct_stellarswirl'"
                    :arr="directStellarSwirlExtraFixedState"
                    title="直伤星扩散固定伤害"
                ></damage-analysis-util>
                <damage-analysis-util
                    v-if="isStellarSwirlReaction && stellarSwirlReactionExtraFixedState.length > 0"
                    :arr="stellarSwirlReactionExtraFixedState"
                    title="其他"
                ></damage-analysis-util>
            </div>
        </div>
        <div v-show="isDamage">
            <div class="big-title critical-region" :title="Math.round(this.critical * this.criticalDamage * 1000)/1000">暴击</div>
            <div class="header-row">
                <damage-analysis-util
                    :arr="criticalState"
                    title="暴击率"
                ></damage-analysis-util>
                <damage-analysis-util
                    :arr="criticalDamageState"
                    title="暴击伤害"
                ></damage-analysis-util>
                <damage-analysis-util
                    v-if="damageType === 'direct_moonbloom' || damageType === 'direct_moonelectro' || damageType === 'direct_mooncrystallize' || damageType === 'moonelectro' || damageType === 'mooncrystallize'"
                    :arr="criticalMoonReactionState"
                    title="通用月曜反应暴击率"
                ></damage-analysis-util>
                <damage-analysis-util
                    v-if="damageType === 'direct_moonbloom' || damageType === 'direct_moonelectro' || damageType === 'direct_mooncrystallize' || damageType === 'moonelectro' || damageType === 'mooncrystallize'"
                    :arr="criticalDamageMoonReactionState"
                    title="通用月曜反应暴击伤害"
                ></damage-analysis-util>
                <damage-analysis-util
                    v-if="damageType === 'direct_moonbloom'"
                    :arr="criticalMoonbloomState"
                    title="月绽放专属暴击率"
                ></damage-analysis-util>
                <damage-analysis-util
                    v-if="damageType === 'direct_moonbloom'"
                    :arr="criticalDamageMoonbloomState"
                    title="月绽放专属暴击伤害"
                ></damage-analysis-util>
                <damage-analysis-util
                    v-if="damageType === 'mooncrystallize' || damageType === 'direct_mooncrystallize'"
                    :arr="criticalMoonCrystallizeState"
                    title="月结晶专属暴击率"
                ></damage-analysis-util>
                <damage-analysis-util
                    v-if="damageType === 'direct_mooncrystallize'"
                    :arr="directMoonCrystallizeCriticalDamageState"
                    title="直伤月结晶专属暴击伤害"
                ></damage-analysis-util>
                <damage-analysis-util
                    v-if="damageType === 'direct_stellarconduct'"
                    :arr="criticalStellarConductState"
                    title="星超导专属暴击率"
                ></damage-analysis-util>
                <damage-analysis-util
                    v-if="damageType === 'direct_stellarconduct'"
                    :arr="criticalDamageStellarConductState"
                    title="星超导专属暴击伤害"
                ></damage-analysis-util>
                <damage-analysis-util
                    v-if="damageType === 'direct_stellarswirl' || isStellarSwirlReaction"
                    :arr="criticalStellarSwirlState"
                    title="星扩散专属暴击率"
                ></damage-analysis-util>
                <damage-analysis-util
                    v-if="damageType === 'direct_stellarswirl' || isStellarSwirlReaction"
                    :arr="criticalDamageStellarSwirlState"
                    title="星扩散专属暴击伤害"
                ></damage-analysis-util>
            </div>
        </div>
        <div v-if="damageType !== 'moonelectro' && damageType !== 'direct_moonelectro' && damageType !== 'direct_moonbloom' && damageType !== 'mooncrystallize' && damageType !== 'direct_mooncrystallize' && damageType !== 'direct_stellarconduct' && damageType !== 'direct_stellarswirl' && !isStellarSwirlReaction">
            <div class="big-title bonus-region">加成</div>
            <div class="header-row">
                <damage-analysis-util
                    :arr="bonusRegionState"
                    :title="bonusRegionName"
                ></damage-analysis-util>
            </div>
        </div>
        <div v-if="damageType === 'melt' || damageType === 'vaporize'">
            <div class="big-title reaction-ratio-region">反应倍率</div>
            <div class="header-row" style="height: 100%; display: flex; align-items: center; justify-content: center">
                <span>{{ reactionRatio }}</span>
            </div>
        </div>
        <div v-if="damageType === 'melt'">
            <div class="big-title melt-region">增幅伤害加成</div>
            <div class="header-row">
                <damage-analysis-util
                    :arr="meltEnhanceState"
                    title="融化伤害加成"
                ></damage-analysis-util>
            </div>
        </div>
        <div v-if="damageType === 'vaporize'">
            <div class="big-title vaporize-region">增幅伤害加成</div>
            <div class="header-row">
                <damage-analysis-util
                    :arr="vaporizeEnhanceState"
                    title="蒸发伤害加成"
                ></damage-analysis-util>
            </div>
        </div>
    </div>

    <div v-if="isShield || (isDamage && independentMultiplierState.length > 0 && !isStellarSwirlReaction)" class="header-row mona-scroll mona-scroll-auto-hide" style="overflow-x: auto; margin-bottom: 16px;">
        <damage-analysis-util v-if="isShield" :arr="absorptionMatchState" title="同元素吸收倍率" />
        <damage-analysis-util v-if="isShield" :arr="absorptionOtherState" title="其他元素/物理倍率" />

        <div v-if="independentMultiplierState.length > 0">
            <div class="big-title independent-multiplier">独立乘区</div>
            <div class="header-row">
                <damage-analysis-util
                    :arr="independentMultiplierState"
                    title="独立增伤"
                ></damage-analysis-util>
            </div>
        </div>
    </div>

    <div v-if="isDamage" class="header-row mona-scroll mona-scroll-auto-hide" style="overflow-x: auto">
        <div v-if="!isStellarSwirlReaction">
            <div class="big-title def-minus">防御乘区</div>
            <div class="header-row">
                <damage-analysis-util
                    :arr="defMinusState"
                    title="减防"
                ></damage-analysis-util>
                <damage-analysis-util
                    :arr="defPenetrationState"
                    title="穿防"
                ></damage-analysis-util>
            </div>
        </div>

        <div>
            <div class="big-title res-minus">抗性乘区</div>
            <div class="header-row">
                <damage-analysis-util
                    :arr="activeResistanceState"
                    title="减抗"
                ></damage-analysis-util>
            </div>
        </div>

        <div v-if="damageType === 'moonelectro' || damageType === 'direct_moonelectro'">
            <div class="big-title elevate-region">擢升乘区</div>
            <div class="header-row">
                <damage-analysis-util
                    :arr="elevateMoonelectroState"
                    title="月感电擢升"
                ></damage-analysis-util>
                <damage-analysis-util
                    :arr="elevateMoonReactionState"
                    title="月曜反应擢升"
                ></damage-analysis-util>
            </div>
        </div>

        <div v-if="damageType === 'direct_moonbloom'">
            <div class="big-title elevate-region">擢升乘区</div>
            <div class="header-row">
                <damage-analysis-util
                    :arr="elevateMoonbloomState"
                    title="月绽放擢升"
                ></damage-analysis-util>
                <damage-analysis-util
                    :arr="elevateMoonReactionState"
                    title="月曜反应擢升"
                ></damage-analysis-util>
            </div>
        </div>

        <div v-if="damageType === 'mooncrystallize' || damageType === 'direct_mooncrystallize'">
            <div class="big-title elevate-region">擢升乘区</div>
            <div class="header-row">
                <damage-analysis-util
                    :arr="elevateMoonCrystallizeState"
                    title="月结晶擢升"
                ></damage-analysis-util>
                <damage-analysis-util
                    :arr="elevateMoonReactionState"
                    title="月曜反应擢升"
                ></damage-analysis-util>
            </div>
        </div>

        <div v-if="damageType === 'direct_stellarconduct'">
            <div class="big-title elevate-region">擢升乘区</div>
            <div class="header-row">
                <damage-analysis-util
                    :arr="elevateStellarConductState"
                    title="星超导擢升"
                ></damage-analysis-util>
                <damage-analysis-util
                    :arr="elevateStellarGlimmerReactionState"
                    title="星烁反应伤害擢升"
                ></damage-analysis-util>
            </div>
        </div>

        <div v-if="damageType === 'direct_stellarswirl' || isStellarSwirlReaction">
            <div class="big-title elevate-region">擢升乘区</div>
            <div class="header-row">
                <damage-analysis-util
                    :arr="elevateStellarSwirlState"
                    title="星扩散擢升"
                ></damage-analysis-util>
                <damage-analysis-util
                    :arr="elevateStellarGlimmerReactionState"
                    title="星烁反应伤害擢升"
                ></damage-analysis-util>
            </div>
        </div>
    </div>
</template>

<script>
import DamageAnalysisUtil from "./DamageAnalysisUtil"
import { LEVEL_MULTIPLIER } from "@/constants/levelMultiplier"

function sum(arr) {
    let s = 0
    for (let item of arr) {
        if (item.checked) {
            s += parseFloat(item.value)
        }
    }
    return s
}

export default {
    name: "DamageAnalysis",
    components: {
        DamageAnalysisUtil
    },
    props: ["enemyConfig", "characterLevel"],
    data() {
        return {
            damageType: "normal",
            element: "Pyro",
            isHeal: false,
            isShield: false,
            isDamage: true,

            atkState: [{ name: "test", value: 1000, checked: true }],
            atkRatioState: [{ name: "test", value: 1000, checked: true }],
            defState: [],
            defRatioState: [],
            hpState: [],
            hpRatioState: [],
            emState: [],
            emRatioState: [],
            extraDamageState: [],
            spreadState: [],
            aggravateState: [],
            moonElectroState: [],
            moonElectroBaseState: [], // 月感电基础伤害提升状态
            directMoonElectroState: [], // 直伤月感电增伤状态
            enhanceMoonReactionState: [], // 月曜反应通用增伤状态
            directMoonElectroRatioState: [], // 直伤月感电倍率状态
            directMoonElectroExtraFixedState: [], // 直伤月感电固定伤害加成状态
            moonbloomBaseState: [], // 月绽放基础伤害提升状态
            moonbloomVeilState: [], // 月绽放伪秘之帷增伤状态（独立乘区）
            directMoonbloomState: [], // 直伤月绽放增伤状态
            directMoonbloomRatioState: [], // 直伤月绽放倍率状态
            directMoonbloomExtraEmRatioState: [], // 直伤月绽放额外提升倍率状态
            moonbloomBaseDamageState: [], // 月绽放基础伤害加成状态
            directMoonbloomExtraFixedState: [], // 直伤月绽放固定伤害加成状态
            criticalMoonbloomState: [], // 月绽放专属暴击率状态
            criticalDamageMoonbloomState: [], // 月绽放专属暴击伤害状态
            criticalMoonReactionState: [], // 月曜反应通用暴击率状态
            criticalDamageMoonReactionState: [], // 月曜反应通用暴击伤害状态
            elevateMoonelectroState: [], // 月感电擢升状态（独立乘区）
            elevateMoonbloomState: [], // 月绽放擢升状态（独立乘区）
            elevateMoonCrystallizeState: [], // 月结晶擢升状态（独立乘区）
            elevateMoonReactionState: [], // 月曜反应通用擢升状态
            independentMultiplierState: [], // 独立乘区状态
            independentDamageMultiplierState: [], // 造成原本伤害%状态
            moonReactionDamageMultiplierState: [], // 月曜反应-造成原本伤害%状态
            mooncrystallizeState: [], // 月结晶增伤状态
            mooncrystallizeBaseState: [], // 月结晶基础伤害提升状态
            directMoonCrystallizeState: [], // 直伤月结晶增伤状态
            directMoonCrystallizeRatioState: [], // 直伤月结晶倍率状态
            directMoonCrystallizeExtraEmRatioState: [], // 直伤月结晶额外提升倍率状态
            directMoonCrystallizeExtraDefRatioState: [], // 直伤月结晶额外提升倍率状态(DEF)
            moonCrystallizeBaseDamageState: [], // 月结晶基础伤害加成状态
            directMoonCrystallizeExtraFixedState: [], // 直伤月结晶固定伤害加成状态
            criticalMoonCrystallizeState: [], // 月结晶专属暴击率状态
            directMoonCrystallizeCriticalDamageState: [], // 直伤月结晶专属暴击伤害状态
            directStellarConductState: [], // 直伤星超导增伤状态
            stellarConductBaseState: [], // 星超导基础提升%状态
            stellarConductBaseMultiplierValue: 1.0, // 星超导基础倍率
            directStellarConductRatioState: [], // 直伤星超导倍率状态
            directStellarConductExtraDamageState: [], // 直伤星超导基础额外伤害状态
            directStellarConductExtraFixedState: [], // 直伤星超导固定伤害状态
            elevateStellarConductState: [], // 星超导整体增伤状态
            criticalStellarConductState: [], // 星超导专属暴击率状态
            criticalDamageStellarConductState: [], // 星超导专属暴击伤害状态
            directStellarSwirlState: [], // 直伤星扩散增伤状态
            stellarSwirlBaseState: [], // 星扩散基础提升%状态
            stellarSwirlBaseMultiplierValue: 1.0, // 星扩散基础倍率
            stellarSwirlReactionCryoBaseMultiplierValue: 0.0, // 反应星扩散·冰基础倍率
            directStellarSwirlRatioState: [], // 直伤星扩散倍率状态
                directStellarSwirlExtraDamageState: [], // 直伤星扩散基础额外伤害状态
            directStellarSwirlExtraFixedState: [], // 直伤星扩散固定伤害状态
            stellarSwirlReactionExtraFixedState: [], // 反应星扩散固定伤害状态
            elevateStellarSwirlState: [], // 星扩散整体增伤状态
            elevateStellarGlimmerReactionState: [], // 星烁反应伤害擢升状态（星超导/星扩散通用）
            stellarGlimmerReactionDamageMultiplierState: [], // 星烁反应-造成原本伤害%状态
            criticalStellarSwirlState: [], // 星扩散专属暴击率状态
            criticalDamageStellarSwirlState: [], // 星扩散专属暴击伤害状态
            stellarSwirlVortexCoefficient: 1,
            stellarSwirlAnemoResMinusState: [],
            stellarSwirlCryoResMinusState: [],
            criticalState: [],
            criticalDamageState: [],
            meltEnhanceState: [],
            vaporizeEnhanceState: [],
            defMinusState: [],
            defPenetrationState: [],
            resMinusState: [],
            bonusState: [],
            healingBonusState: [],
            shieldStrengthState: [],
            absorptionMatchState: [],
            absorptionOtherState: []
        }
    },
    methods: {
        setValue(analysis) {
            console.log(analysis)
            let map = {
                "atkState": "atk",
                "atkRatioState": "atk_ratio",
                "defState": "def",
                "defRatioState": "def_ratio",
                "hpState": "hp",
                "hpRatioState": "hp_ratio",
                "emState": "em",
                "emRatioState": "em_ratio",
                "extraDamageState": "extra_damage",
                "criticalState": "critical",
                "criticalDamageState": "critical_damage",
                "meltEnhanceState": "melt_enhance",
                "vaporizeEnhanceState": "vaporize_enhance",
                "bonusState": "bonus",
                "defMinusState": "def_minus",
                "defPenetrationState": "def_penetration",
                "resMinusState": "res_minus",
                "healingBonusState": "healing_bonus",
                "shieldStrengthState": "shield_strength",
                "aggravateState": "aggravate_compose",
                "spreadState": "spread_compose",
                "moonElectroState": "moonelectro_compose",
                "moonElectroBaseState": "moonelectro_base_compose", // 月感电基础伤害提升映射
                "directMoonElectroState": "direct_moonelectro_compose", // 直伤月感电增伤映射
                "enhanceMoonReactionState": "enhance_moon_reaction_compose", // 月曜反应通用增伤映射
                "directMoonElectroRatioState": "direct_moonelectro_ratio", // 直伤月感电倍率映射
                "directMoonElectroExtraFixedState": "direct_moonelectro_extra_fixed", // 直伤月感电固定伤害映射
                "moonbloomBaseState": "moonbloom_base_compose", // 月绽放基础伤害提升映射
                "moonbloomVeilState": "moonbloom_veil_compose", // 月绽放伪秘之帷增伤映射（独立乘区）
                "directMoonbloomState": "direct_moonbloom_compose", // 直伤月绽放增伤映射
                "directMoonbloomRatioState": "direct_moonbloom_ratio", // 直伤月绽放倍率映射
                "directMoonbloomExtraEmRatioState": "direct_moonbloom_extra_em_ratio", // 直伤月绽放额外提升倍率映射
                "moonbloomBaseDamageState": "moonbloom_base_damage", // 月绽放基础伤害加成（乘法区之前）
                "directMoonbloomExtraFixedState": "direct_moonbloom_extra_fixed", // 直伤月绽放额外固定伤害（乘法区之后）
                "criticalMoonbloomState": "critical_moonbloom", // 月绽放专属暴击率映射
                "criticalDamageMoonbloomState": "critical_damage_moonbloom", // 月绽放专属暴击伤害映射
                "criticalMoonReactionState": "critical_moon_reaction", // 通用月曜反应暴击率映射
                "criticalDamageMoonReactionState": "critical_damage_moon_reaction", // 通用月曜反应暴击伤害映射
                "elevateMoonelectroState": "elevate_moonelectro_compose", // 月感电擢升映射（独立乘区）
                "elevateMoonbloomState": "elevate_moonbloom_compose", // 月绽放擢升映射（独立乘区）
                "elevateMoonCrystallizeState": "elevate_mooncrystallize_compose", // 月结晶擢升映射（独立乘区）
                "elevateMoonReactionState": "elevate_moon_reaction_compose", // 月曜反应通用擢升映射（独立乘区）
                "mooncrystallizeState": "mooncrystallize_compose", // 月结晶增伤映射
                "mooncrystallizeBaseState": "mooncrystallize_base_compose", // 月结晶基础伤害提升映射
                "directMoonCrystallizeState": "direct_mooncrystallize_compose", // 直伤月结晶增伤映射
                "directMoonCrystallizeRatioState": "direct_mooncrystallize_ratio", // 直伤月结晶倍率映射
                "directMoonCrystallizeExtraEmRatioState": "direct_mooncrystallize_extra_em_ratio", // 直伤月结晶额外提升倍率映射
                "directMoonCrystallizeExtraDefRatioState": "direct_mooncrystallize_extra_def_ratio", // 直伤月结晶额外提升倍率(DEF)映射
                "moonCrystallizeBaseDamageState": "mooncrystallize_base_damage", // 月结晶基础伤害加成映射
                "directMoonCrystallizeExtraFixedState": "direct_mooncrystallize_extra_fixed", // 直伤月结晶额外固定伤害映射
                "criticalMoonCrystallizeState": "critical_mooncrystallize", // 月结晶专属暴击率映射
                "directMoonCrystallizeCriticalDamageState": "direct_mooncrystallize_critical_damage", // 直伤月结晶专属暴击伤害映射
                "directStellarConductState": "direct_stellarconduct_compose", // 直伤星超导增伤映射
                "stellarConductBaseState": "direct_stellarconduct_base_compose", // 星超导基础提升%映射
                "directStellarConductRatioState": "direct_stellarconduct_ratio", // 直伤星超导倍率映射
                "directStellarConductExtraDamageState": "direct_stellarconduct_extra_damage", // 直伤星超导基础额外伤害映射
                "directStellarConductExtraFixedState": "direct_stellarconduct_extra_fixed", // 直伤星超导固定伤害映射
                "elevateStellarConductState": "elevate_stellarconduct_compose", // 星超导擢升映射（独立乘区）
                "criticalStellarConductState": "critical_stellarconduct", // 星超导专属暴击率映射
                "criticalDamageStellarConductState": "critical_damage_stellarconduct", // 星超导专属暴击伤害映射
                "directStellarSwirlState": "direct_stellarswirl_compose", // 直伤星扩散增伤映射
                "stellarSwirlBaseState": "direct_stellarswirl_base_compose", // 星扩散基础提升%映射
                "directStellarSwirlRatioState": "direct_stellarswirl_ratio", // 直伤星扩散倍率映射
                "directStellarSwirlExtraDamageState": "direct_stellarswirl_extra_damage", // 直伤星扩散基础额外伤害映射
                "directStellarSwirlExtraFixedState": "direct_stellarswirl_extra_fixed", // 直伤星扩散固定伤害映射
                "stellarSwirlReactionExtraFixedState": "stellarswirl_reaction_extra_fixed", // 反应星扩散固定伤害映射
                "elevateStellarSwirlState": "elevate_stellarswirl_compose", // 星扩散擢升映射（独立乘区）
                "elevateStellarGlimmerReactionState": "elevate_stellar_glimmer_reaction_compose", // 星烁反应伤害擢升映射
                "stellarGlimmerReactionDamageMultiplierState": "stellar_glimmer_reaction_damage_multiplier", // 星烁反应-造成原本伤害%映射
                "criticalStellarSwirlState": "critical_stellarswirl", // 星扩散专属暴击率映射
                "criticalDamageStellarSwirlState": "critical_damage_stellarswirl", // 星扩散专属暴击伤害映射
                "stellarSwirlAnemoResMinusState": "stellarswirl_anemo_res_minus",
                "stellarSwirlCryoResMinusState": "stellarswirl_cryo_res_minus",
                "independentMultiplierState": "independent_multiplier", // 独立乘区映射
                "independentDamageMultiplierState": "independent_damage_multiplier", // 造成原本伤害%映射
                "moonReactionDamageMultiplierState": "moon_reaction_damage_multiplier", // 月曜反应-造成原本伤害%映射
            }
            this.element = analysis.element
            this.isHeal = analysis.is_heal
            this.isShield = analysis.is_shield
            this.isDamage = !this.isHeal && !this.isShield
            this.damageType = "normal"
            for (let key in map) {
                let fromKey = map[key]
                let temp = []
                for (let i in analysis[fromKey]) {
                    temp.push({
                        name: i,
                        checked: true,
                        value: Math.round(analysis[fromKey][i] * 100000) / 100000
                        // value: analysis[fromKey][i]  // 面板伤害有误差，使用这个保持完整精度，不要四舍五入,但是会导致伤害构成面板显示的buff数值小数点后很多位
                    })
                }
                this[key] = temp
            }
            this.stellarConductBaseMultiplierValue = analysis.direct_stellarconduct_base_multiplier
            this.stellarSwirlBaseMultiplierValue = analysis.direct_stellarswirl_base_multiplier
            this.stellarSwirlVortexCoefficient = analysis.stellarswirl_vortex_coefficient
            this.stellarSwirlReactionCryoBaseMultiplierValue = analysis.stellarswirl_reaction_cryo_base_multiplier

            if (this.isShield) {
                this.absorptionMatchState = [
                    { name: "技能匹配倍率", value: analysis.element === "Geo" ? 1.5 : 2.5, checked: true }
                ]
                this.absorptionOtherState = [
                    { name: "基础吸收倍率", value: analysis.element === "Geo" ? 1.5 : 1.0, checked: true }
                ]
            }
        }
    },
    computed: {
        normalDamageName() {
            const map = {
                "Pyro": "火元素伤害",
                "Electro": "雷元素伤害",
                "Hydro": "水元素伤害",
                "Anemo": "风元素伤害",
                "Geo": "岩元素伤害",
                "Dendro": "草元素伤害",
                "Cryo": "冰元素伤害",
                "Physical": "物理伤害"
            }
            if (this.isHeal) {
                return "治疗量"
            } else if (this.isShield) {
                return "护盾量"
            } else {
                return map[this.element]
            }
        },

        showMeltOption() {
            return (this.element === "Cryo" || this.element === "Pyro") && this.isDamage
        },

        showVaporizeOption() {
            return (this.element === "Pyro" || this.element === "Hydro") && this.isDamage
        },

        showSpreadOption() {
            return this.element === "Dendro"
        },

        showAggravateOption() {
            return this.element === "Electro"
        },

        showMoonElectroOption() {
            return this.element === "Electro" || this.element === "Hydro"
        },

        showDirectMoonElectroOption() {
            return (this.element === "Electro" || this.element === "Hydro") && this.isDamage && this.directMoonElectroRatioState.length > 0
        },

        showDirectMoonbloomOption() {
            return (this.element === "Dendro" || this.element === "Hydro") && this.isDamage && this.directMoonbloomRatioState.length > 0
        },
        
        showMoonCrystallizeOption() {
            // 岩元素显示月结晶选项
            return this.element === "Geo" && this.isDamage
        },

        showDirectMoonCrystallizeOption() {
            // 岩元素显示直伤月结晶选项
            return this.element === "Geo" && this.isDamage && this.directMoonCrystallizeRatioState.length > 0
        },

        showDirectStellarConductOption() {
            // 雷/冰元素显示直伤星超导选项
            return (this.element === "Electro" || this.element === "Cryo") && this.isDamage && this.directStellarConductRatioState.length > 0
        },

        showDirectStellarSwirlOption() {
            // 仅显示直伤星扩散结果；反应星扩散结果使用独立选项
            return this.isDamage && this.directStellarSwirlRatioState.length > 0
        },

        showStellarSwirlReactionOption() {
            return (this.element === "Anemo" || this.element === "Cryo") && this.isDamage
        },

        isStellarSwirlReaction() {
            return this.damageType === "stellarswirl_anemo" || this.damageType === "stellarswirl_cryo"
        },

        activeResistanceState() {
            if (this.damageType === "stellarswirl_anemo") {
                return this.stellarSwirlAnemoResMinusState
            }
            if (this.damageType === "stellarswirl_cryo") {
                return this.stellarSwirlCryoResMinusState
            }
            return this.resMinusState
        },

        stellarSwirlReactionBaseMultiplier() {
            if (this.damageType === "stellarswirl_anemo") return 0.75
            return this.stellarSwirlReactionCryoBaseMultiplierValue
        },

        elevateStellarConduct() {
            return sum(this.elevateStellarConductState)
        },

        criticalStellarConduct() {
            return sum(this.criticalStellarConductState)
        },

        criticalDamageStellarConduct() {
            return sum(this.criticalDamageStellarConductState)
        },

        stellarConductBaseMultiplier() {
            return this.stellarConductBaseMultiplierValue
        },

        stellarConductBaseEnhance() {
            return sum(this.stellarConductBaseState)
        },

        elevateStellarSwirl() {
            return sum(this.elevateStellarSwirlState)
        },

        elevateStellarGlimmerReaction() {
            return sum(this.elevateStellarGlimmerReactionState)
        },

        criticalStellarSwirl() {
            return sum(this.criticalStellarSwirlState)
        },

        criticalDamageStellarSwirl() {
            return sum(this.criticalDamageStellarSwirlState)
        },

        stellarSwirlBaseMultiplier() {
            return this.stellarSwirlBaseMultiplierValue
        },

        stellarSwirlBaseEnhance() {
            return sum(this.stellarSwirlBaseState)
        },

        baseRegionName() {
            if (this.isHeal) {
                return "基础治疗"
            } else if (this.isShield) {
                return "基础护盾"
            } else {
                return "基础伤害"
            }
        },

        bonusRegionState() {
            if (this.isHeal) {
                return this.healingBonusState
            } else if (this.isShield) {
                return this.shieldStrengthState
            } else {
                return this.bonusState
            }
        },

        bonusRegionName() {
            if (this.isHeal) {
                return "治疗加成"
            } else if (this.isShield) {
                return "护盾强效"
            } else {
                return "伤害加成"
            }
        },

        reactionRatio() {
            let map = {
                "Cryomelt": 1.5,
                "Pyromelt": 2,
                "Pyrovaporize": 1.5,
                "Hydrovaporize": 2
            }

            return map[this.element + this.damageType]
        },

        atk() {
            return sum(this.atkState)
        },

        atkRatio() {
            return sum(this.atkRatioState)
        },

        def() {
            return sum(this.defState)
        },

        defRatio() {
            return sum(this.defRatioState)
        },

        hp() {
            return sum(this.hpState)
        },

        hpRatio() {
            return sum(this.hpRatioState)
        },

        em() {
            return sum(this.emState)
        },

        emRatio() {
            return sum(this.emRatioState)
        },

        hasConfiguredStatScaling() {
            return this.atkRatioState.length > 0
                || this.defRatioState.length > 0
                || this.hpRatioState.length > 0
                || this.emRatioState.length > 0
        },

        extraDamage() {
            return sum(this.extraDamageState)
        },

        bonus() {
            return sum(this.bonusState)
        },

        healingBonus() {
            return sum(this.healingBonusState)
        },

        shieldStrength() {
            return sum(this.shieldStrengthState)
        },

        critical() {
            return Math.min(sum(this.criticalState), 1)
        },

        criticalDamage() {
            return sum(this.criticalDamageState)
        },

        criticalMoonbloom() {
            return sum(this.criticalMoonbloomState)
        },

        criticalDamageMoonbloom() {
            return sum(this.criticalDamageMoonbloomState)
        },

        criticalMoonReaction() {
            return sum(this.criticalMoonReactionState)
        },

        criticalDamageMoonReaction() {
            return sum(this.criticalDamageMoonReactionState)
        },

        criticalMoonCrystallize() {
            return sum(this.criticalMoonCrystallizeState)
        },

        directMoonCrystallizeCriticalDamage() {
            return sum(this.directMoonCrystallizeCriticalDamageState)
        },

        elevateMoonelectro() {
            return sum(this.elevateMoonelectroState)
        },

        elevateMoonbloom() {
            return sum(this.elevateMoonbloomState)
        },

        elevateMoonCrystallize() {
            return sum(this.elevateMoonCrystallizeState)
        },

        elevateMoonReaction() {
            return sum(this.elevateMoonReactionState)
        },

        independentMultiplier() {
            return 1.0 + sum(this.independentMultiplierState)
        },

        independentDmgMul() {
            return 1.0 + sum(this.independentDamageMultiplierState)
        },

        moonReactionDmgMul() {
            return 1.0 + sum(this.moonReactionDamageMultiplierState)
        },

        stellarGlimmerReactionDmgMul() {
            return 1.0 + sum(this.stellarGlimmerReactionDamageMultiplierState)
        },

        meltEnhance() {
            return sum(this.meltEnhanceState)
        },

        vaporizeEnhance() {
            return sum(this.vaporizeEnhanceState)
        },

        defMinus() {
            return sum(this.defMinusState)
        },

        defPenetration() {
            return sum(this.defPenetrationState)
        },

        resMinus() {
            return sum(this.resMinusState)
        },

        baseDamage() {
            return (this.atk * this.atkRatio + this.def * this.defRatio + this.hp * this.hpRatio + this.em * this.emRatio) * this.independentDmgMul + this.extraDamage;
        },

        absorptionMatch() {
            if (this.isShield) {
                return this.element === "Geo" ? 1.5 : 2.5
            }
            return 1.0
        },

        absorptionOther() {
            if (this.isShield) {
                return this.element === "Geo" ? 1.5 : 1.0
            }
            return 1.0
        },

        spreadEnhance() {
            return sum(this.spreadState)
        },

        aggravateEnhance() {
            console.log(this.aggravateState)
            return sum(this.aggravateState)
        },

        moonElectroEnhance() {
            return sum(this.moonElectroState)
        },

        moonElectroBaseEnhance() {
            return sum(this.moonElectroBaseState)
        },

        mooncrystallizeEnhance() {
            return sum(this.mooncrystallizeState)
        },

        mooncrystallizeBaseEnhance() {
            return sum(this.mooncrystallizeBaseState)
        },

        enhanceMoonReaction() {
            return sum(this.enhanceMoonReactionState)
        },

        levelMultiplier() {
            // 与后端 LEVEL_MULTIPLIER 对应
            return LEVEL_MULTIPLIER[this.characterLevel - 1]
        },

        baseDamageSpread() {
            return this.baseDamage + LEVEL_MULTIPLIER[this.characterLevel - 1] * 1.25 * (1 + this.spreadEnhance)
        },

        baseDamageAggravate() {
            return this.baseDamage + LEVEL_MULTIPLIER[this.characterLevel - 1] * 1.15 * (1 + this.aggravateEnhance)
        },

        baseDamageMoonElectro() {
            // 月感电反应的基础伤害计算  
            // 使用反应专用的计算，不是基于技能倍率
            return this.baseDamageMoonQuicken
        },

        baseDamageDirectMoonElectro() {
            // 直伤月感电的基础伤害显示（仅用于UI显示，实际计算在damageDirectMoonElectro中）
            const directMoonElectroEnhance = sum(this.directMoonElectroState)
            const totalRatio = sum(this.directMoonElectroRatioState) // 使用专门的直伤月感电倍率
            const extraFixedDamage = sum(this.directMoonElectroExtraFixedState)
            const multiplier3x = 3.0
            const enhancedRatio = totalRatio * (1.0 + this.moonElectroBaseEnhance)

            // 基础数值：优先使用显式指定的倍率（如生命值缩放），否则退回到默认的攻击力缩放
            // 注意：月曜反应不应包含extraDamage（如ExtraDmgElectro等元素伤害加成）
            const baseDamageNoExtra = this.atk * this.atkRatio + this.def * this.defRatio + this.hp * this.hpRatio + this.em * this.emRatio;
            const statBase = this.hasConfiguredStatScaling ? baseDamageNoExtra : this.atk * totalRatio;
            const baseDamage = multiplier3x * statBase * (1.0 + directMoonElectroEnhance + this.enhanceMoonReaction)
            
            return baseDamage * (1.0 + this.moonElectroBaseEnhance) * this.moonReactionDmgMul + extraFixedDamage
        },

        baseDamageMoonCrystallize() {
            // 月结晶基础伤害显示
            // 基础倍率 0.96 (与后端一致)
            return LEVEL_MULTIPLIER[this.characterLevel - 1] * 0.96
        },

        baseDamageDirectMoonCrystallize() {
            // 直伤月结晶基础伤害显示（应用暴击前的值）
            // 公式：[(1.6 * ATK * 倍率 + 基础伤害提升) * (1+基础%) * (1+总反应提升%) + 额外提升 + 固定额外]
            const totalRatio = sum(this.directMoonCrystallizeRatioState)
            const mooncrystallizeBaseEnhance = sum(this.mooncrystallizeBaseState)
            const mooncrystallizeBaseDamageBonus = sum(this.moonCrystallizeBaseDamageState) // 基础伤害加成
            
            // 总反应提升% = 月结晶增伤 + 月曜反应通用增伤 + EM公式(在directMoonCrystallizeEnhance中包含)
            // 此时 directMoonCrystallizeState 中应该已经包含了 EM 转换
            // 但前端这里需要重新计算一下EM部分，或者后端传过来的值已经包含
            // 后端 direct_mooncrystallize_compose 包含 EnhanceMoonCrystallize + 6*EM/(EM+2000)
            const directMoonCrystallizeEnhance = sum(this.directMoonCrystallizeState)
            const totalReactionEnhance = directMoonCrystallizeEnhance + this.enhanceMoonReaction
            
            // 基础数值：优先使用显式倍率（适配生命值缩放角色），否则fallback到攻击力缩放
            // 注意：月曜反应不应包含extraDamage（如ExtraDmgGeo等元素伤害加成）
            const baseDamageNoExtra = this.atk * this.atkRatio + this.def * this.defRatio + this.hp * this.hpRatio + this.em * this.emRatio;
            const statBase = this.hasConfiguredStatScaling ? baseDamageNoExtra : this.atk * totalRatio;

            // 直伤基础
            const directMoonCrystallizeBase = (1.6 * statBase + mooncrystallizeBaseDamageBonus) * 
                (1.0 + mooncrystallizeBaseEnhance) * (1.0 + totalReactionEnhance) * this.moonReactionDmgMul
            
            // 额外提升 = EM * 额外倍率 + DEF * 额外倍率 + 固定额外
            const extraEmRatio = sum(this.directMoonCrystallizeExtraEmRatioState)
            const extraDefRatio = sum(this.directMoonCrystallizeExtraDefRatioState)
            const extraFixedDamage = sum(this.directMoonCrystallizeExtraFixedState)
            const extraDamage = this.em * extraEmRatio + this.def * extraDefRatio + extraFixedDamage
            
            return directMoonCrystallizeBase + extraDamage
        },

        baseDamageQuicken() {
            return LEVEL_MULTIPLIER[this.characterLevel - 1] * (this.damageType === "spread" ? 1.25 : 1.15)
        },

        baseDamageMoonQuicken() {
            // 月感电的基础伤害计算
            const baseDamage = LEVEL_MULTIPLIER[this.characterLevel - 1]
            
            if (this.damageType === "moonelectro") {
                // 月感电：基础倍率 1.8 (与后端一致)
                return baseDamage * 1.8
            } else if (this.damageType === "direct_moonelectro") {
                // 直伤月感电：基础倍率 1.2
                return baseDamage * 1.2
            }
            
            return 0
        },

        // 元素精通对反应伤害的加成
        reactionEMBonus() {
            // 元素精通加成公式: 2.78 * EM / (EM + 1400)
            return 2.78 * this.em / (this.em + 1400)
        },

        resRatio() {
            // default res to 0.1
            // console.log(this.enemyConfig)
            const originalRes = this.enemyConfig[this.element.toLowerCase() + "_res"]
            const res = originalRes - this.resMinus
            let res_ratio
            if (res > 0.75) {
                res_ratio = 1 / (1 + res * 4)
            } else if (res > 0) {
                res_ratio = 1 - res
            } else {
                res_ratio = 1 - res / 2
            }
            return res_ratio
        },

        defMultiplier() {
            const enemyLevel = this.enemyConfig.level
            const characterLevel = this.characterLevel
            const c = 100 + characterLevel
            return c / ((1 - this.defPenetration) * (1 - this.defMinus) * (100 + enemyLevel) + c)
        },

        damageSpread() {
            return this.baseDamageSpread * (1 + this.critical * this.criticalDamage) * (1 + this.bonus) * this.resRatio * this.defMultiplier * this.independentMultiplier
        },

        damageAggravate() {
            return this.baseDamageAggravate * (1 + this.critical * this.criticalDamage) * (1 + this.bonus) * this.resRatio * this.defMultiplier * this.independentMultiplier
        },

        damageMoonElectro() {
            // 月感电反应伤害计算（与后端一致）
            // 基础伤害 = 等级倍率 * 基础倍率(1.8) * (1 + 基础伤害提升) * (1 + 月感电增伤 + 月曜反应通用增伤)
            const baseMultiplier = 1.8
            const enhancedBaseMultiplier = baseMultiplier * (1.0 + this.moonElectroBaseEnhance)
            const moonelectroBaseDamage = this.levelMultiplier * enhancedBaseMultiplier * (1.0 + this.moonElectroEnhance + this.enhanceMoonReaction) * this.moonReactionDmgMul
            
            // 应用抗性 (月感电使用雷元素抗性)
            const res = this.enemyConfig["electro_res"] - this.resMinus
            let resRatio
            if (res > 0.75) {
                resRatio = 1 / (1 + res * 4)
            } else if (res > 0) {
                resRatio = 1 - res
            } else {
                resRatio = 1 - res / 2
            }
            
            // 应用暴击（期望伤害）
            const totalCritRate = Math.min(this.critical + this.criticalMoonReaction, 1.0)
            const totalCritDmg = this.criticalDamage + this.criticalDamageMoonReaction
            const critMultiplier = 1.0 + totalCritRate * totalCritDmg
            
            // 应用擢升（独立乘区）
            return moonelectroBaseDamage * resRatio * critMultiplier * (1.0 + this.elevateMoonelectro + this.elevateMoonReaction)
        },

        damageDirectMoonElectro() {
            // 直伤月感电计算（与后端一致）
            // 基础伤害 = 3 × 属性基础 × (1+基础提升%) × (1+直伤月感电增伤% + 月曜反应通用增伤%) + 额外固定伤害
            const directMoonElectroEnhance = sum(this.directMoonElectroState)
            const totalRatio = sum(this.directMoonElectroRatioState) 
            const extraFixedDamage = sum(this.directMoonElectroExtraFixedState)
            const multiplier3x = 3.0
            
            // 基础数值：优先使用显式指定的倍率（如生命值缩放），否则退回到默认的攻击力缩放
            // 注意：月曜反应不应包含extraDamage（如ExtraDmgElectro等元素伤害加成）
            const baseDamageNoExtra = this.atk * this.atkRatio + this.def * this.defRatio + this.hp * this.hpRatio + this.em * this.emRatio;
            const statBase = this.hasConfiguredStatScaling ? baseDamageNoExtra : this.atk * totalRatio;
            const directMoonelectroBaseDamage = multiplier3x * statBase * (1.0 + this.moonElectroBaseEnhance) * (1.0 + directMoonElectroEnhance + this.enhanceMoonReaction) * this.moonReactionDmgMul
            
            const finalBaseDamage = directMoonelectroBaseDamage + extraFixedDamage

            // 应用抗性 (直伤月感电使用雷元素抗性)
            const res = this.enemyConfig["electro_res"] - this.resMinus
            let resRatio
            if (res > 0.75) {
                resRatio = 1 / (1 + res * 4)
            } else if (res > 0) {
                resRatio = 1 - res
            } else {
                resRatio = 1 - res / 2
            }
            
            // 应用暴击（期望伤害）
            const totalCritRate = Math.min(this.critical + this.criticalMoonReaction, 1.0)
            const totalCritDmg = this.criticalDamage + this.criticalDamageMoonReaction
            const afterCrit = finalBaseDamage * (1.0 + totalCritRate * totalCritDmg) * resRatio
            
            // 应用擢升（独立乘区）
            return afterCrit * (1.0 + this.elevateMoonelectro + this.elevateMoonReaction)
        },

        damageDirectMoonbloom() {
            // 直伤月绽放计算（与后端一致）
            // 公式：[(EM×倍率×草露数+基础伤害加成)×(1+基础%)×(1+总反应提升%)×(1+伪秘之帷%)+EM倍率额外伤害+固定额外伤害]×抗性区×(1+暴伤)×(1+擢升%)
            const directMoonbloomEnhance = sum(this.directMoonbloomState) // 已包含EM公式
            const totalRatio = sum(this.directMoonbloomRatioState) // 技能倍率
            const moonbloomBaseEnhance = sum(this.moonbloomBaseState) // 基础提升%
            const moonbloomVeilEnhance = sum(this.moonbloomVeilState) // 伪秘之帷增伤%（独立乘区）
            const extraEmRatio = sum(this.directMoonbloomExtraEmRatioState) // 额外EM倍率（乘法区之外）
            const baseDamageBonus = sum(this.moonbloomBaseDamageState) // 基础伤害加成（乘法区之前，如奈芙尔一命）
            const extraFixedDamage = sum(this.directMoonbloomExtraFixedState) // 固定额外伤害（乘法区之后，如菈乌玛苍色祷歌）
            
            // 总反应提升% = 月绽放增伤 + 月曜反应通用增伤
            const totalReactionEnhance = directMoonbloomEnhance + this.enhanceMoonReaction
            
            // 基础数值：优先使用显式倍率（适配生命值缩放角色），否则fallback到精通缩放
            // 注意：月曜反应不应包含extraDamage（如ExtraDmgDendro等元素伤害加成）
            const baseDamageNoExtra = this.atk * this.atkRatio + this.def * this.defRatio + this.hp * this.hpRatio + this.em * this.emRatio;
            const statBase = this.hasConfiguredStatScaling ? baseDamageNoExtra : this.em * totalRatio;

            // 直伤基础 = (statBase + baseDamageBonus) * (1+基础%) * (1+总反应提升%) * (1+伪秘之帷%) * 月曜造成原本伤害%
            const directMoonbloomBase = (statBase + baseDamageBonus) *
                (1.0 + moonbloomBaseEnhance) * (1.0 + totalReactionEnhance) * (1.0 + moonbloomVeilEnhance) * this.moonReactionDmgMul
            
            // 额外提升 = EM × 额外倍率 + 固定额外伤害
            const extraEmDamage = this.em * extraEmRatio
            const extraDamage = extraEmDamage + extraFixedDamage
            
            // 最终基础伤害 = 直伤基础 + 额外提升
            const finalBaseDamage = directMoonbloomBase + extraDamage
            
            // 应用抗性 (直伤月绽放使用草元素抗性)
            const res = this.enemyConfig["dendro_res"] - this.resMinus
            let resRatio
            if (res > 0.75) {
                resRatio = 1 / (1 + res * 4)
            } else if (res > 0) {
                resRatio = 1 - res
            } else {
                resRatio = 1 - res / 2
            }
            
            // 月绽放专属暴击属性（与角色暴击叠加，并包含通用月曜反应暴击）
            const totalCritRate = Math.min(this.critical + this.criticalMoonReaction + this.criticalMoonbloom, 1.0)
            const totalCritDmg = this.criticalDamage + this.criticalDamageMoonReaction + this.criticalDamageMoonbloom
            
            // 应用暴击（期望伤害）
            const afterCrit = finalBaseDamage * resRatio * (1.0 + totalCritRate * totalCritDmg)
            
            // 应用擢升（独立乘区，作用于暴击后）
            return afterCrit * (1.0 + this.elevateMoonbloom + this.elevateMoonReaction)
        },

        baseDamageMoonbloom() {
            // 直伤月绽放基础伤害显示（应用暴击前的值）
            // 公式：[(EM×倍率+基础伤害加成)×(1+基础%)×(1+总反应提升%)×(1+伪秘之帷%)×月曜造成原本伤害%+EM倍率额外伤害+固定额外伤害]
            const directMoonbloomEnhance = sum(this.directMoonbloomState) // 已包含EM公式
            const totalRatio = sum(this.directMoonbloomRatioState)
            const moonbloomBaseEnhance = sum(this.moonbloomBaseState)
            const moonbloomVeilEnhance = sum(this.moonbloomVeilState) // 伪秘之帷增伤%（独立乘区）
            const extraEmRatio = sum(this.directMoonbloomExtraEmRatioState)
            const baseDamageBonus = sum(this.moonbloomBaseDamageState) // 基础伤害加成（如奈芙尔一命）
            const extraFixedDamage = sum(this.directMoonbloomExtraFixedState) // 固定额外伤害（如菈乌玛苍色祷歌）
            
            // 总反应提升% = 月绽放增伤 + 月曜反应通用增伤
            const totalReactionEnhance = directMoonbloomEnhance + this.enhanceMoonReaction
            
            // 基础数值：优先使用显式倍率（适配生命值缩放角色），否则fallback到精通缩放
            // 注意：月曜反应不应包含extraDamage（如ExtraDmgDendro等元素伤害加成）
            const baseDamageNoExtra = this.atk * this.atkRatio + this.def * this.defRatio + this.hp * this.hpRatio + this.em * this.emRatio;
            const statBase = this.hasConfiguredStatScaling ? baseDamageNoExtra : this.em * totalRatio;

            // 直伤基础 = (statBase + baseDamageBonus) * (1+基础%) * (1+总反应提升%) * (1+伪秘之帷%) * 月曜造成原本伤害%
            const directMoonbloomBase = (statBase + baseDamageBonus) *
                (1.0 + moonbloomBaseEnhance) * (1.0 + totalReactionEnhance) * (1.0 + moonbloomVeilEnhance) * this.moonReactionDmgMul
            
            // 额外提升 = EM × 额外倍率 + 固定额外伤害
            const extraEmDamage = this.em * extraEmRatio
            const extraDamage = extraEmDamage + extraFixedDamage
            
            // 返回完整基础值（包括额外提升）
            return directMoonbloomBase + extraDamage
        },

        damageMoonCrystallize() {
            // 月结晶反应伤害计算（与后端一致）
            // 最终伤害 = (反应基础伤害 + 固定额外伤害) * 抗性区 * 暴击区 * (1 + 擢升)
            const baseMultiplier = 0.96
            const reactionBaseDamage = this.levelMultiplier * baseMultiplier * (1.0 + this.mooncrystallizeBaseEnhance) * (1.0 + this.mooncrystallizeEnhance + this.enhanceMoonReaction) * this.moonReactionDmgMul

            // 固定额外伤害（与后端 extra_fixed_damage + builder_extra_fixed 对应）
            const extraFixedDamage = sum(this.directMoonCrystallizeExtraFixedState)
            const finalDamage = reactionBaseDamage + extraFixedDamage
            
            // 应用抗性 (月结晶使用岩元素抗性)
            const res = this.enemyConfig["geo_res"] - this.resMinus
            let resRatio
            if (res > 0.75) {
                resRatio = 1 / (1 + res * 4)
            } else if (res > 0) {
                resRatio = 1 - res
            } else {
                resRatio = 1 - res / 2
            }
            
            // 应用暴击 (期望伤害)
            // 注：普通月结晶不含 directMoonCrystallizeCriticalDamage（该值仅对直伤月结晶生效）
            const totalCritRate = Math.min(this.critical + this.criticalMoonReaction + this.criticalMoonCrystallize, 1.0)
            const totalCritDmg = this.criticalDamage + this.criticalDamageMoonReaction
            const critMultiplier = 1.0 + totalCritRate * totalCritDmg

            return finalDamage * resRatio * critMultiplier * (1.0 + this.elevateMoonCrystallize + this.elevateMoonReaction)
        },

        damageDirectMoonCrystallize() {
            // 直伤月结晶计算
            // 使用 baseDamageDirectMoonCrystallize 计算基础伤害
            const baseDamage = this.baseDamageDirectMoonCrystallize
            
            // 应用抗性 (直伤月结晶使用岩元素抗性)
            const res = this.enemyConfig["geo_res"] - this.resMinus
            let resRatio
            if (res > 0.75) {
                resRatio = 1 / (1 + res * 4)
            } else if (res > 0) {
                resRatio = 1 - res
            } else {
                resRatio = 1 - res / 2
            }
            
            // 应用暴击（期望伤害）
            const totalCritRate = Math.min(this.critical + this.criticalMoonReaction + this.criticalMoonCrystallize, 1.0)
            const totalCritDmg = this.criticalDamage + this.criticalDamageMoonReaction + this.directMoonCrystallizeCriticalDamage
            const afterCrit = baseDamage * resRatio * (1.0 + totalCritRate * totalCritDmg)
            
            // 应用擢升（独立乘区，作用于暴击后）
            return afterCrit * (1.0 + this.elevateMoonCrystallize + this.elevateMoonReaction)
        },

        baseDamageDirectStellarConduct() {
            // direct_stellarconduct_compose 已合并精通加成、星超导增伤、星烁反应通用增伤
            // 星烁反应-造成原本伤害%在基础伤害外层单独相乘。
            const stellarConductEnhance = sum(this.directStellarConductState)
            const totalRatio = sum(this.directStellarConductRatioState)
            const baseEnhance = this.stellarConductBaseEnhance
            const extraDamage = sum(this.directStellarConductExtraDamageState)
            const extraFixedDamage = sum(this.directStellarConductExtraFixedState)
            const baseDamageNoExtra = this.atk * this.atkRatio + this.def * this.defRatio + this.hp * this.hpRatio + this.em * this.emRatio
            const statBase = this.hasConfiguredStatScaling ? baseDamageNoExtra : this.atk * totalRatio
            const baseDamage = (this.stellarConductBaseMultiplier * statBase + extraDamage) * (1.0 + baseEnhance) * (1.0 + stellarConductEnhance) * this.stellarGlimmerReactionDmgMul
            return baseDamage + extraFixedDamage
        },

        damageDirectStellarConduct() {
            const finalBaseDamage = this.baseDamageDirectStellarConduct
            // 伤害元素：雷元素技能用雷抗，否则用冰抗（默认冰）
            const elementKey = this.element === "Electro" ? "electro_res" : "cryo_res"
            const res = this.enemyConfig[elementKey] - this.resMinus
            let resRatio
            if (res > 0.75) {
                resRatio = 1 / (1 + res * 4)
            } else if (res > 0) {
                resRatio = 1 - res
            } else {
                resRatio = 1 - res / 2
            }
            const totalCritRate = Math.min(this.critical + this.criticalStellarConduct, 1.0)
            const totalCritDmg = this.criticalDamage + this.criticalDamageStellarConduct
            const afterCrit = finalBaseDamage * (1.0 + totalCritRate * totalCritDmg) * resRatio
            return afterCrit * (1.0 + this.elevateStellarConduct + this.elevateStellarGlimmerReaction)
        },

        baseDamageDirectStellarSwirl() {
            // direct_stellarswirl_compose 已合并精通加成、星扩散增伤、星烁反应通用增伤
            // 星烁反应-造成原本伤害%在基础伤害外层单独相乘。
            const stellarSwirlEnhance = sum(this.directStellarSwirlState)
            const totalRatio = sum(this.directStellarSwirlRatioState)
            const baseEnhance = this.stellarSwirlBaseEnhance
            const extraDamage = sum(this.directStellarSwirlExtraDamageState)
            const extraFixedDamage = sum(this.directStellarSwirlExtraFixedState)
            const baseDamageNoExtra = this.atk * this.atkRatio + this.def * this.defRatio + this.hp * this.hpRatio + this.em * this.emRatio
            const statBase = this.hasConfiguredStatScaling ? baseDamageNoExtra : this.atk * totalRatio
            const baseDamage = (this.stellarSwirlBaseMultiplier * statBase + extraDamage) * (1.0 + baseEnhance) * (1.0 + stellarSwirlEnhance) * this.stellarGlimmerReactionDmgMul
            return baseDamage + extraFixedDamage
        },

        damageDirectStellarSwirl() {
            const finalBaseDamage = this.baseDamageDirectStellarSwirl
            // 伤害元素：沿用触发技能自身的元素属性（扩散反应可发生于风元素叠加的任意四种元素上）
            const elementKey = this.element.toLowerCase() + "_res"
            const res = this.enemyConfig[elementKey] - this.resMinus
            let resRatio
            if (res > 0.75) {
                resRatio = 1 / (1 + res * 4)
            } else if (res > 0) {
                resRatio = 1 - res
            } else {
                resRatio = 1 - res / 2
            }
            const totalCritRate = Math.min(this.critical + this.criticalStellarSwirl, 1.0)
            const totalCritDmg = this.criticalDamage + this.criticalDamageStellarSwirl
            const afterCrit = finalBaseDamage * (1.0 + totalCritRate * totalCritDmg) * resRatio
            return afterCrit * (1.0 + this.elevateStellarSwirl + this.elevateStellarGlimmerReaction)
        },

        baseDamageStellarSwirlReaction() {
            const baseDamage = LEVEL_MULTIPLIER[this.characterLevel - 1]
                * this.stellarSwirlReactionBaseMultiplier
                * (1.0 + this.stellarSwirlBaseEnhance)
                * (1.0 + sum(this.directStellarSwirlState))
                * this.stellarGlimmerReactionDmgMul
            return baseDamage
                + sum(this.stellarSwirlReactionExtraFixedState)
        },

        damageStellarSwirlReaction() {
            const isAnemo = this.damageType === "stellarswirl_anemo"
            const elementKey = isAnemo ? "anemo_res" : "cryo_res"
            const reactionResMinus = sum(isAnemo ? this.stellarSwirlAnemoResMinusState : this.stellarSwirlCryoResMinusState)
            const res = this.enemyConfig[elementKey] - reactionResMinus
            let resRatio
            if (res > 0.75) resRatio = 1 / (1 + res * 4)
            else if (res > 0) resRatio = 1 - res
            else resRatio = 1 - res / 2
            const totalCritRate = Math.min(this.critical + this.criticalStellarSwirl, 1.0)
            const totalCritDmg = this.criticalDamage + this.criticalDamageStellarSwirl
            return this.baseDamageStellarSwirlReaction
                * resRatio
                * (1.0 + totalCritRate * totalCritDmg)
                * (1.0 + this.elevateStellarSwirl + this.elevateStellarGlimmerReaction)
        },

        damageStellarSwirlAnemo() {
            return this.damageStellarSwirlReaction
        },

        damageStellarSwirlCryo() {
            return this.damageStellarSwirlReaction
        },

        damageNormal() {
            let d
            if (this.isHeal) {
                d = this.baseDamage * (1 + this.healingBonus)
            } else if (this.isShield) {
                // 默认显示吸收量较大的那个（通常是同元素匹配时）
                d = this.damageShieldMatch
            } else {
                d = this.baseDamage * (1 + this.critical * this.criticalDamage) * (1 + this.bonus) * this.resRatio * this.defMultiplier * this.independentMultiplier
            }
            return d
        },

        damageShieldMatch() {
            return this.baseDamage * (1 + this.shieldStrength) * this.absorptionMatch * this.independentMultiplier
        },

        damageShieldOther() {
            return this.baseDamage * (1 + this.shieldStrength) * this.absorptionOther * this.independentMultiplier
        },

        damageMelt() {
            const d = this.damageNormal * this.reactionRatio * (1 + this.meltEnhance)
            return d
        },

        damageVaporize() {
            const d = this.damageNormal * this.reactionRatio * (1 + this.vaporizeEnhance)
            return d
        }
    }
}
</script>

<style scoped lang="scss">
.header-row {
    display: flex;
    // align-items: center;
}

.big-title {
    height: 32px;
    display: flex;
    justify-content: center;
    align-items: center;
    min-width: 100px;
    color: #303133 !important;

    &.base-damage-region {
        background-color: rgb(217, 236, 255);
    }

    &.critical-region {
        background-color: rgb(179, 216, 255);
    }

    &.bonus-region {
        background-color: rgb(217, 236, 255);
    }

    &.reaction-ratio-region {
        background-color: rgb(179, 216, 255);
    }

    &.vaporize-region {
        background-color: rgb(217, 236, 255);
    }

    &.melt-region {
        background-color: rgb(217, 236, 255);
    }

    &.def-minus {
        background-color: rgb(217, 236, 255);
    }

    &.res-minus {
        background-color: rgb(179, 216, 255);
    }
    &.independent-multiplier {
        background-color: rgb(217, 236, 255);
    }
    &.elevate-region {
        background-color: rgb(255, 229, 217);
    }

    &.quicken-region {
        background-color: rgb(236, 245, 255);
    }
}
</style>