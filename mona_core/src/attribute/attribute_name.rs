use crate::common::{SkillType, Element};

#[derive(Hash, Eq, PartialEq, Clone, Copy, Debug)]
pub enum AttributeName {
    // 自定义数据，应当只用在角色的特定的Effect中，否则容易使用不当，产生冲突
    USER1,
    USER2,

    HealingBonus,
    IncomingHealingBonus,
    ElementalMastery,
    // 不参与精通转换的计算，例如草神天赋不被船桨计算
    ElementalMasteryExtra,
    // 二次转换而来的攻击力，用于避免循环依赖（如元素精通转攻击力）
    ATKFromSecondaryConversion,
    // 不参与二次转换的攻击力计算，用于避免循环依赖
    ATKExcludingSecondaryConversion,
    Recharge,
    ShieldStrength,

    DefMinus,
    DefPenetration,
    ResMinusBase,
    ResMinusElectro,
    ResMinusPyro,
    ResMinusHydro,
    ResMinusCryo,
    ResMinusGeo,
    ResMinusAnemo,
    ResMinusDendro,
    ResMinusPhysical,

    SpeedNormalAttack,
    SpeedChargedAttack,

    HPBase,
    HPFixed,
    HPPercentage,
    HP,

    ATKBase,
    ATKFixed,
    ATKPercentage,
    ATK,

    DEFBase,
    DEFFixed,
    DEFPercentage,
    DEF,

    // not character attributes, but needed
    ATKBonusForOther,
    HealBonusForOther,

    CriticalBase,
    CriticalAttacking,          // critical when attack enemy, but not counted in real panel
    CriticalNormalAttack,
    CriticalChargedAttack,
    CriticalPlungingAttack,
    CriticalElementalSkill,
    CriticalElementalBurst,
    CriticalElectro,
    CriticalPyro,
    CriticalHydro,
    CriticalCryo,
    CriticalAnemo,
    CriticalGeo,
    CriticalDendro,
    CriticalPhysical,

    CriticalDamageBase,
    CriticalDamageNormalAttack,
    CriticalDamageChargedAttack,
    CriticalDamagePlungingAttack,
    CriticalDamageElementalSkill,
    CriticalDamageElementalBurst,
    CriticalDamageElectro,
    CriticalDamagePyro,
    CriticalDamageHydro,
    CriticalDamageCryo,
    CriticalDamageAnemo,
    CriticalDamageGeo,
    CriticalDamageDendro,
    CriticalDamagePhysical,

    BonusBase,
    BonusNormalAttack,
    BonusChargedAttack,
    BonusPlungingAttack,
    BonusElementalSkill,
    BonusElementalBurst,
    BonusElectro,
    BonusPyro,
    BonusHydro,
    BonusCryo,
    BonusAnemo,
    BonusGeo,
    BonusDendro,
    BonusPhysical,
    BonusNormalAndElemental, // 普通攻击&元素伤害 todo 以后应该重构掉

    EnhanceBurgeon,
    EnhanceHyperbloom,
    EnhanceBloom,
    EnhanceOverload,
    EnhanceBurning,
    EnhanceShatter,
    EnhanceElectroCharged,
    EnhanceSuperconduct,
    EnhanceSwirlElectro,
    EnhanceSwirlPyro,
    EnhanceSwirlHydro,
    EnhanceSwirlCryo,
    EnhanceSwirlBase,
    EnhanceVaporize,
    EnhanceMelt,
    EnhanceAggravate,
    EnhanceSpread,
    EnhanceMoonelectro,
    EnhanceMoonelectroBase, // 月感电基础伤害提升
    EnhanceMoonCrystallize, // 月结晶反应增伤
    EnhanceMoonCrystallizeBase, // 月结晶基础伤害提升
    EnhanceMoonbloom,       // 月绽放反应增伤
    EnhanceMoonbloomBase,   // 月绽放基础伤害提升
    EnhanceMoonbloomVeil,   // 月绽放伪秘之帷增伤（独立乘区）
    EnhanceMoonReaction, // 通用月曜反应增伤
    ElevateMoonelectro, // 月感电反应擢升（独立乘区，作用于最终伤害）
    ElevateMoonbloom, // 月绽放反应擢升（独立乘区，作用于最终伤害）
    ElevateMoonCrystallize, // 月结晶反应擢升（独立乘区，作用于最终伤害）
    ElevateMoonReaction, // 月曜反应伤害擢升（通用）
    ExtraDmgMoonCrystallizeRatioEM, // 月结晶额外提升：基于元素精通的倍率
    ExtraDmgMoonCrystallizeRatioDEF, // 月结晶额外提升：基于防御力的倍率
    MoonCrystallizeExtraDmg, // 月结晶基础伤害加成（乘法区之前）
    MoonCrystallizeExtraFixedDmg, // 月结晶基础伤害加成（乘法区之后）
    ExtraDmgMoonbloomRatioEM, // 月绽放额外提升：基于元素精通的倍率（如 2.2224 表示 222.24% EM）
    ExtraDmgBloomRatioEM, // 绽放额外提升：基于元素精通的倍率（如 0.30 表示 30% EM）
    ExtraDmgHyperbloomRatioEM, // 超绽放额外提升：基于元素精通的倍率
    ExtraDmgBurgeonRatioEM, // 烈绽放额外提升：基于元素精通的倍率
    DurinAuspiceSmeltingRatio, // 杜林肇象熔炼比例
    DurinTransmutation, // 杜林精质转变状态
    DurinC1Ratio, // 杜林一命比例
    DurinC6Active, // 杜林六命是否激活
    VentiSongOfTimeRate, // 温迪魔女的前夜礼·颂时风若比例
    ZibaiLunarDescentRate, // 兹白太阴降比例
    ZibaiC1Rate, // 兹白一命比例
    ZibaiC2Talent2Rate, // 兹白二命强化比例
    ZibaiC4Rate, // 兹白四命比例
    LinneaC1MegaLayers, // 莉奈娅一命：百万吨重锤层数
    LinneaC2MegaCriticalDamage, // 莉奈娅二命：百万吨重锤专属暴击伤害
    MoonCrystallizeExtraFixedRate, // 月结晶额外固定伤害应用比例（角色参数写入，技能设置覆盖用）
    VarkaSwirlStacks, //法尔伽苍牙之誓层数
    VarkaP2Rate,  //法尔伽晓风的行军
    VarkaC1Rate,  //法尔伽C1
    VarkaInfusedElement,  //法尔伽对应元素类型
    AetherCryoColdGlowStacks, // 冰旅行者寒辉层数
    AetherCryoRadianceMode, // 冰旅行者辉映状态：0无，1星超导，2星扩散
    VesnaSwordAuraStacks, // 薇斯纳整肃层数
    VesnaWindriderMode, // 薇斯纳巡风列装状态（0 无，1 有）
    CriticalMoonbloom,      // 月绽放专属暴击率
    CriticalDamageMoonbloom, // 月绽放专属暴击伤害
    CriticalMoonReaction,   // 月曜反应通用暴击率
    CriticalDamageMoonReaction, // 月曜反应通用暴击伤害
    CriticalMoonCrystallize,    // 月结晶专属暴击率
    CriticalDamageMoonCrystallize, // 月结晶专属暴击伤害
    CriticalBloom,          // 绽放/超绽放/烈绽放专属暴击率(如菈乌玛天赋2初辉15%)
    CriticalDamageBloom,    // 绽放/超绽放/烈绽放专属暴击伤害(如菈乌玛天赋2初辉100%)
    CriticalBurning,        // 燃烧专属暴击率
    CriticalDamageBurning,  // 燃烧专属暴击伤害

    IndependentDamageMultiplier, // 造成原本伤害%
    MoonReactionDamageMultiplier, // 月曜反应-造成原本伤害%

    HPRatioBase,
    HPRatioNormalAttack,
    HPRatioChargedAttack,
    HPRatioPlungingAttack,
    HPRatioElementalSkill,
    HPRatioElementalBurst,
    HPRatioElectro,
    HPRatioPyro,
    HPRatioHydro,
    HPRatioCryo,
    HPRatioAnemo,
    HPRatioGeo,
    HPRatioDendro,
    HPRatioPhysical,

    DEFRatioBase,
    DEFRatioNormalAttack,
    DEFRatioChargedAttack,
    DEFRatioPlungingAttack,
    DEFRatioElementalSkill,
    DEFRatioElementalBurst,
    DEFRatioElectro,
    DEFRatioPyro,
    DEFRatioHydro,
    DEFRatioCryo,
    DEFRatioAnemo,
    DEFRatioGeo,
    DEFRatioDendro,
    DEFRatioPhysical,

    ATKRatioBase,
    ATKRatioNormalAttack,
    ATKRatioChargedAttack,
    ATKRatioPlungingAttack,
    ATKRatioElementalSkill,
    ATKRatioElementalBurst,
    ATKRatioElectro,
    ATKRatioPyro,
    ATKRatioHydro,
    ATKRatioCryo,
    ATKRatioAnemo,
    ATKRatioGeo,
    ATKRatioDendro,
    ATKRatioPhysical,

    ExtraDmgBase,
    ExtraDmgNormalAttack,
    ExtraDmgChargedAttack,
    ExtraDmgPlungingAttack,
    ExtraDmgPlungingAttackLowHigh, // 坠地冲击额外伤害，由于闲云而首次引进
    ExtraDmgElementalSkill,
    ExtraDmgElementalBurst,
    ExtraDmgElectro,
    ExtraDmgPyro,
    ExtraDmgHydro,
    ExtraDmgCryo,
    ExtraDmgAnemo,
    ExtraDmgGeo,
    ExtraDmgDendro,
    ExtraDmgPhysical,

    // introduced because of YumemizukiMizuki C1
    SwirlExtraDmg,
    
    // introduced because of Lauma's Pale Hymn (buff for team)
    BloomExtraDmg,       // 绽放反应固定伤害加成
    HyperbloomExtraDmg,  // 超绽放反应固定伤害加成
    BurgeonExtraDmg,     // 烈绽放反应固定伤害加成
    MoonbloomExtraDmg,   // 月绽放反应固定伤害加成（基础伤害提升，乘法区之前）
    MoonbloomExtraFixedDmg, // 月绽放额外固定伤害（乘法区之后，如菈乌玛苍色祷歌）
    MoonelectroExtraFixedDmg, // 月感电额外固定伤害（乘法区之后）

    // 星超导 (Stellar-Conduct) 专属属性
    StellarConductBaseMultiplier, // 星超导基础倍率额外增量
    EnhanceStellarConduct, // 星超导增伤%
    EnhanceStellarConductBase, // 星超导基础伤害提升%
    ElevateStellarConduct, // 星超导擢升（独立乘区，作用于最终伤害）
    CriticalStellarConduct, // 星超导专属暴击率
    CriticalDamageStellarConduct, // 星超导专属暴击伤害
    StellarConductExtraFixedDmg, // 星超导额外固定伤害（乘法区之后）

    // 星扩散 (Stellar-Swirl) 专属属性
    StellarSwirlBaseMultiplier, // 星扩散基础倍率额外增量（直伤星扩散与反应星扩散·风/冰均生效）
    EnhanceStellarSwirl, // 星扩散增伤%
    EnhanceStellarSwirlBase, // 星扩散基础伤害提升%
    ElevateStellarSwirl, // 星扩散擢升（独立乘区，作用于最终伤害）
    CriticalStellarSwirl, // 星扩散专属暴击率
    CriticalDamageStellarSwirl, // 星扩散专属暴击伤害
    StellarSwirlExtraFixedDmg, // 星扩散额外固定伤害（作用于直伤与反应星扩散，乘法区之后）

    // 星烁反应 (Stellar Glimmer Reaction) 通用属性
    ElevateStellarGlimmerReaction, // 星烁反应伤害擢升，作用于全部星超导和星扩散伤害
    EnhanceStellarGlimmerReaction, // 星烁反应增伤%，加入星超导和星扩散各自的增伤乘区
    StellarGlimmerReactionDamageMultiplier, // 星烁反应-造成原本伤害%

    CriticalSwirl, // 普通扩散专属暴击率
    CriticalDamageSwirl, // 普通扩散专属暴击伤害

    AnastasyaGloryMode, // 安娜丝塔夏，0 非荣耀（慈爱/未施放），1 荣耀（长按）
    DanicaStance, // 达妮卡，0 无，1 御前护卫，2 清扫者
    DanicaQActive, // 净世卫仪强化效果生效 0/1
    MityaCoreMode, // 米提亚，0 无，1 稳态侦测炉心，2 过载侦测炉心
    VodyanitsaSongActive, // 沃雅妮莎：遥久之歌状态 0/1
}

impl AttributeName {
    pub fn bonus_name_by_element(element: Element) -> AttributeName {
        match element {
            Element::Electro => AttributeName::BonusElectro,
            Element::Hydro => AttributeName::BonusHydro,
            Element::Anemo => AttributeName::BonusAnemo,
            Element::Pyro => AttributeName::BonusPyro,
            Element::Cryo => AttributeName::BonusCryo,
            Element::Dendro => AttributeName::BonusDendro,
            Element::Geo => AttributeName::BonusGeo,
            Element::Physical => AttributeName::BonusPhysical,
        }
    }

    pub fn bonus_name_by_skill_type(skill_type: SkillType) -> Option<AttributeName> {
        match skill_type {
            SkillType::NormalAttack => Some(AttributeName::BonusNormalAttack),
            SkillType::ChargedAttack => Some(AttributeName::BonusChargedAttack),
            SkillType::PlungingAttackOnGround | SkillType::PlungingAttackInAction => Some(AttributeName::BonusPlungingAttack),
            SkillType::ElementalSkill => Some(AttributeName::BonusElementalSkill),
            SkillType::ElementalBurst => Some(AttributeName::BonusElementalBurst),
            SkillType::NoneType => None,
        }
    }

    pub fn critical_rate_name_by_element(element: Element) -> AttributeName {
        match element {
            Element::Electro => AttributeName::CriticalElectro,
            Element::Hydro => AttributeName::CriticalHydro,
            Element::Anemo => AttributeName::CriticalAnemo,
            Element::Pyro => AttributeName::CriticalPyro,
            Element::Cryo => AttributeName::CriticalCryo,
            Element::Dendro => AttributeName::CriticalDendro,
            Element::Geo => AttributeName::CriticalGeo,
            Element::Physical => AttributeName::CriticalPhysical,
        }
    }

    pub fn critical_rate_name_by_skill_type(skill_type: SkillType) -> Option<AttributeName> {
        match skill_type {
            SkillType::NormalAttack => Some(AttributeName::CriticalNormalAttack),
            SkillType::ChargedAttack => Some(AttributeName::CriticalChargedAttack),
            SkillType::PlungingAttackOnGround | SkillType::PlungingAttackInAction => Some(AttributeName::CriticalPlungingAttack),
            SkillType::ElementalSkill => Some(AttributeName::CriticalElementalSkill),
            SkillType::ElementalBurst => Some(AttributeName::CriticalElementalBurst),
            SkillType::NoneType => None,
        }
    }

    pub fn critical_damage_name_by_element(element: Element) -> AttributeName {
        match element {
            Element::Electro => AttributeName::CriticalDamageElectro,
            Element::Hydro => AttributeName::CriticalDamageHydro,
            Element::Anemo => AttributeName::CriticalDamageAnemo,
            Element::Pyro => AttributeName::CriticalDamagePyro,
            Element::Cryo => AttributeName::CriticalDamageCryo,
            Element::Dendro => AttributeName::CriticalDamageDendro,
            Element::Geo => AttributeName::CriticalDamageGeo,
            Element::Physical => AttributeName::CriticalDamagePhysical,
        }
    }

    pub fn critical_damage_name_by_skill_name(skill_type: SkillType) -> Option<AttributeName> {
        match skill_type {
            SkillType::NormalAttack => Some(AttributeName::CriticalDamageNormalAttack),
            SkillType::ChargedAttack => Some(AttributeName::CriticalDamageChargedAttack),
            SkillType::PlungingAttackOnGround | SkillType::PlungingAttackInAction => Some(AttributeName::CriticalDamagePlungingAttack),
            SkillType::ElementalSkill => Some(AttributeName::CriticalDamageElementalSkill),
            SkillType::ElementalBurst => Some(AttributeName::CriticalDamageElementalBurst),
            SkillType::NoneType => None,
        }
    }

    pub fn hp_ratio_name_by_element(element: Element) -> AttributeName {
        match element {
            Element::Electro => AttributeName::HPRatioElectro,
            Element::Hydro => AttributeName::HPRatioHydro,
            Element::Anemo => AttributeName::HPRatioAnemo,
            Element::Pyro => AttributeName::HPRatioPyro,
            Element::Cryo => AttributeName::HPRatioCryo,
            Element::Dendro => AttributeName::HPRatioDendro,
            Element::Geo => AttributeName::HPRatioGeo,
            Element::Physical => AttributeName::HPRatioPhysical,
        }
    }

    pub fn hp_ratio_name_by_skill_type(skill_type: SkillType) -> Option<AttributeName> {
        match skill_type {
            SkillType::NormalAttack => Some(AttributeName::HPRatioNormalAttack),
            SkillType::ChargedAttack => Some(AttributeName::HPRatioChargedAttack),
            SkillType::PlungingAttackOnGround | SkillType::PlungingAttackInAction => Some(AttributeName::HPRatioPlungingAttack),
            SkillType::ElementalSkill => Some(AttributeName::HPRatioElementalSkill),
            SkillType::ElementalBurst => Some(AttributeName::HPRatioElementalBurst),
            SkillType::NoneType => None,
        }
    }

    pub fn def_ratio_name_by_element(element: Element) -> AttributeName {
        match element {
            Element::Electro => AttributeName::DEFRatioElectro,
            Element::Hydro => AttributeName::DEFRatioHydro,
            Element::Anemo => AttributeName::DEFRatioAnemo,
            Element::Pyro => AttributeName::DEFRatioPyro,
            Element::Cryo => AttributeName::DEFRatioCryo,
            Element::Dendro => AttributeName::DEFRatioDendro,
            Element::Geo => AttributeName::DEFRatioGeo,
            Element::Physical => AttributeName::DEFRatioPhysical,
        }
    }

    pub fn def_ratio_name_by_skill_type(skill_type: SkillType) -> Option<AttributeName> {
        match skill_type {
            SkillType::NormalAttack => Some(AttributeName::DEFRatioNormalAttack),
            SkillType::ChargedAttack => Some(AttributeName::DEFRatioChargedAttack),
            SkillType::PlungingAttackOnGround | SkillType::PlungingAttackInAction => Some(AttributeName::DEFRatioPlungingAttack),
            SkillType::ElementalSkill => Some(AttributeName::DEFRatioElementalSkill),
            SkillType::ElementalBurst => Some(AttributeName::DEFRatioElementalBurst),
            SkillType::NoneType => None,
        }
    }

    pub fn atk_ratio_name_by_element(element: Element) -> AttributeName {
        match element {
            Element::Electro => AttributeName::ATKRatioElectro,
            Element::Hydro => AttributeName::ATKRatioHydro,
            Element::Anemo => AttributeName::ATKRatioAnemo,
            Element::Pyro => AttributeName::ATKRatioPyro,
            Element::Cryo => AttributeName::ATKRatioCryo,
            Element::Dendro => AttributeName::ATKRatioDendro,
            Element::Geo => AttributeName::ATKRatioGeo,
            Element::Physical => AttributeName::ATKRatioPhysical,
        }
    }

    pub fn atk_ratio_name_by_skill_type(skill_type: SkillType) -> Option<AttributeName> {
        match skill_type {
            SkillType::NormalAttack => Some(AttributeName::ATKRatioNormalAttack),
            SkillType::ChargedAttack => Some(AttributeName::ATKRatioChargedAttack),
            SkillType::PlungingAttackOnGround | SkillType::PlungingAttackInAction => Some(AttributeName::ATKRatioPlungingAttack),
            SkillType::ElementalSkill => Some(AttributeName::ATKRatioElementalSkill),
            SkillType::ElementalBurst => Some(AttributeName::ATKRatioElementalBurst),
            SkillType::NoneType => None,
        }
    }

    pub fn extra_dmg_name_by_element(element: Element) -> AttributeName {
        match element {
            Element:: Electro => AttributeName::ExtraDmgElectro,
            Element::Hydro => AttributeName::ExtraDmgHydro,
            Element::Anemo => AttributeName::ExtraDmgAnemo,
            Element::Pyro => AttributeName::ExtraDmgPyro,
            Element::Cryo => AttributeName::ExtraDmgCryo,
            Element::Dendro => AttributeName::ExtraDmgDendro,
            Element::Geo => AttributeName::ExtraDmgGeo,
            Element::Physical => AttributeName::ExtraDmgPhysical,
        }
    }

    pub fn extra_dmg_name_by_skill_type(skill_type: SkillType) -> Option<AttributeName> {
        match skill_type {
            SkillType::NormalAttack => Some(AttributeName::ExtraDmgNormalAttack),
            SkillType::ChargedAttack => Some(AttributeName::ExtraDmgChargedAttack),
            SkillType::PlungingAttackOnGround | SkillType::PlungingAttackInAction => Some(AttributeName::ExtraDmgPlungingAttack),
            SkillType::ElementalSkill => Some(AttributeName::ExtraDmgElementalSkill),
            SkillType::ElementalBurst => Some(AttributeName::ExtraDmgElementalBurst),
            SkillType::NoneType => None,
        }
    }

    pub fn res_minus_name_by_element(element: Element) -> AttributeName {
        match element {
            Element::Cryo => AttributeName::ResMinusCryo,
            Element::Pyro => AttributeName::ResMinusPyro,
            Element::Geo => AttributeName::ResMinusGeo,
            Element::Electro => AttributeName::ResMinusElectro,
            Element::Hydro => AttributeName::ResMinusHydro,
            Element::Anemo => AttributeName::ResMinusAnemo,
            Element::Dendro => AttributeName::ResMinusDendro,
            Element::Physical => AttributeName::ResMinusPhysical,
        }
    }
}
