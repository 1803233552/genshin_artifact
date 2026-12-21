<template>
    <div class="dsl-documentation">
        <el-tabs v-model="activeTab" type="border-card">
            <el-tab-pane label="快速开始" name="quickstart">
                <div class="doc-content">
                    <h2>MONA-DSL 从零开始教程</h2>
                    <p>MONA-DSL 是一种用于计算原神角色伤害的领域特定语言(Domain Specific Language)。本教程将手把手教你如何使用。</p>
                    
                    <div class="tutorial-section">
                        <h3>📚 第一步: 了解基本概念</h3>
                        <div class="concept-card">
                            <h4>什么是 DSL?</h4>
                            <p>DSL 让你用简单的代码来计算角色伤害。比如:</p>
                            <pre><code>dmg skill = Ganyu.Charged3  // 声明甘雨的霜华矢命中伤害
result = skill.normal.e             // 计算期望伤害</code></pre>
                        </div>
                        <div class="tip-box">
                            <strong>💡 提示:</strong> .normal为直接伤害，即该技能无元素反应的直伤
                        </div>
                    </div>

                    <div class="tutorial-section">
                        <h3>🔍 第二步: 查找角色技能名称</h3>
                        <ol>
                            <li>点击上方 <strong>"角色技能列表"</strong> 标签页</li>
                            <li>在搜索框输入角色名,如 "奈芙尔"</li>
                            <li>查看技能列表,找到你需要的技能:
                                <ul>
                                    <li><code>Nefer.IllusionSelf1</code> - 幻戏自身一段伤害</li>
                                    <li><code>Nefer.IllusionShadow1</code> - 幻戏虚影一段伤害</li>
                                    <li><code>Nefer.Burst1</code> - 元素爆发一段伤害</li>
                                </ul>
                            </li>
                        </ol>
                        <div class="tip-box">
                            <strong>💡 提示:</strong> 技能名称旁边有中文说明,帮助你快速找到对应的技能!
                        </div>
                    </div>

                    <div class="tutorial-section">
                        <h3>✍️ 第三步: 编写你的第一个计算</h3>
                        <h4>示例1: 计算单个技能伤害</h4>
                        <pre><code>// 1. 声明技能伤害变量
dmg skill = Ganyu.Charged3

// 2. 访问期望伤害(考虑暴击率)
result = skill.normal.e

// 其他访问方式:
// skill.normal.c  - 暴击伤害
// skill.normal.n  - 非暴击伤害</code></pre>

                        <h4>示例2: 计算多个技能总伤害</h4>
                        <pre><code>// 甘雨一轮输出: 3次蓄力箭（霜华矢命中伤害+霜华矢·霜华绽发伤害） + 1次大招
dmg charged = Ganyu.Charged3
dmg charged2 = Ganyu.Charged4
dmg burst = Ganyu.Q1

result = charged.normal.e * 3  + charged2.normal.e * 3  + burst.normal.e</code></pre>
                        <div class="tip-box">
                            <strong>💡 提示:</strong> 在伤害类型例如.normal后面的.e为期望伤害，.c为暴击伤害，.n为非暴击伤害
                        </div>
                    </div>

                    <div class="tutorial-section">
                        <h3>⚗️ 第四步: 添加元素反应</h3>
                        <h4>常见元素反应</h4>
                        <table class="reaction-table">
                            <thead>
                                <tr>
                                    <th>反应类型</th>
                                    <th>DSL语法</th>
                                    <th>说明</th>
                                </tr>
                            </thead>
                            <tbody>
                                <tr>
                                    <td>直伤</td>
                                    <td><code>.normal.e</code></td>
                                    <td>技能倍率</td>
                                </tr>
                                <tr>
                                    <td>融化</td>
                                    <td><code>.melt.e</code></td>
                                    <td>冰×2 → 火 (2倍)</td>
                                </tr>
                                <tr>
                                    <td>蒸发</td>
                                    <td><code>.vaporize.e</code></td>
                                    <td>火×1.5 → 水 (1.5倍)</td>
                                </tr>
                                <tr>
                                    <td>超激化</td>
                                    <td><code>.aggravate.e</code></td>
                                    <td>雷 + 草 (加算)</td>
                                </tr>
                                <tr>
                                    <td>蔓激化</td>
                                    <td><code>.spread.e</code></td>
                                    <td>草 + 雷 (加算)</td>
                                </tr>
                                <tr>
                                    <td>月绽放</td>
                                    <td><code>.moonbloom.e</code> (或 <code>.mb</code>, <code>.dmb</code>)</td>
                                    <td>草 + 水 (直伤月曜)</td>
                                </tr>
                                <tr>
                                    <td>月感电</td>
                                    <td><code>.me</code> / <code>.moonelectro</code> (反应)<br><code>.dme</code> / <code>.direct_moonelectro</code> (直伤)</td>
                                    <td>雷 + 草 (月曜反应)</td>
                                </tr>
                                <tr>
                                    <td>月结晶</td>
                                    <td><code>.mc</code> / <code>.mooncrystallize</code> (反应)<br><code>.dmc</code> / <code>.direct_mooncrystallize</code> (直伤)</td>
                                    <td>岩 + 元素 (月曜反应)</td>
                                </tr>
                                <tr>
                                    <td>扩散(火/水/雷/冰)</td>
                                    <td><code>.swirl_pyro</code> / <code>.swirl_hydro</code> / <code>.swirl_electro</code> / <code>.swirl_cryo</code></td>
                                    <td>风 + 对应元素</td>
                                </tr>
                                <tr>
                                    <td>感电</td>
                                    <td><code>.electro_charged</code></td>
                                    <td>雷 + 水</td>
                                </tr>
                                <tr>
                                    <td>超载</td>
                                    <td><code>.overload</code></td>
                                    <td>雷 + 火</td>
                                </tr>
                                <tr>
                                    <td>超导</td>
                                    <td><code>.superconduct</code></td>
                                    <td>雷 + 冰</td>
                                </tr>
                                <tr>
                                    <td>碎冰</td>
                                    <td><code>.shatter</code></td>
                                    <td>大剑/岩 + 冻结</td>
                                </tr>
                                <tr>
                                    <td>燃烧</td>
                                    <td><code>.burning</code></td>
                                    <td>火 + 草</td>
                                </tr>
                                <tr>
                                    <td>结晶</td>
                                    <td><code>.crystallize</code></td>
                                    <td>岩 + 元素</td>
                                </tr>
                                <tr>
                                    <td>绽放</td>
                                    <td><code>.bloom</code></td>
                                    <td>水 + 草</td>
                                </tr>
                                <tr>
                                    <td>超绽放</td>
                                    <td><code>.hyperbloom</code></td>
                                    <td>雷 + 绽放核</td>
                                </tr>
                                <tr>
                                    <td>烈绽放</td>
                                    <td><code>.burgeon</code></td>
                                    <td>火 + 绽放核</td>
                                </tr>
                            </tbody>
                        </table>

                        <div class="tip-box">
                            <p>💡 <strong>月曜反应说明:</strong></p>
                            <ul>
                                <li><strong>月感电/月结晶:</strong> 支持反应触发 (<code>.me/.mc</code>) 和直接伤害 (<code>.dme/.dmc</code>) 两种类型，作用不同。</li>
                                <li><strong>月绽放:</strong> 仅有直伤类型 (<code>.mb</code> 或 <code>.dmb</code>)。</li>
                                <li><strong>别名支持:</strong> 为了简便，支持 <code>.dme</code>(直伤雷), <code>.dmb</code>(直伤草), <code>.dmc</code>(直伤岩) 以及 <code>.me</code>, <code>.mb</code>, <code>.mc</code> 缩写。</li>
                            </ul>
                        </div>

                        <h4>反应伤害示例</h4>
                        <pre><code>// 甘雨融化流
dmg charged = Ganyu.Charged3
result = charged.melt.e

// 胡桃蒸发流
// 注意：胡桃需要开启 E 技能(after_e=true)才能获得火元素附魔，否则重击为物理伤害，无法触发蒸发
dmg charged_atk = HuTao.Charged({ after_e: true })
result = charged_atk.vaporize.e

// 伊涅芙频率超限回路反应月感电
dmg talent = Ineffa.TalentOverclocking
result = talent.me.e  // 反应月感电 (别名支持: .me)

// 伊涅芙频率超限回路直伤月感电
dmg talent = Ineffa.TalentOverclocking
result = talent.dme.e  // 直伤月感电 (别名支持: .dme)

// 哥伦比娅 - 引力干涉综合计算 (别名示例)
dmg talent = Columbina.EInterferenceCharged      // 月感电
dmg talent2 = Columbina.EInterferenceBloom       // 月绽放 (5段伤害)
dmg talent3 = Columbina.EInterferenceCrystallize // 月结晶
result = talent.dme.e + talent2.mb.e * 5 + talent3.dmc.e</code></pre>

                        <div class="warning-box">
                            <h4>⚠️ 特殊情况说明</h4>
                            <p><strong>1. 某些技能只有元素反应伤害，没有普通伤害！</strong></p>
                            <p>例如伊涅芙的“频率超限回路”(TalentOverclocking)、“惩戒敕谕”(C2Explosion)等技能，只能通过元素反应访问：</p>
                            <ul>
                                <li>✅ 正确：<code>skill.moonelectro.e</code> 或 <code>skill.direct_moonelectro.e</code></li>
                                <li>❌ 错误：<code>skill.e</code> (会报错会报错: Option::unwrap() on None反应月感电)</li>
                            </ul>

                            <p><strong>2. 某些反应需要特定的技能状态或附魔！</strong></p>
                            <p>例如胡桃(HuTao)的重击，必须开启 E 技能状态才有火元素附魔，否则默认为物理伤害，无法触发蒸发：</p>
                            <ul>
                                <li>✅ 正确：<code>dmg ca = HuTao.Charged({ after_e: true })</code></li>
                                <li>❌ 错误：<code>dmg ca = HuTao.Charged</code> (访问 <code>.vaporize</code> 会报错)</li>
                            </ul>

                            <p class="tip">💡 <strong>如何判断？</strong> 如果技能说明中包含“月绽放”、“月感电”、“月结晶”等反应关键词，或使用 <code>.e</code> 报错，就需要使用反应后缀或检查技能配置参数！</p>
                        </div>
                    </div>

                    <div class="tutorial-section">
                        <h3>⚡ 剧变反应 (Transformative)</h3>
                        <p>剧变反应（扩散、感电、超载、超导、碎冰）不属于技能自身的倍率伤害，其伤害值仅取决于角色的等级、元素精通以及相关的反应加成。</p>
                        
                        <h4>声明方式</h4>
                        <p>将普通伤害声明中的技能名替换为 <code>transformative</code>：</p>
                        <pre><code>dmg 变量名 = 角色名.transformative</code></pre>

                        <h4>可用反应属性</h4>
                        <table class="reaction-table">
                            <thead>
                                <tr>
                                    <th>属性名</th>
                                    <th>说明</th>
                                </tr>
                            </thead>
                            <tbody>
                                <tr><td><code>.swirl_cryo</code></td><td>冰扩散伤害</td></tr>
                                <tr><td><code>.swirl_pyro</code></td><td>火扩散伤害</td></tr>
                                <tr><td><code>.swirl_electro</code></td><td>雷扩散伤害</td></tr>
                                <tr><td><code>.swirl_hydro</code></td><td>水扩散伤害</td></tr>
                                <tr><td><code>.overload</code></td><td>超载伤害</td></tr>
                                <tr><td><code>.electro_charged</code></td><td>感电伤害</td></tr>
                                <tr><td><code>.superconduct</code></td><td>超导伤害</td></tr>
                                <tr><td><code>.shatter</code></td><td>碎冰伤害</td></tr>
                            </tbody>
                        </table>

                        <h4>示例</h4>
                        <pre><code>// 获取安柏触发的超载伤害
dmg trans = Amber.transformative
result = trans.overload</code></pre>
                    </div>

                    <div class="tutorial-section">
                        <h3>📊 第五步: 获取角色属性 (prop)</h3>
                        <p>有时你需要直接获取角色的面板属性(如攻击力、充能效率等)参与计算。</p>
                        
                        <h4>语法格式</h4>
                        <pre><code>prop 变量名 = 角色名.属性名</code></pre>

                        <h4>可用属性列表</h4>
                        <table class="reaction-table">
                            <thead>
                                <tr>
                                    <th>属性名</th>
                                    <th>说明</th>
                                </tr>
                            </thead>
                            <tbody>
                                <tr><td><code>atk</code></td><td>攻击力（完整面板）</td></tr>
                                <tr><td><code>atk_excl</code></td><td>排除二次转换的攻击力（避免循环依赖）时使用</td></tr>
                                <tr><td><code>def</code></td><td>防御力</td></tr>
                                <tr><td><code>hp</code></td><td>生命值</td></tr>
                                <tr><td><code>em</code></td><td>元素精通（完整面板）</td></tr>
                                <tr><td><code>em_excl</code></td><td>排除二次转换的元素精通</td></tr>
                                <tr><td><code>recharge</code></td><td>元素充能效率</td></tr>
                                <tr><td><code>crit0</code></td><td>暴击率（不含特定技能/天赋临时加成）</td></tr>
                                <tr><td><code>cd0</code></td><td>暴击伤害（不含特定技能/天赋临时加成）</td></tr>
                                <tr><td><code>heal</code></td><td>治疗加成</td></tr>
                            </tbody>
                        </table>

                        <h4>示例</h4>
                        <pre><code>// 使用属性进行自定义计算
// 获取甘雨的最大攻击力
prop atk = Ganyu.atk
result = atk

// 获取班尼特的最大生命值
prop hp = Bennett.hp
result = hp </code></pre>
                    </div>

                    <div class="tutorial-section">
                        <h3>🌟 完整案例: 奈芙尔月绽放伤害</h3>
                        <p>现在让我们完整计算奈芙尔的目标函数期望伤害:</p>

                        <h4>第1步: 分析技能组成</h4>
                        <ul>
                            <li>2次 E 技能(普通伤害)</li>
                            <li>6次幻戏循环:
                                <ul>
                                    <li>幻戏自身: 2段普通伤害</li>
                                    <li>幻戏虚影: 3段月绽放伤害</li>
                                </ul>
                            </li>
                            <li>1次 Q 大招: 2段普通伤害</li>
                        </ul>

                        <h4>第2步: 查找技能名称</h4>
                        <p>在"角色技能列表"搜索"Nefer",找到:</p>
                        <ul>
                            <li><code>Nefer.Skill</code> - 元素战技</li>
                            <li><code>Nefer.IllusionSelf1/2</code> - 幻戏自身伤害</li>
                            <li><code>Nefer.IllusionShadow1/2/3</code> - 幻戏虚影伤害</li>
                            <li><code>Nefer.Burst1/2</code> - 元素爆发伤害</li>
                        </ul>

                        <h4>第3步: 编写完整代码</h4>
                        <pre><code>// ========== 奈芙尔月绽放完整计算 ==========

// E技能伤害(2次)
dmg skill = Nefer.Skill({ veil_stacks: 3.0 })
skill_total = skill.normal.e * 2

// 幻戏自身-普通伤害
dmg illusion_self1 = Nefer.IllusionSelf1({ veil_stacks: 3.0 })
dmg illusion_self2 = Nefer.IllusionSelf2({ veil_stacks: 3.0 })

// 幻戏虚影-月绽放伤害(草+水反应)
dmg illusion_shadow1 = Nefer.IllusionShadow1({ veil_stacks: 3.0 })
dmg illusion_shadow2 = Nefer.IllusionShadow2({ veil_stacks: 3.0 })
dmg illusion_shadow3 = Nefer.IllusionShadow3({ veil_stacks: 3.0 })

// 单次幻戏循环伤害
illusion_combo = illusion_self1.normal.e + 
                 illusion_self2.normal.e + 
                 illusion_shadow1.moonbloom.e + 
                 illusion_shadow2.moonbloom.e + 
                 illusion_shadow3.moonbloom.e

// 6次循环总伤害
illusion_total = illusion_combo * 6

// Q大招伤害
dmg burst1 = Nefer.Burst1({ veil_stacks: 3.0 })
dmg burst2 = Nefer.Burst2({ veil_stacks: 3.0 })
burst_total = burst1.normal.e + burst2.normal.e

// 计算总期望伤害
result = skill_total + illusion_total + burst_total</code></pre>

                        <h4>第4步: 理解代码逻辑</h4>
                        <ul>
                            <li><code>{ veil_stacks: 3.0 }</code> - 角色技能参数(3层面纱)</li>
                            <li><code>.normal.e</code> - 普通伤害的期望值</li>
                            <li><code>.moonbloom.e</code> - 月绽放反应的期望值</li>
                            <li><code>* 2</code> / <code>* 6</code> - 技能释放次数</li>
                        </ul>
                    </div>

                    <div class="tutorial-section">
                        <h3>🎯 更多场景示例</h3>

                        <h4>场景1: 月感电反应(伊涅芙)</h4>
                        <pre><code>// 默认目标函数 一次反应月感电+一次直伤月感电+一次薇尔琪塔放电伤害
// 频率超限回路
dmg talent = Ineffa.TalentOverclocking

//薇尔琪塔放电伤害
dmg talent2 =Ineffa.VilkitaDischarge
result = talent.moonelectro.e+talent.direct_moonelectro.e +talent2.normal.e</code></pre>

                        <h4>场景2: 多种反应混合计算</h4>
                        <pre><code>// 同一技能在不同反应下的伤害最优
dmg skill = Ganyu.Charged4

// 无反应基础伤害
base_dmg = skill.normal.e

// 融化反应伤害
melt_dmg = skill.melt.e

// 总输出选择最优 霜华矢·霜华绽发伤害直伤和融化比例相同
result = base_dmg+melt_dmg</code></pre>

                    </div>

                    <div class="tutorial-section">
                        <h3>❓ 常见问题</h3>
                        <div class="faq">
                            <h4>Q: 如何知道技能是否支持某个反应?</h4>
                            <p>A: 在角色技能列表查看技能说明,或在代码中尝试添加反应后缀(如 .moonbloom.e)。</p>

                            <h4>Q: 什么是 .e / .c / .n ?</h4>
                            <p>A: <code>.e</code>=期望伤害, <code>.c</code>=暴击伤害, <code>.n</code>=非暴击伤害</p>

                            <h4>Q: 技能参数 { veil_stacks: 3.0 } 怎么填?</h4>
                            <p>A: 不同角色参数不同,可参考角色详情或保持默认值。</p>

                            <h4>Q: 月绽放、月感电和月结晶有什么区别?</h4>
                            <p>A: 月绽放=草+水(草系用), 月感电=雷+草(雷系用), 月结晶=岩+元素(岩系用)</p>

                            <h4>Q: 如何在 DSL 中传入多个参数？</h4>
                            <p>A: 
                                在大括号 <code>{ }</code> 中使用逗号分隔多个参数即可。这适用于角色参数和技能参数。<br>
                                <strong>示例:</strong> <code>dmg s = Albedo.Skill({ fatal_count: 4, use_p2: true })</code>
                            </p>

                            <h4>Q: 月曜反应的直接伤害后缀和反应伤害后缀有什么区别?</h4>
                            <p>A: 
                                <strong>反应后缀 (如 .me / .moonelectro)</strong> = 反应触发伤害(通过元素反应触发产生的额外伤害)。<br>
                                <strong>直伤后缀 (如 .dme / .direct_moonelectro)</strong> = 直伤类型(技能说明中直接造成的该类型伤害)。<br>
                                💡 <strong>注意:</strong> 月感电和月结晶区分这两种类型；月绽放目前仅有直伤类型，使用 <code>.mb</code> 或 <code>.dmb</code> 即可。
                            </p>

                            <h4>Q: 为什么某些技能使用 .e 会报错?</h4>
                            <p>A: 部分技能(如伊涅芙的"频率超限回路"、"惩戒敕谕")只有元素反应伤害,没有普通伤害。</p>
                            
                            <h4>Q: 某些技能说明是多段伤害，DSL 中如何计算?</h4>
                            <p>A: 
                                默认情况下，DSL 中的技能伤害变量代表<strong>单段</strong>伤害。如果技能是多段触发且你想计算总伤害，需要在脚本中手动乘上段数。<br>
                                <strong>示例 (哥伦比娅):</strong><br>
                                <code>dmg clean = Columbina.MoondewCleanse</code> // 月露涤荡 (3段伤害)<br>
                                <code>result = clean.mb.e * 3</code> // 乘 3 得到总伤害
                            </p>

                            <div class="error-tip">
                                <p><strong>❌ 错误写法:</strong></p>
                                <pre><code>dmg skill = Ineffa.TalentOverclocking
result = skill.e  // ❌ 报错: Option::unwrap() on None</code></pre>
                                <p><strong>✅ 正确写法:</strong></p>
                                <pre><code>dmg skill = Ineffa.TalentOverclocking
result = skill.moonelectro.e  // ✅ 使用月感电反应</code></pre>
                                <p class="tip-text">💡 这类技能只在触发元素反应时才有伤害,必须使用反应后缀!</p>
                            </div>
                        </div>
                    </div>

                    <div class="next-steps">
                        <h3>🚀 下一步</h3>
                        <ol>
                            <li>浏览 <strong>"角色技能列表"</strong> 熟悉更多角色</li>
                            <li>查看 <strong>"目标函数示例"</strong> / <strong>"元素反应示例"</strong> 标签页的更多示例</li>
                            <li>在编辑器中尝试修改示例代码并运行</li>
                            <li>查看 <strong>"语法参考"</strong> 标签页学习高级功能</li>
                        </ol>
                    </div>
                </div>
            </el-tab-pane>

            <el-tab-pane label="角色技能列表" name="characters">
                <div class="doc-content">
                    <h2>角色与技能变量</h2>
                    <p>以下是所有可用角色及其技能变量名称。使用格式: <code>dmg 变量名 = 角色名.技能名</code></p>
                    
                    <div class="search-box">
                        <el-input
                            v-model="searchQuery"
                            placeholder="搜索角色或技能..."
                            clearable
                            prefix-icon="Search"
                        />
                    </div>

                    <div class="character-list">
                        <div
                            v-for="char in filteredCharacters"
                            :key="char.name"
                            class="character-card"
                        >
                            <div class="character-header">
                                <h3>{{ char.chs || char.name }}</h3>
                                <el-tag :type="getElementColor(char.element)" size="small">
                                    {{ char.element }}
                                </el-tag>
                            </div>
                            <div class="character-info">
                                <p><strong>变量名:</strong> <code>{{ char.name }}</code></p>
                                <p><strong>星级:</strong> {{ char.star }}★</p>
                            </div>
                            <div class="skills">
                                <h4>可用技能 ({{ char.skills.length }}):</h4>
                                <ul>
                                    <li v-for="skill in char.skills" :key="skill.key" class="hover-item">
                                        <div class="skill-item">
                                            <div class="skill-info">
                                                <code>{{ char.name }}.{{ skill.key }}</code>
                                                <span class="skill-desc">{{ skill.name }}</span>
                                            </div>
                                            <el-button 
                                                class="copy-btn" 
                                                link 
                                                :type="lastCopiedId === `${char.name}.${skill.key}` ? 'success' : 'primary'" 
                                                size="small" 
                                                @click="copyToClipboard(`${char.name}.${skill.key}`, `${char.name}.${skill.key}`)"
                                            >{{ lastCopiedId === `${char.name}.${skill.key}` ? '已复制' : '复制' }}</el-button>
                                        </div>
                                    </li>
                                </ul>
                            </div>

                            <div v-if="char.configData.length > 0" class="configs">
                                <h4>角色参数 (Character Config):</h4>
                                <div class="config-desc-box">这些参数通常影响角色全局属性。如果有多个参数，使用逗号分隔。示例: <code>dmg s = {{ char.name }}.Skill({ {{ char.configData[0].name }}: {{ char.configData[0].default }}{{ char.configData[1] ? ', ' + char.configData[1].name + ': ' + char.configData[1].default : '' }} })</code></div>
                                <ul>
                                    <li v-for="config in char.configData" :key="config.name" class="hover-item">
                                        <div class="skill-item">
                                            <div class="skill-info">
                                                <code>{{ config.name }}</code>
                                                <span class="skill-desc">{{ config.title }}{{ formatConfigDesc(config) }}</span>
                                            </div>
                                            <el-button 
                                                class="copy-btn" 
                                                link 
                                                :type="lastCopiedId === `${char.name}.config.${config.name}` ? 'success' : 'primary'" 
                                                size="small" 
                                                @click="copyToClipboard(`${config.name}: ${config.default}`, `${char.name}.config.${config.name}`)"
                                            >{{ lastCopiedId === `${char.name}.config.${config.name}` ? '已复制' : '复制' }}</el-button>
                                        </div>
                                    </li>
                                </ul>
                            </div>

                            <div v-if="char.configSkill.length > 0" class="configs">
                                <h4>技能参数 (Skill Config):</h4>
                                <div class="config-desc-box">这些参数仅影响该技能单次伤害。如果有多个参数，使用逗号分隔。示例: <code>dmg s = {{ char.name }}.{{ char.skills[0]?.key || 'Skill' }}({ {{ char.configSkill[0].name }}: {{ char.configSkill[0].default }}{{ char.configSkill[1] ? ', ' + char.configSkill[1].name + ': ' + char.configSkill[1].default : '' }} })</code></div>
                                <ul>
                                    <li v-for="config in char.configSkill" :key="config.name" class="hover-item">
                                        <div class="skill-item">
                                            <div class="skill-info">
                                                <code>{{ config.name }}</code>
                                                <span class="skill-desc">{{ config.title }}{{ formatConfigDesc(config) }}</span>
                                            </div>
                                            <el-button 
                                                class="copy-btn" 
                                                link 
                                                :type="lastCopiedId === `${char.name}.skillConfig.${config.name}` ? 'success' : 'primary'" 
                                                size="small" 
                                                @click="copyToClipboard(`${config.name}: ${config.default}`, `${char.name}.skillConfig.${config.name}`)"
                                            >{{ lastCopiedId === `${char.name}.skillConfig.${config.name}` ? '已复制' : '复制' }}</el-button>
                                        </div>
                                    </li>
                                </ul>
                            </div>
                            <div class="example">
                                <p class="example-title">示例:</p>
                                <div class="code-container">
                                    <pre><code>dmg skill = {{ char.name }}.{{ char.skills[0]?.key || 'Skill' }}</code></pre>
                                    <el-button 
                                        class="copy-code-btn" 
                                        :type="lastCopiedId === `${char.name}.example` ? 'success' : 'primary'" 
                                        size="small" 
                                        plain
                                        @click="copyToClipboard(`dmg skill = ${char.name}.${char.skills[0]?.key || 'Skill'}`, `${char.name}.example`)"
                                    >{{ lastCopiedId === `${char.name}.example` ? '已复制' : '复制代码' }}</el-button>
                                </div>
                            </div>
                        </div>
                    </div>
                </div>
            </el-tab-pane>

            <el-tab-pane label="目标函数示例" name="target_functions">
                <div class="doc-content">
                    <h2>目标函数 DSL 示例</h2>
                    <p>以下是常用角色的目标函数 DSL 代码。你可以直接复制到编辑器中使用。<strong>注意：目标函数必须将最终结果赋值给 <code>result</code> 变量。</strong></p>
                    
                    <div class="search-box">
                        <el-input
                            v-model="searchQuery"
                            placeholder="搜索角色或描述..."
                            clearable
                            prefix-icon="Search"
                        />
                    </div>

                    <div class="character-list">
                        <div
                            v-for="tf in filteredTargetFunctions"
                            :key="tf.charName + tf.title"
                            class="character-card"
                        >
                            <div class="character-header">
                                <h3>{{ tf.charChs }} - {{ tf.title }}</h3>
                            </div>
                            <div class="character-info">
                                <p>{{ tf.description }}</p>
                            </div>
                            <div class="example">
                                <div class="code-container">
                                    <pre><code>{{ tf.code }}</code></pre>
                                    <el-button 
                                        class="copy-code-btn" 
                                        :type="lastCopiedId === tf.charName + tf.title ? 'success' : 'primary'" 
                                        size="small" 
                                        plain
                                        @click="copyToClipboard(tf.code, tf.charName + tf.title)"
                                    >{{ lastCopiedId === tf.charName + tf.title ? '已复制' : '复制代码' }}</el-button>
                                </div>
                            </div>
                        </div>
                    </div>
                </div>
            </el-tab-pane>

            <el-tab-pane label="元素反应示例" name="reactions">
                <div class="doc-content">
                    <h2>元素反应与角色示例</h2>
                    
                    <div class="tutorial-section">
                        <h3>❄️ 冰系角色 - 融化反应</h3>
                        
                        <h4>甘雨-融化反应</h4>
                        <pre><code>// 甘雨融化流蓄力箭
dmg charged = Ganyu.Charged3
dmg charged2 = Ganyu.Charged4
result = charged.melt.e + charged2.melt.e</code></pre>

                    </div>

                    <div class="tutorial-section">
                        <h3>🌿 草系角色 - 月绽放反应</h3>
                        
                        <h4>奈芙尔-月绽放</h4>
                        <pre><code>// 技能伤害
// 2×E技能 + 6×幻戏完整循环 + Q大招

// E技能（2次）
dmg skill = Nefer.Skill({ veil_stacks: 3.0 })
skill_total = skill.normal.e * 2

// 幻戏自身（普通伤害）
dmg illusion_self1 = Nefer.IllusionSelf1({ veil_stacks: 3.0 })
dmg illusion_self2 = Nefer.IllusionSelf2({ veil_stacks: 3.0 })

// 幻戏虚影（直伤月绽放）
dmg illusion_shadow1 = Nefer.IllusionShadow1({ veil_stacks: 3.0 })
dmg illusion_shadow2 = Nefer.IllusionShadow2({ veil_stacks: 3.0 })
dmg illusion_shadow3 = Nefer.IllusionShadow3({ veil_stacks: 3.0 })

// 单次循环
illusion_combo = illusion_self1.normal.e + illusion_self2.normal.e + 
                 illusion_shadow1.moonbloom.e + 
                 illusion_shadow2.moonbloom.e + 
                 illusion_shadow3.moonbloom.e

// 6次循环
illusion_total = illusion_combo * 6

// Q大招
dmg burst1 = Nefer.Burst1({ veil_stacks: 3.0 })
dmg burst2 = Nefer.Burst2({ veil_stacks: 3.0 })
burst_total = burst1.normal.e + burst2.normal.e

// 总伤害
result = skill_total + illusion_total + burst_total</code></pre>

                        <h4>菈乌玛-月绽放</h4>
                        <pre><code>// 菈乌玛技能的月绽放反应
dmg skill = Lauma.SkillPress

// 月绽放伤害
moonbloom_dmg = skill.direct_moonbloom.e

result = moonbloom_dmg</code></pre>

                        <div class="tip-box">
                            <p><strong>💡 月绽放说明</strong></p>
                            <ul>
                                <li><strong>direct_moonbloom</strong> (别名: moonbloom): 草元素与水元素反应产生的直伤月绽放</li>
                                <li>适用角色: 奈芙尔、菈乌玛等草系角色</li>
                                <li>访问方式: <code>dmg.direct_moonbloom.e</code> 或 <code>dmg.moonbloom.e</code></li>
                            </ul>
                        </div>
                    </div>

                    <div class="tutorial-section">
                        <h3>⚡ 雷系角色 - 月感电反应</h3>
                        
                        <h4>伊涅芙-月感电</h4>
                        <pre><code>// 频率超限回路
dmg talent = Ineffa.TalentOverclocking

//薇尔琪塔放电伤害
dmg talent2 =Ineffa.VilkitaDischarge
result = talent.moonelectro.e+talent.direct_moonelectro.e +talent2.normal.e</code></pre>

                        <h4>菲林斯-月感电</h4>
                        <pre><code>// 菲林斯技能的月感电反应(大招中段)
dmg skill = Flins.BurstMiddleMoonelectro

// 月感电伤害
moonelectro_dmg = skill.moonelectro.e

result = moonelectro_dmg</code></pre>

                        <div class="tip-box">
                            <p><strong>💡 月感电说明</strong></p>
                            <p><strong>月感电有两种伤害类型:</strong></p>
                            <ul>
                                <li><strong>.direct_moonelectro.e</strong> - 直伤月感电: 技能直接造成的月感电伤害(不依赖反应触发)</li>
                                <li><strong>.moonelectro.e</strong> - 反应月感电: 通过雷+草元素反应触发的伤害</li>
                            </ul>
                            <p><strong>如何选择?</strong></p>
                            <ul>
                                <li>如果技能说明中明确提到"月感电伤害",优先使用 <code>.direct_moonelectro.e</code></li>
                                <li>如果只有在元素反应时才有伤害,使用 <code>.moonelectro.e</code></li>
                                <li>大多数情况下两者可以互换使用(moonelectro是direct_moonelectro的别名)</li>
                            </ul>
                            <p><strong>适用角色:</strong> 伊涅芙、菲林斯等雷系角色</p>
                        </div>
                    </div>

                    <div class="tutorial-section">
                        <h3>🪨 岩系角色 - 月结晶反应</h3>
                        
                        <h4>希诺宁-月结晶</h4>
                        <pre><code>// 希诺宁触发的月结晶反应
dmg skill = Xilonen.Normal4

// 月结晶伤害
crystallize_dmg = skill.mooncrystallize.e

result = crystallize_dmg</code></pre>

                        <div class="tip-box">
                            <p><strong>💡 月结晶说明</strong></p>
                            <ul>
                                <li><strong>.mooncrystallize.e</strong>: 反应月结晶(通过岩元素反应触发的伤害)</li>
                                <li><strong>.direct_mooncrystallize.e</strong>: 直伤月结晶(技能直接造成的月结晶伤害)</li>
                                <li>适用角色: 希诺宁、娜维娅等岩系角色</li>
                            </ul>
                        </div>
                    </div>

                    <div class="tutorial-section">
                        <h3>📊 月曜反应对比</h3>
                        <table class="reaction-table">
                            <thead>
                                <tr>
                                    <th>反应类型</th>
                                    <th>元素组合</th>
                                    <th>适用角色</th>
                                    <th>访问方式</th>
                                </tr>
                            </thead>
                            <tbody>
                                <tr>
                                    <td><strong>月绽放</strong></td>
                                    <td>草元素 + 水元素</td>
                                    <td>草系角色</td>
                                    <td><code>.moonbloom.e</code></td>
                                </tr>
                                <tr>
                                    <td><strong>月感电</strong></td>
                                    <td>雷元素 + 草元素</td>
                                    <td>雷系角色</td>
                                    <td><code>.moonelectro.e</code></td>
                                </tr>
                                <tr>
                                    <td><strong>月结晶</strong></td>
                                    <td>岩元素 + 元素</td>
                                    <td>岩系角色</td>
                                    <td><code>.mooncrystallize.e</code></td>
                                </tr>
                            </tbody>
                        </table>
                        <p>💡 月感电与月结晶分为直伤(<code>direct_*</code>)和反应两种类型；月绽放仅有直伤类型。</p>
                    </div>
                </div>
            </el-tab-pane>

            <el-tab-pane label="高级用法" name="advanced">
                <div class="doc-content">
                    <h2>高级技巧</h2>
                    
                    <h3>循环计算</h3>
                    <pre><code>// 计算20秒循环
dmg charged = Ganyu.Charged3
dmg charged2 = Ganyu.Charged4
dmg charged3 = Ganyu.Q1

// 蓄力箭×10 + 爆发×20
total = charged.normal.e * 10 + charged2.normal.e * 10 + charged3.normal.e * 20

result = total</code></pre>

                    <h3>多技能组合</h3>
                    <pre><code>// 奈芙尔完整循环
dmg skill = Nefer.Skill({ veil_stacks: 3.0 })
dmg illusion_self1 = Nefer.IllusionSelf1({ veil_stacks: 3.0 })
dmg illusion_shadow1 = Nefer.IllusionShadow1({ veil_stacks: 3.0 })
dmg burst1 = Nefer.Burst1({ veil_stacks: 3.0 })

skill_total = skill.normal.e * 2
illusion_total = (illusion_self1.normal.e + illusion_shadow1.moonbloom.e) * 6
burst_total = burst1.normal.e

result = skill_total + illusion_total + burst_total</code></pre>

                    <h3>目标伤害接近</h3>
                    <pre><code>// 让暴击伤害接近目标值
dmg e = Yelan.E1
target = 40000
diff = abs(e.normal.c - target)
result = 1 / (diff + 1)</code></pre>
                    <p>💡 使用惩罚函数让优化器寻找最接近目标伤害的配置。差值越小,result越大,越容易被优化器选中。</p>

                    <h3>注意事项</h3>
                    <ul>
                        <li>⚠️ 不是所有技能都有反应伤害,访问不存在的反应类型会报错</li>
                        <li>⚠️ DSL中无圣遗物套装配置,需要在「圣遗物设置」中将「圣遗物特效模式」设置为「手动」并配置参数</li>
                        <li>✅ 参数配置使用花括号: <code>Skill({ param: value })</code></li>
                    </ul>
                </div>
            </el-tab-pane>

            <el-tab-pane label="语法参考" name="syntax">
                <div class="doc-content">
                    <h2>完整语法参考</h2>
                    
                    <h3>伤害声明</h3>
                    <pre><code>// 1. 普通技能伤害 (普通/增幅/激化/月曜反应)
dmg 变量名 = 角色名.技能名
dmg 变量名 = 角色名.技能名({ 参数名: 值 })

// 2. 剧变反应伤害 (扩散/感电/超载/超导/碎冰等)
// 剧变反应不属于特定技能，需使用 transformative 关键字声明
dmg 变量名 = 角色名.transformative</code></pre>

                    <h3>伤害访问</h3>
                    <table>
                        <thead>
                            <tr>
                                <th>访问方式</th>
                                <th>说明</th>
                            </tr>
                        </thead>
                        <tbody>
                            <tr>
                                <td><code>.e</code></td>
                                <td>期望伤害</td>
                            </tr>
                            <tr>
                                <td><code>.c</code></td>
                                <td>暴击伤害</td>
                            </tr>
                            <tr>
                                <td><code>.n</code></td>
                                <td>非暴击伤害</td>
                            </tr>
                        </tbody>
                    </table>

                    <h3>剧变反应 (Transformative)</h3>
                    <p>剧变反应（如超载、扩散等）需要通过特殊的 <code>transformative</code> 声明获取。这类伤害不接受技能参数，其数值仅由角色等级、精通和反应加成决定。</p>
                    <pre><code>dmg trans = Amber.transformative
print(trans.overload) // 获取超载伤害值</code></pre>

                    <h3>反应类型</h3>
                    <table>
                        <thead>
                            <tr>
                                <th>反应名称</th>
                                <th>访问方式</th>
                                <th>说明</th>
                            </tr>
                        </thead>
                        <tbody>
                            <tr>
                                <td>融化</td>
                                <td><code>.melt.e</code></td>
                                <td>火+冰 (增幅反应)</td>
                            </tr>
                            <tr>
                                <td>蒸发</td>
                                <td><code>.vaporize.e</code></td>
                                <td>火+水 (增幅反应)</td>
                            </tr>
                            <tr>
                                <td>超激化</td>
                                <td><code>.aggravate.e</code></td>
                                <td>雷+草 (激化反应)</td>
                            </tr>
                            <tr>
                                <td>蔓激化</td>
                                <td><code>.spread.e</code></td>
                                <td>草+雷 (激化反应)</td>
                            </tr>
                            <tr>
                                <td>月绽放</td>
                                <td><code>.moonbloom.e</code></td>
                                <td>草+水 (月曜直伤)</td>
                            </tr>
                            <tr>
                                <td>月感电</td>
                                <td><code>.direct_moonelectro.e</code> (直伤)<br><code>.moonelectro.e</code> (反应)</td>
                                <td>雷+草 (月曜反应)</td>
                            </tr>
                            <tr>
                                <td>月结晶</td>
                                <td><code>.direct_mooncrystallize.e</code> (直伤)<br><code>.mooncrystallize.e</code> (反应)</td>
                                <td>岩+元素 (月曜反应)</td>
                            </tr>
                            <tr>
                                <td>扩散</td>
                                <td><code>.swirl_pyro</code> / <code>.swirl_hydro</code><br><code>.swirl_electro</code> / <code>.swirl_cryo</code></td>
                                <td>风+对应元素 (剧变反应)</td>
                            </tr>
                            <tr>
                                <td>感电</td>
                                <td><code>.electro_charged</code></td>
                                <td>雷+水 (剧变反应)</td>
                            </tr>
                            <tr>
                                <td>超载</td>
                                <td><code>.overload</code></td>
                                <td>雷+火 (剧变反应)</td>
                            </tr>
                            <tr>
                                <td>超导</td>
                                <td><code>.superconduct</code></td>
                                <td>雷+冰 (剧变反应)</td>
                            </tr>
                            <tr>
                                <td>碎冰</td>
                                <td><code>.shatter</code></td>
                                <td>大剑/岩+冻结 (剧变反应)</td>
                            </tr>
                            <tr>
                                <td>燃烧</td>
                                <td><code>.burning</code></td>
                                <td>火+草 (剧变反应)</td>
                            </tr>
                            <tr>
                                <td>结晶</td>
                                <td><code>.crystallize</code></td>
                                <td>岩+元素 (剧变反应)</td>
                            </tr>
                            <tr>
                                <td>绽放</td>
                                <td><code>.bloom</code></td>
                                <td>水+草 (剧变反应)</td>
                            </tr>
                            <tr>
                                <td>超绽放</td>
                                <td><code>.hyperbloom</code></td>
                                <td>雷+绽放核 (剧变反应)</td>
                            </tr>
                            <tr>
                                <td>烈绽放</td>
                                <td><code>.burgeon</code></td>
                                <td>火+绽放核 (剧变反应)</td>
                            </tr>
                        </tbody>
                    </table>

                    <h3>属性声明</h3>
                    <pre><code>prop 变量名 = 角色名.属性名
// 示例
prop atk = Ganyu.atk</code></pre>

                    <h4>可用属性列表</h4>
                    <table>
                        <thead>
                            <tr>
                                <th>属性名</th>
                                <th>说明</th>
                            </tr>
                        </thead>
                        <tbody>
                            <tr><td><code>atk</code></td><td>攻击力</td></tr>
                            <tr><td><code>def</code></td><td>防御力</td></tr>
                            <tr><td><code>hp</code></td><td>生命值</td></tr>
                            <tr><td><code>em</code></td><td>元素精通</td></tr>
                            <tr><td><code>recharge</code></td><td>元素充能效率</td></tr>
                            <tr><td><code>crit0</code></td><td>暴击率 (面板值)</td></tr>
                            <tr><td><code>cd0</code></td><td>暴击伤害 (面板值)</td></tr>
                            <tr><td><code>heal</code></td><td>治疗加成</td></tr>
                        </tbody>
                    </table>

                    <h3>内置函数</h3>
                    <table>
                        <thead>
                            <tr>
                                <th>函数</th>
                                <th>说明</th>
                                <th>示例</th>
                            </tr>
                        </thead>
                        <tbody>
                            <tr>
                                <td><code>print(...)</code></td>
                                <td>打印一个或多个值</td>
                                <td><code>print(1, "test")</code></td>
                            </tr>
                            <tr>
                                <td><code>type(x)</code></td>
                                <td>获取值的类型</td>
                                <td><code>print(type(a))</code></td>
                            </tr>
                            <tr>
                                <td><code>max(...)</code></td>
                                <td>取最大值 (仅数字)</td>
                                <td><code>m = max(1, 2, 3)</code></td>
                            </tr>
                            <tr>
                                <td><code>min(...)</code></td>
                                <td>取最小值 (仅数字)</td>
                                <td><code>m = min(1, 2, 3)</code></td>
                            </tr>
                            <tr>
                                <td><code>abs(x)</code></td>
                                <td>取绝对值</td>
                                <td><code>a = abs(-10)</code></td>
                            </tr>
                            <tr>
                                <td><code>select(cond, a, b)</code></td>
                                <td>条件选择 (类似三元运算符)</td>
                                <td><code>x = select(a > 0, 1, 0)</code></td>
                            </tr>
                        </tbody>
                    </table>

                    <h3>运算符</h3>
                    <ul>
                        <li><strong>算术:</strong> <code>+</code>, <code>-</code>, <code>*</code>, <code>/</code>, <code>^</code> (幂)</li>
                        <li><strong>比较:</strong> <code>&lt;</code>, <code>&lt;=</code>, <code>&gt;</code>, <code>&gt;=</code>, <code>==</code>, <code>!=</code></li>
                        <li><strong>逻辑:</strong> <code>&&</code> (与), <code>||</code> (或)</li>
                        <li><strong>赋值:</strong> <code>=</code></li>
                    </ul>

                    <h3>注释</h3>
                    <pre><code>// 单行注释
result = value  // 行尾注释</code></pre>
                </div>
            </el-tab-pane>

            <el-tab-pane label="速查手册" name="cheatsheet">
                <div class="doc-content">
                    <h2>📋 DSL 速查手册</h2>
                    <p class="subtitle">快速查找常用语法和元素反应组合</p>

                    <div class="cheatsheet-grid">
                        <!-- 基础语法卡片 -->
                        <div class="cheat-card">
                            <div class="card-header">
                                <span class="icon">📝</span>
                                <h3>基础语法</h3>
                            </div>
                            <div class="card-body">
                                <div class="syntax-item">
                                    <code>dmg x = Char.Skill</code>
                                    <span>声明技能伤害</span>
                                </div>
                                <div class="syntax-item">
                                    <code>x.normal.e</code>
                                    <span>期望伤害</span>
                                </div>
                                <div class="syntax-item">
                                    <code>x.normal.c</code>
                                    <span>暴击伤害</span>
                                </div>
                                <div class="syntax-item">
                                    <code>x.normal.n</code>
                                    <span>非暴击伤害</span>
                                </div>
                                <div class="syntax-item">
                                    <code>result = x.normal.e * 5</code>
                                    <span>计算总伤害</span>
                                </div>
                            </div>
                        </div>

                        <!-- 属性与函数 -->
                        <div class="cheat-card">
                            <div class="card-header">
                                <span class="icon">🔧</span>
                                <h3>属性与函数</h3>
                            </div>
                            <div class="card-body">
                                <div class="syntax-item">
                                    <code>prop p = Char.atk</code>
                                    <span>获取属性(atk/def/hp/em/recharge/crit0/cd0/heal)</span>
                                </div>
                                <div class="syntax-item">
                                    <code>print(x, y)</code>
                                    <span>打印数值</span>
                                </div>
                                <div class="syntax-item">
                                    <code>max(a, b)</code>
                                    <span>取最大值</span>
                                </div>
                                <div class="syntax-item">
                                    <code>min(a, b)</code>
                                    <span>取最小值</span>
                                </div>
                            </div>
                        </div>

                        <!-- 火元素反应 -->
                        <div class="cheat-card element-pyro">
                            <div class="card-header">
                                <span class="icon">🔥</span>
                                <h3>火元素反应</h3>
                            </div>
                            <div class="card-body">
                                <div class="reaction-item">
                                    <strong>融化 (火→冰)</strong>
                                    <code>x.melt.e</code>
                                    <span class="multiplier">×2.0</span>
                                </div>
                                <div class="reaction-item">
                                    <strong>蒸发 (火→水)</strong>
                                    <code>x.vaporize.e</code>
                                    <span class="multiplier">×1.5</span>
                                </div>
                                <div class="example-box">
                                    <strong>示例:</strong> 胡桃蒸发
                                    <pre><code>dmg charged_atk = HuTao.Charged({ after_e: true })
result = charged_atk.vaporize.e</code></pre>
                                </div>
                            </div>
                        </div>

                        <!-- 冰元素反应 -->
                        <div class="cheat-card element-cryo">
                            <div class="card-header">
                                <span class="icon">❄️</span>
                                <h3>冰元素反应</h3>
                            </div>
                            <div class="card-body">
                                <div class="reaction-item">
                                    <strong>融化 (冰→火)</strong>
                                    <code>x.melt.e</code>
                                    <span class="multiplier">×1.5</span>
                                </div>
                                <div class="reaction-item">
                                    <strong>冻结融化</strong>
                                    <code>x.melt2.e</code>
                                    <span class="multiplier">冻结增伤</span>
                                </div>
                                <div class="example-box">
                                    <strong>示例:</strong> 甘雨融化
                                    <pre><code>dmg charged = Ganyu.Charged3
result = charged.melt.e</code></pre>
                                </div>
                            </div>
                        </div>

                        <!-- 草元素反应 -->
                        <div class="cheat-card element-dendro">
                            <div class="card-header">
                                <span class="icon">🌿</span>
                                <h3>草元素反应</h3>
                            </div>
                            <div class="card-body">
                                <div class="reaction-item">
                                    <strong>蔓激化 (草→雷)</strong>
                                    <code>x.spread.e</code>
                                    <span class="multiplier">加算伤害</span>
                                </div>
                                <div class="reaction-item">
                                    <strong>月绽放 (草+水)</strong>
                                    <code>x.moonbloom.e</code>
                                    <span class="multiplier">直伤月曜</span>
                                </div>
                                <div class="example-box">
                                    <strong>示例:</strong> 奈芙尔月绽放
                                    <pre><code>dmg s = Nefer.IllusionShadow1
result = s.moonbloom.e</code></pre>
                                </div>
                            </div>
                        </div>

                        <!-- 雷元素反应 -->
                        <div class="cheat-card element-electro">
                            <div class="card-header">
                                <span class="icon">⚡</span>
                                <h3>雷元素反应</h3>
                            </div>
                            <div class="card-body">
                                <div class="reaction-item">
                                    <strong>超激化 (雷→草)</strong>
                                    <code>x.aggravate.e</code>
                                    <span class="multiplier">加算伤害</span>
                                </div>
                                <div class="reaction-item">
                                    <strong>月感电 (雷+草)</strong>
                                    <code>x.moonelectro.e</code>
                                    <span class="multiplier">直伤月曜</span>
                                </div>
                                <div class="example-box">
                                    <strong>示例:</strong> 伊涅芙月感电
                                    <pre><code>dmg s = Ineffa.TalentOverclocking
result = s.moonelectro.e</code></pre>
                                </div>
                            </div>
                        </div>

                        <!-- 岩元素反应 -->
                        <div class="cheat-card element-geo">
                            <div class="card-header">
                                <span class="icon">🪨</span>
                                <h3>岩元素反应</h3>
                            </div>
                            <div class="card-body">
                                <div class="reaction-item">
                                    <strong>月结晶 (岩+元素)</strong>
                                    <code>x.mooncrystallize.e</code>
                                    <span class="multiplier">直伤月曜</span>
                                </div>
                                <div class="reaction-item">
                                    <strong>普通结晶</strong>
                                    <code>x.crystallize</code>
                                    <span class="note">剧变/护盾</span>
                                </div>
                                <div class="example-box">
                                    <strong>示例:</strong> 希诺宁月结晶
                                    <pre><code>dmg s = Xilonen.Normal4
result = s.mooncrystallize.e</code></pre>
                                </div>
                            </div>
                        </div>

                        <!-- 水元素反应 -->
                        <div class="cheat-card element-hydro">
                            <div class="card-header">
                                <span class="icon">💧</span>
                                <h3>水元素反应</h3>
                            </div>
                            <div class="card-body">
                                <div class="reaction-item">
                                    <strong>蒸发 (水→火)</strong>
                                    <code>x.vaporize.e</code>
                                    <span class="multiplier">×2.0</span>
                                </div>
                                <div class="reaction-item">
                                    <strong>冻结</strong>
                                    <span class="note">配合冰系角色</span>
                                </div>
                                <div class="example-box">
                                    <strong>示例:</strong> 夜兰蒸发
                                    <pre><code>dmg burst = Yelan.Q2
result = burst.vaporize.e</code></pre>
                                </div>
                            </div>
                        </div>

                        <!-- 剧变反应 -->
                        <div class="cheat-card">
                            <div class="card-header">
                                <span class="icon">💥</span>
                                <h3>剧变反应</h3>
                            </div>
                            <div class="card-body">
                                <div class="reaction-item">
                                    <strong>扩散 (风+火/水/雷/冰)</strong>
                                    <code>x.swirl_pyro</code> / <code>x.swirl_hydro</code> / <code>x.swirl_electro</code>/ <code>x.swirl_cryo</code>
                                </div>
                                <div class="reaction-item">
                                    <strong>感电 (雷+水)</strong>
                                    <code>x.electro_charged</code>
                                </div>
                                <div class="reaction-item">
                                    <strong>超载 (雷+火)</strong>
                                    <code>x.overload</code>
                                </div>
                                <div class="reaction-item">
                                    <strong>超导 (雷+冰)</strong>
                                    <code>x.superconduct</code>
                                </div>
                                <div class="reaction-item">
                                    <strong>绽放 (水+草)</strong>
                                    <code>x.bloom</code>
                                </div>
                                <div class="reaction-item">
                                    <strong>超绽放 (雷+绽放核)</strong>
                                    <code>x.hyperbloom</code>
                                </div>
                                <div class="reaction-item">
                                    <strong>烈绽放 (火+绽放核)</strong>
                                    <code>x.burgeon</code>
                                </div>
                            </div>
                        </div>

                        <!-- 常用技能参数 -->
                        <div class="cheat-card">
                            <div class="card-header">
                                <span class="icon">⚙️</span>
                                <h3>常用参数</h3>
                            </div>
                            <div class="card-body">
                                <div class="param-item">
                                    <strong>奈芙尔面纱层数:</strong>
                                    <code>{ veil_stacks: 3.0 }</code>
                                </div>
                                <div class="param-item">
                                    <strong>胡桃生命低于50%:</strong>
                                    <code>{ hp_below_50: 1.0 }</code>
                                </div>
                                <div class="param-item">
                                    <strong>夜兰队伍元素:</strong>
                                    <code>{ team_count: 4.0 }</code>
                                </div>
                                <div class="note-box">
                                    💡 参数默认值通常已优化,可不填
                                </div>
                            </div>
                        </div>

                        <!-- 计算技巧 -->
                        <div class="cheat-card">
                            <div class="card-header">
                                <span class="icon">💡</span>
                                <h3>计算技巧</h3>
                            </div>
                            <div class="card-body">
                                <div class="tip-item">
                                    <strong>多技能累加</strong>
                                    <pre><code>total = skill1.e + skill2.e + burst.e</code></pre>
                                </div>
                                <div class="tip-item">
                                    <strong>循环次数计算</strong>
                                    <pre><code>cycle_dmg = skill.e * 3 + burst.e
result = cycle_dmg * 2  // 2个循环</code></pre>
                                </div>
                                <div class="tip-item">
                                    <strong>DPS计算</strong>
                                    <pre><code>total = skill.e * 10
dps = total / 20  // 20秒循环</code></pre>
                                </div>
                            </div>
                        </div>

                        <!-- 常见错误 -->
                        <div class="cheat-card error-card">
                            <div class="card-header">
                                <span class="icon">⚠️</span>
                                <h3>常见错误</h3>
                            </div>
                            <div class="card-body">
                                <div class="error-item">
                                    <span class="error-mark">❌</span>
                                    <code>dmg skill = ganyu.Charged2</code>
                                    <span class="error-note">角色名首字母要大写</span>
                                </div>
                                <div class="error-item">
                                    <span class="error-mark">❌</span>
                                    <code>result = skill.melt</code>
                                    <span class="error-note">需要加 .e/.c/.n</span>
                                </div>
                                <div class="error-item">
                                    <span class="error-mark">❌</span>
                                    <code>x.frozen.e</code>
                                    <span class="error-note">冻结不是独立反应</span>
                                </div>
                                <div class="error-item">
                                    <span class="error-mark">❌</span>
                                    <code>dmg t = Ineffa.TalentOverclocking<br>result = t.e</code>
                                    <span class="error-note">部分技能只有反应伤害,无普通伤害</span>
                                </div>
                                <div class="error-item">
                                    <span class="success-mark">✅</span>
                                    <code>dmg skill = Ganyu.Charged3<br>result = skill.melt.e</code>
                                    <span class="success-note">正确写法</span>
                                </div>
                                <div class="error-item">
                                    <span class="success-mark">✅</span>
                                    <code>dmg t = Ineffa.TalentOverclocking<br>result = t.moonelectro.e</code>
                                    <span class="success-note">特殊技能(月曜反应类)必须使用反应后缀</span>
                                </div>
                            </div>
                        </div>
                    </div>

                    <div class="quick-reference">
                        <h3>⚡ 快速查询表</h3>
                        <table class="reference-table">
                            <thead>
                                <tr>
                                    <th>需求</th>
                                    <th>查找位置</th>
                                    <th>示例</th>
                                </tr>
                            </thead>
                            <tbody>
                                <tr>
                                    <td>角色技能名称</td>
                                    <td>→ <strong>角色技能列表</strong> 标签页</td>
                                    <td>搜索"甘雨"找到 Charged2</td>
                                </tr>
                                <tr>
                                    <td>元素反应倍率</td>
                                    <td>→ 本页面反应卡片</td>
                                    <td>融化×2.0 / 蒸发×1.5</td>
                                </tr>
                                <tr>
                                    <td>完整代码示例</td>
                                    <td>→ <strong>目标函数示例</strong> 标签页</td>
                                    <td>奈芙尔完整循环代码</td>
                                </tr>
                                <tr>
                                    <td>语法规则</td>
                                    <td>→ <strong>语法参考</strong> 标签页</td>
                                    <td>运算符、注释规则</td>
                                </tr>
                                <tr>
                                    <td>从零学习</td>
                                    <td>→ <strong>快速开始</strong> 标签页</td>
                                    <td>手把手教程</td>
                                </tr>
                            </tbody>
                        </table>
                    </div>
                </div>
            </el-tab-pane>
        </el-tabs>
    </div>
</template>

<script setup lang="ts">
import { ref, computed } from 'vue'
import * as characterMeta from '@/assets/_gen_character'
import damageEnums from '@/assets/_gen_damage_enums'
import { useI18n } from '@/i18n/i18n'

const activeTab = ref('quickstart')
const searchQuery = ref('')
const { ta } = useI18n()

// 用于记录最近复制的项目，以便在按钮上显示反馈
const lastCopiedId = ref('')

// 目标函数 DSL 信息接口
interface TargetFunctionDSLInfo {
    charName: string
    charChs: string
    title: string
    code: string
    description: string
}

const targetFunctionDSLs = ref<TargetFunctionDSLInfo[]>([
    {
        charName: 'Wriothesley',
        charChs: '莱欧斯利',
        title: '辉映·星超导连段',
        description: '一套寒烈的惩裁普攻连段：第一、二段普通伤害 + 第三段星超导 + 第四段两次普通伤害 + 第五段星超导 + 天辉·凌跃拳星超导 + 六命冰锥星超导×2。命座效果由当前角色命座自动应用。',
        code: `// 莱欧斯利 - 辉映·星超导连段
// 使用「寒烈的惩裁」与辉映·星超导状态
// 当前角色命座会自动影响一命增伤、二命五层倍率和六命暴击属性

dmg n1 = Wriothesley.Normal1({ under_chilling_penalty: true, stellar_conduct_state: true })
dmg n2 = Wriothesley.Normal2({ under_chilling_penalty: true, stellar_conduct_state: true })
dmg n3_sc = Wriothesley.Normal3Stellar({ under_chilling_penalty: true, stellar_conduct_state: true })
dmg n4 = Wriothesley.Normal4Div2({ under_chilling_penalty: true, stellar_conduct_state: true })
dmg n5_sc = Wriothesley.Normal5Stellar({ under_chilling_penalty: true, stellar_conduct_state: true })
dmg tianhui_sc = Wriothesley.TianhuiVaultStellar({ under_chilling_penalty: true, stellar_conduct_state: true })
dmg normal5_ice_cone_sc = Wriothesley.Normal5C6IceConeStellar({ under_chilling_penalty: true, stellar_conduct_state: true })
dmg tianhui_ice_cone_sc = Wriothesley.TianhuiVaultC6IceConeStellar({ under_chilling_penalty: true, stellar_conduct_state: true })

result = n1.normal.e
       + n2.normal.e
       + n3_sc.direct_stellarconduct.e
       + n4.normal.e * 2
       + n5_sc.direct_stellarconduct.e
       + tianhui_sc.direct_stellarconduct.e
    + normal5_ice_cone_sc.direct_stellarconduct.e
    + tianhui_ice_cone_sc.direct_stellarconduct.e`
    },
    {
        charName: 'AetherCryo',
        charChs: '冰旅行者',
        title: '聚冰成锋完整连段',
        description: '三轮一、二段普攻 + 低空坠地冲击 + 冰凝重击 + 聚冰成锋。示例固定为星超导，仅声明当前分支需要的6个技能；满8层寒辉时投矛5次，否则将 burst_hits 改为3。',
        code: `// 冰旅行者 - 聚冰成锋完整连段
    // 本示例固定为星超导与满8层寒辉
    // 寒辉未满8层时，将 burst_hits 改为3

    dmg n1 = AetherCryo.Normal1({ e_infusion: true, radiance_mode: 1 })
    dmg n2 = AetherCryo.Normal2({ e_infusion: true, radiance_mode: 1 })
dmg plunge = AetherCryo.Plunging2({ e_infusion: true, radiance_mode: 1 })
    dmg charged1 = AetherCryo.ChargedIceCondensation1({ e_infusion: true, radiance_mode: 1 })
    dmg charged2 = AetherCryo.ChargedIceCondensation2({ e_infusion: true, radiance_mode: 1 })
    dmg burst = AetherCryo.StellarBurst({ e_infusion: true, radiance_mode: 1 })

    burst_hits = 5

    result = (n1.normal.e + n2.normal.e) * 3
       + plunge.normal.e
           + charged1.direct_stellarconduct.e
           + charged2.direct_stellarconduct.e
           + burst.direct_stellarconduct.e * burst_hits`
    },
    {
        charName: 'Odette',
        charChs: '奥黛塔',
        title: '破晓终奏',
        description: '最大化破晓终奏星超导期望伤害。极星辉域层数由元素共鸣 Buff 配置，DSL 只负责声明技能伤害。',
        code: `// 奥黛塔 - 破晓终奏
// 默认目标：破晓终奏星超导期望伤害
// 极星辉域层数请在元素共鸣 Buff 中配置，范围 0-12

    dmg coda = Odette.CodaStellarConduct

result = coda.direct_stellarconduct.e`
    },
    {
        charName: 'Alyosha',
        charChs: '阿罗夏',
        title: '守猎进踞',
        description: '最大化一次元素战技与完整元素爆发期间的伤害及治疗总量。默认按0-1命的7次攻击计算；二命及以上将 attack_count 改为10，四命及以上将 c4_enabled 改为1。',
        code: `// 阿罗夏 - 守猎进踞
// 默认目标：一次元素战技 + 完整元素爆发期间的伤害与治疗总量
// 0-1命：attack_count = 7，c4_enabled = 0
// 2-3命：attack_count = 10，c4_enabled = 0
// 4命及以上：attack_count = 10，c4_enabled = 1

attack_count = 7
c4_enabled = 0

dmg e = Alyosha.EPress
dmg field = Alyosha.QField
dmg tugarin = Alyosha.QTugarin
dmg heal = Alyosha.QTugarinHeal
dmg c4_heal = Alyosha.C4TugarinHeal

result = e.normal.e
       + attack_count * (field.normal.e + tugarin.normal.e)
       + attack_count * (heal.normal.e + c4_heal.normal.e * c4_enabled)`
    },
    {
        charName: 'Nicole',
        charChs: '尼可',
        title: '喧寂于心',
        description: '辅助型角色：最大化攻击力，同时满足充能需求（默认 1.0）。result = atk_excl × min(recharge, demand)',
        code: `demand = 1.0        // 充能需求

// 取角色当前属性
// 注意：使用 atk_excl (不含二次转换) 而非 atk，避免尼可"虚己之赐"自加 60% ATK 双重计入
prop atk_excl = Nicole.atk_excl
prop recharge = Nicole.recharge

recharge_eff = min(recharge, demand)

result = atk_excl * recharge_eff`
    },
    {
        charName: 'Sandrone',
        charChs: '桑多涅',
        title: '镜水析谬',
        description: '输出型角色：最大化重击「冷凝射线·星超导」期望伤害。星超导基础倍率由元素共鸣 Buff 中的极星辉域层数决定。',
        code: `// 桑多涅 - 镜水析谬
// 目标：重击冷凝射线·星超导期望伤害
// 参数说明：
// c2_ray_stacks       二命冷凝射线暴击伤害层数，范围 0-3
// stellarconduct_hits 星超导伤害次数，范围 0-12；用于计算星超导基础倍率
// 极星辉域层数请在元素共鸣 Buff 中配置，范围 0-12

dmg ray = Sandrone.ChargedRayStellar({
    c2_ray_stacks: 0.0,
    stellarconduct_hits: 0.0
})

result = ray.direct_stellarconduct.e`
    },
    {
        charName: 'Lohen',
        charChs: '洛恩',
        title: '奇谋诡道一轮循环',
        description: '洛恩一轮奇谋循环：裁罚遂成(Q) ×6 + 镂骨彻心(E) ×4×3 + 一套奇谋普攻(N1-N5)。',
        code: `// 1. 取技能伤害
dmg q       = Lohen.Q1            // 裁罚遂成 (Q 主伤)
dmg e_carve = Lohen.ECarve        // 镂骨彻心 (特殊E)

// 奇谋 (Covert) 形态下普攻：N1-N4 + N5 两段 (Normal51 / Normal52)
dmg n1  = Lohen.CovertNormal1
dmg n2  = Lohen.CovertNormal2
dmg n3  = Lohen.CovertNormal3
dmg n4  = Lohen.CovertNormal4
dmg n5a = Lohen.CovertNormal51
dmg n5b = Lohen.CovertNormal52

// 2. 一轮循环：Q ×6 段 + 镂骨彻心 ×4×3 + 一套普攻
q_total      = q.normal.e * 6
ecarve_total = e_carve.normal.e * 4 * 3
na_total     = n1.normal.e + n2.normal.e + n3.normal.e + n4.normal.e + n5a.normal.e + n5b.normal.e

// 3. 总伤害
result = q_total + ecarve_total + na_total`
    },
    {
        charName: 'Prune',
        charChs: '布伦妮',
        title: '默认（4000 攻击力优先）',
        description: '辅助型角色：优先堆满 4000 攻击力（拉满「振铃同心」加成），然后最大化期望伤害：E1 + Q1 + Q2 + 四元素裁魔锤(火/水/冰/雷各 1 次)',
        code: `// 技能伤害定义：E1 + Q1 + Q2 + 四元素裁魔锤
dmg e1 = Prune.E1
dmg q1 = Prune.Q1
dmg q2 = Prune.Q2
dmg h1 = Prune.A1HammerPyro
dmg h2 = Prune.A1HammerHydro
dmg h3 = Prune.A1HammerCryo
dmg h4 = Prune.A1HammerElectro

// 总伤害
dmg_total = e1.normal.e + q1.normal.e + q2.normal.e
          + h1.normal.e + h2.normal.e + h3.normal.e + h4.normal.e

// 4000 攻击力优先：低于 4000 时按 (atk/4000)^2 折扣伤害
//                 atk 线性项作为梯度引导，伤害低时也能感知 ATK 提升
prop atk = Prune.atk
atk_factor = min(atk / 4000, 1)
result = dmg_total * atk_factor * atk_factor + atk`
    },
    {
        charName: 'Linnea',
        charChs: '莉奈娅',
        title: '莉奈娅-默认',
        description: '使得期望伤害最大：露米百万吨重锤伤害',
        code: `dmg e1 = Linnea.EHit
dmg e2 = Linnea.EHeavy
dmg e3 = Linnea.EMega

// 露米捶捶乱打伤害*2+露米加力重锤伤害
//result = e1.normal.e*2 +e2.direct_mooncrystallize.e

//露米百万吨重锤伤害
result = e3.direct_mooncrystallize.e`
    },
    {
        charName: 'Varka',
        charChs: '法尔伽',
        title: '默认目标函数',
        description: '使得期望伤害最大：E + (狂飙突进1-5 + 四风将起) * 2 + Q1 + Q2',
        code: `// 技能伤害定义
dmg e = Varka.E
dmg m1 = Varka.ModeNormal1
dmg m2_1 = Varka.ModeNormal2_1
dmg m2_2 = Varka.ModeNormal2_2
dmg m3_1 = Varka.ModeNormal3_1
dmg m3_2 = Varka.ModeNormal3_2
dmg m4_1 = Varka.ModeNormal4_1
dmg m4_2 = Varka.ModeNormal4_2
dmg m5_1 = Varka.ModeNormal5_1
dmg m5_2 = Varka.ModeNormal5_2
dmg se1 = Varka.SpecialE1
dmg se2 = Varka.SpecialE2
dmg q1 = Varka.Q1
dmg q2 = Varka.Q2

// 期望伤害公式：E + (狂飙突进1-5 + 四风将起) * 2 + Q1 + Q2
result = e.normal.e + (
    m1.normal.e + m2_1.normal.e + m2_2.normal.e + 
    m3_1.normal.e + m3_2.normal.e + 
    m4_1.normal.e + m4_2.normal.e + 
    m5_1.normal.e + m5_2.normal.e + 
    se1.normal.e + se2.normal.e
) * 2 + q1.normal.e + q2.normal.e`
    },
    {
        charName: 'Zibai',
        charChs: '兹白',
        title: '默认目标函数',
        description: '月转时隙一到四段伤害+月转时隙第四段额外伤害+灵驹飞踏第一段伤害+灵驹飞踏第二段伤害',
        code: `dmg a1 = Zibai.IntervalNormal1
dmg a2 = Zibai.IntervalNormal2
dmg a3 = Zibai.IntervalNormal3
dmg a4 = Zibai.IntervalNormal4
dmg a5 = Zibai.IntervalExtra

dmg e1 = Zibai.Kick1
dmg e2 = Zibai.Kick2


result = a1.normal.e+a2.normal.e+a3.normal.e * 2.0 +a4.normal.e+a5.direct_mooncrystallize.e+e1.normal.e+e2.direct_mooncrystallize.e`
    },
    {
        charName: 'Durin',
        charChs: '杜林',
        title: '默认循环伤害',
        description: '模拟杜林的一轮完整循环伤害：转变·黑度之否(E) + 黑度法·如星阴燃(Q) + 黑蚀之龙(Q) x 16',
        code: `// 杜林 (Durin) 默认循环伤害模拟
dmg e1 = Durin.EBlack1
dmg e2 = Durin.EBlack2
dmg e3 = Durin.EBlack3

dmg q1 = Durin.QBlack1
dmg q2 = Durin.QBlack2
dmg q3 = Durin.QBlack3

dmg q_dragon = Durin.QBlackDragon

result = e1.normal.e + e2.normal.e + e3.normal.e + 
         q1.normal.e + q2.normal.e + q3.normal.e + 
         q_dragon.normal.e * 16`
    },
    {
        charName: 'Nefer',
        charChs: '奈芙尔',
        title: '月绽放完整循环',
        description: '模拟奈芙尔的一轮完整循环伤害：2次E + 6次幻戏循环 + Q大招',
        code: `// ========== 奈芙尔月绽放完整计算 ==========

// E技能伤害(2次)
dmg skill = Nefer.Skill({ veil_stacks: 3.0 })
skill_total = skill.normal.e * 2

// 幻戏自身-普通伤害
dmg illusion_self1 = Nefer.IllusionSelf1({ veil_stacks: 3.0 })
dmg illusion_self2 = Nefer.IllusionSelf2({ veil_stacks: 3.0 })

// 幻戏虚影-月绽放伤害(草+水反应)
dmg illusion_shadow1 = Nefer.IllusionShadow1({ veil_stacks: 3.0 })
dmg illusion_shadow2 = Nefer.IllusionShadow2({ veil_stacks: 3.0 })
dmg illusion_shadow3 = Nefer.IllusionShadow3({ veil_stacks: 3.0 })

// 单次幻戏循环伤害
illusion_combo = illusion_self1.normal.e + 
                 illusion_self2.normal.e + 
                 illusion_shadow1.moonbloom.e + 
                 illusion_shadow2.moonbloom.e + 
                 illusion_shadow3.moonbloom.e

// 6次循环总伤害
illusion_total = illusion_combo * 6

// Q大招伤害
dmg burst1 = Nefer.Burst1({ veil_stacks: 3.0 })
dmg burst2 = Nefer.Burst2({ veil_stacks: 3.0 })
burst_total = burst1.normal.e + burst2.normal.e

// 计算总期望伤害
result = skill_total + illusion_total + burst_total`
    },
    {
        charName: 'YaeMiko',
        charChs: '八重神子',
        title: '杀生樱·星超导',
        description: '三次杀生樱伤害与一次「祓所之讬宣：落雷·星超导」的总期望伤害。默认使用叁阶杀生樱；二命及以上将 c2_enabled 改为 1，切换为肆阶杀生樱。',
        code: `// 八重神子 - 杀生樱·星超导
// 目标：杀生樱伤害 ×3 + 祓所之讬宣：落雷·星超导
// 0-1命：c2_enabled = 0，使用叁阶杀生樱
// 2命及以上：c2_enabled = 1，使用肆阶杀生樱

c2_enabled = 0

dmg sakura3 = YaeMiko.E3
dmg sakura4 = YaeMiko.E4
dmg stellar = YaeMiko.A4LightningStellar

sakura = select(c2_enabled > 0, sakura4.normal.e, sakura3.normal.e)

result = sakura * 3 + stellar.direct_stellarconduct.e`
    },
    {
        charName: 'Ganyu',
        charChs: '甘雨',
        title: '融化流蓄力箭',
        description: '计算甘雨二段蓄力箭（霜华矢+霜华绽发）的融化伤害',
        code: `// 甘雨融化流蓄力箭
dmg charged = Ganyu.Charged3
dmg charged2 = Ganyu.Charged4
result = charged.melt.e + charged2.melt.e`
    },
    {
        charName: 'HuTao',
        charChs: '胡桃',
        title: '蒸发流重击',
        description: '计算胡桃开启 E 技能后的蒸发重击伤害',
        code: `// 胡桃蒸发重击
// 注意：胡桃需要开启 E 技能(after_e=true)才能获得火元素附魔，否则重击为物理伤害，无法触发蒸发
dmg charged = HuTao.Charged({ after_e: true })
result = charged.vaporize.e`
    },
    {
        charName: 'Ineffa',
        charChs: '伊涅芙',
        title: '月感电',
        description: '一次反应月感电+一次直伤月感电+一次薇尔琪塔放电伤害',
        code: `// 频率超限回路
dmg talent = Ineffa.TalentOverclocking

//薇尔琪塔放电伤害
dmg talent2 =Ineffa.VilkitaDischarge
result = talent.moonelectro.e+talent.direct_moonelectro.e +talent2.normal.e`
    },
    {
        charName: 'Columbina',
        charChs: '哥伦比娅',
        title: '默认循环伤害',
        description: '模拟哥伦比娅的一轮完整循环伤害：万古潮汐(E) + 她的乡愁(Q) + 引力涟漪 x 12 + 4轮月曜混合反应',
        code: `// ========== 哥伦比娅 (Columbina) 一轮伤害计算 ==========

// 1. 定义应用比例 (模拟目标函数配置)
demand = 1.9         // 充能需求
me_ratio = 1.0       // 月感电比例
mb_ratio = 0.0       // 月绽放比例
mc_ratio = 0.0       // 月结晶比例

// 2. 获取各项技能伤害
dmg e = Columbina.EDmg               // 万古潮汐
dmg q = Columbina.QDmg               // 她的乡愁
dmg e_cont = Columbina.EContinuous   // 引力涟漪 (持续伤害)

// 获取引力干涉的三种月曜反应部分
dmg t_me = Columbina.EInterferenceCharged
dmg t_mb = Columbina.EInterferenceBloom
dmg t_mc = Columbina.EInterferenceCrystallize

// 3. 计算引力干涉总伤害 (4轮循环)
// 使用别名: .dme (直伤雷), .mb (月绽放), .dmc (直伤岩)
// 注意: 引力干涉·月绽放 (t_mb) 为 5 段伤害，计算总额时需乘以 5
interference = (t_me.dme.e * me_ratio + t_mb.mb.e * 5 * mb_ratio + t_mc.dmc.e * mc_ratio) * 4

// 4. 计算一轮总期望伤害
// 总伤害 = E + Q + 持续伤害*12 + 引力干涉伤害
total_dmg = e.normal.e + q.normal.e + e_cont.normal.e * 12 + interference

// 5. 计算充能效率收益 (模仿目标函数中的 recharge_ratio)
prop recharge = Columbina.recharge
recharge_ratio = min(recharge, demand) / demand

// 最终结果输出
result = total_dmg * recharge_ratio`
    },
    {
        charName: 'Chasca',
        charChs: '恰斯卡',
        title: '多元素反应循环',
        description: '模拟恰斯卡的一轮综合输出：2颗追影弹(风) + 火/水/冰/雷各含反应的转化弹',
        code: `// 恰斯卡 (Chasca) 多元素反应循环
// 1. 声明技能伤害
// 基础追影弹(风)
dmg e3 = Chasca.E3
// 焕光追影弹(转化)
dmg pyro = Chasca.E4Pyro
dmg hydro = Chasca.E4Hydro
dmg cryo = Chasca.E4Cryo
dmg electro = Chasca.E4Electro
dmg transformative = Chasca.transformative


// 2. 反应计算（权重依实际场景调整）
// 火弹(20%常规, 40%蒸发, 40%融化)
p = pyro.normal.e * 0.2 + pyro.vaporize.e * 0.4 + pyro.melt.e * 0.4
// 水弹(50%常规, 50%蒸发)
h = hydro.normal.e * 0.5 + hydro.vaporize.e * 0.5
// 冰弹(50%常规, 50%融化)
c = cryo.normal.e * 0.5 + cryo.melt.e * 0.5
// 雷弹(本体 + 0.5次超载)
e = electro.normal.e + transformative.overload * 0.5
// 风弹(2本体+50%扩散)
x = e3.normal.e * 2 +transformative.swirl_pyro* 0.5* 2

// 3. 总计：2颗风弹 + 4颗转化弹
result = p + h + c + e +x`
    },
    {
        charName: 'Vesna',
        charChs: '薇斯纳',
        title: '薇斯纳-雪宴之锋',
        description: '最大化翔风剑·三阶灵剑最终段的星扩散期望伤害。默认按巡风列装状态、6层整肃计算；薇斯纳角色配置及命座效果由当前角色配置应用。',
        code: `// 薇斯纳 - 三阶灵剑·星扩散
// 默认使用角色配置中的巡风列装状态与整肃层数
// 伤害类型为直伤星扩散，不是风元素普通伤害

dmg sword = Vesna.SwordSpirit3FinalStellarSwirl

result = sword.direct_stellarswirl.e`
    },
    {
        charName: 'Vodyanitsa',
        charChs: '沃雅妮莎',
        title: '沃雅妮莎-幽歌萦渊',
        description: '最大化沃雅妮莎的生命值上限。',
        code: `// 沃雅妮莎 - 最大生命值
prop hp = Vodyanitsa.hp

result = hp`
    },
    {
        charName: 'Anastasya',
        charChs: '安娜丝塔夏',
        title: '安娜丝塔夏-默认（星超导）',
        description: '默认输出（目标函数「伤害类型」选择星超导）：E·圣佑之枪1-5段星超导 + Q·裁灭1-3段星超导 + 永夜将明星超导伤害。荣耀加护、辉映·星烁等状态与命座效果由当前角色配置应用。',
        code: `// 安娜丝塔夏 - 默认输出（星超导）
// 目标函数选项「伤害类型」选择「星超导」
// 荣耀加护、辉映·星烁等状态请在角色配置中调整

dmg spear1 = Anastasya.Spear1StellarConduct
dmg spear2 = Anastasya.Spear2StellarConduct
dmg spear3 = Anastasya.Spear3StellarConduct
dmg spear4 = Anastasya.Spear4StellarConduct
dmg spear5 = Anastasya.Spear5StellarConduct
dmg slam1 = Anastasya.Slam1StellarConduct
dmg slam2 = Anastasya.Slam2StellarConduct
dmg slam3 = Anastasya.Slam3StellarConduct
dmg burst = Anastasya.BurstGloryStellarConduct

result = spear1.direct_stellarconduct.e
       + spear2.direct_stellarconduct.e
       + spear3.direct_stellarconduct.e
       + spear4.direct_stellarconduct.e
       + spear5.direct_stellarconduct.e
       + slam1.direct_stellarconduct.e
       + slam2.direct_stellarconduct.e
       + slam3.direct_stellarconduct.e
       + burst.direct_stellarconduct.e`
    },
    {
        charName: 'Anastasya',
        charChs: '安娜丝塔夏',
        title: '安娜丝塔夏-默认（星扩散）',
        description: '默认输出（目标函数「伤害类型」选择星扩散）：E·圣佑之枪1-5段星扩散 + Q·裁灭1-3段星扩散 + 永夜将明星扩散伤害。荣耀加护、辉映·星烁等状态与命座效果由当前角色配置应用。',
        code: `// 安娜丝塔夏 - 默认输出（星扩散）
// 目标函数选项「伤害类型」选择「星扩散」
// 荣耀加护、辉映·星烁等状态请在角色配置中调整

dmg spear1 = Anastasya.Spear1StellarSwirl
dmg spear2 = Anastasya.Spear2StellarSwirl
dmg spear3 = Anastasya.Spear3StellarSwirl
dmg spear4 = Anastasya.Spear4StellarSwirl
dmg spear5 = Anastasya.Spear5StellarSwirl
dmg slam1 = Anastasya.Slam1StellarSwirl
dmg slam2 = Anastasya.Slam2StellarSwirl
dmg slam3 = Anastasya.Slam3StellarSwirl
dmg burst = Anastasya.BurstGloryStellarSwirl

result = spear1.direct_stellarswirl.e
       + spear2.direct_stellarswirl.e
       + spear3.direct_stellarswirl.e
       + spear4.direct_stellarswirl.e
       + spear5.direct_stellarswirl.e
       + slam1.direct_stellarswirl.e
       + slam2.direct_stellarswirl.e
       + slam3.direct_stellarswirl.e
       + burst.direct_stellarswirl.e`
    },
    {
        charName: 'Danica',
        charChs: '达妮卡',
        title: '达妮卡-默认',
        description: '默认目标：御卫护盾吸收量最大，同时满足充能需求（默认 1.8，即 180%）。侍者形态、辉映·星超导等状态由当前角色配置应用。',
        code: `// 达妮卡 - 默认目标：御卫护盾吸收量与充能需求
// 目标函数中的「充能需求」默认 1.8（180%），可在目标函数配置中调整
// 侍者形态、辉映·星超导等状态请在角色配置中调整

demand = 1.8
dmg shield = Danica.EShield
prop recharge = Danica.recharge

result = shield.normal.e * min(recharge, demand) / demand`
    },
    {
        charName: 'Mitya',
        charChs: '米提亚',
        title: '米提亚-默认',
        description: '默认输出：递变聚爆·星超导伤害的期望伤害。侦测炉心状态、递变信标与命座效果由当前角色配置应用。',
        code: `// 米提亚 - 默认输出
// 侦测炉心状态、递变信标与命座效果请在角色配置中调整

dmg blast_sc = Mitya.BlastStellar

result = blast_sc.direct_stellarconduct.e`
    },
    {
        charName: 'Valeriy',
        charChs: '瓦列里',
        title: '瓦列里-默认',
        description: '默认输出循环：E + Q + 雷霰重弹 + 特殊重击（臼炮直射·抵近轰击）。攻斥指令与冲击势能等效果由当前角色配置应用。',
        code: `// 瓦列里 - 默认输出循环
// 攻斥指令、冲击势能等效果请在角色配置中调整

dmg e = Valeriy.Skill
dmg q = Valeriy.Burst
dmg bullet = Valeriy.BurstBullet
dmg special_charged = Valeriy.SpecialCharged

result = e.normal.e
       + q.normal.e
       + bullet.normal.e
       + special_charged.normal.e`
    }
])

const filteredTargetFunctions = computed(() => {
    if (!searchQuery.value) return targetFunctionDSLs.value
    
    const query = searchQuery.value.toLowerCase()
    return targetFunctionDSLs.value.filter(tf => 
        tf.charName.toLowerCase().includes(query) ||
        tf.charChs.toLowerCase().includes(query) ||
        tf.title.toLowerCase().includes(query) ||
        tf.description.toLowerCase().includes(query)
    )
})

// 技能信息接口
interface SkillInfo {
    key: string       // 技能变量名，如 "Skill", "Burst"
    name: string      // 技能中文名称，如 "元素战技", "元素爆发"
    category: string  // 技能类别，如 "普通攻击", "元素战技"
}

// 从技能映射中提取技能名称(使用真正的枚举名称)
function getSkillsFromMeta(charData: any): SkillInfo[] {
    const skills: SkillInfo[] = []
    
    // 获取角色的元数据 (包括技能枚举和配置)
    const charMetadata = (damageEnums as any)[charData.name]
    if (!charMetadata || !charMetadata.skillEnums) {
        console.warn(`No character metadata found for character: ${charData.name}`)
        return []
    }
    
    const charEnumMap = charMetadata.skillEnums
    
    // 获取技能类别名称
    const skillName1 = charData.skillName1 ? ta(charData.skillName1) : '普通攻击'
    const skillName2 = charData.skillName2 ? ta(charData.skillName2) : '元素战技'
    const skillName3 = charData.skillName3 ? ta(charData.skillName3) : '元素爆发'
    
    // 从 skillMap1 提取(普通攻击、重击、下落攻击)
    if (charData.skillMap1 && charData.skillMap1.length > 0) {
        charData.skillMap1.forEach((item: any) => {
            const enumName = charEnumMap[item.index.toString()]
            if (enumName) {
                skills.push({
                    key: enumName,
                    name: ta(item.text),
                    category: skillName1
                })
            }
        })
    }
    
    // 从 skillMap2 提取(元素战技)
    if (charData.skillMap2 && charData.skillMap2.length > 0) {
        charData.skillMap2.forEach((item: any) => {
            const enumName = charEnumMap[item.index.toString()]
            if (enumName) {
                skills.push({
                    key: enumName,
                    name: ta(item.text),
                    category: skillName2
                })
            }
        })
    }
    
    // 从 skillMap3 提取(元素爆发)
    if (charData.skillMap3 && charData.skillMap3.length > 0) {
        charData.skillMap3.forEach((item: any) => {
            const enumName = charEnumMap[item.index.toString()]
            if (enumName) {
                skills.push({
                    key: enumName,
                    name: ta(item.text),
                    category: skillName3
                })
            }
        })
    }
    
    return skills
}

// 处理角色数据
interface CharacterConfig {
    name: string
    title: string
    type: string
    default: any
    min?: number
    max?: number
}

interface CharacterInfo {
    name: string
    chs: string
    element: string
    star: number
    skills: SkillInfo[]
    configData: CharacterConfig[]
    configSkill: CharacterConfig[]
}

async function copyToClipboard(text: string, id?: string) {
    try {
        await navigator.clipboard.writeText(text);
        
        if (id) {
            lastCopiedId.value = id;
            setTimeout(() => {
                if (lastCopiedId.value === id) {
                    lastCopiedId.value = '';
                }
            }, 2000);
        }

        ElMessage({
            message: '已复制到剪贴板',
            type: 'success',
            duration: 1500
        });
    } catch (err) {
        ElMessage.error('复制失败');
    }
}

const characters = computed<CharacterInfo[]>(() => {
    const charList: CharacterInfo[] = []
    const meta = (characterMeta as any).default || characterMeta
    
    for (const [key, value] of Object.entries(meta)) {
        const charData = value as any
        const charMetadata = (damageEnums as any)[charData.name] || {}
        
        // 使用 ta() 函数获取国际化的角色名称
        const chsName = charData.nameLocale ? ta(charData.nameLocale) : (charData.name || key)
        charList.push({
            name: charData.name || key,
            chs: chsName,
            element: charData.element || 'Unknown',
            star: charData.star || 5,
            skills: getSkillsFromMeta(charData),
            configData: charMetadata.configData || [],
            configSkill: charMetadata.configSkill || []
        })
    }
    
    return charList.sort((a, b) => a.name.localeCompare(b.name))
})

function formatConfigDesc(config: CharacterConfig) {
    const typeMap: Record<string, string> = {
        'Bool': '布尔',
        'Int': '整数',
        'Float': '浮点'
    }
    const typeName = typeMap[config.type] || config.type
    let desc = ` (默认: ${config.default}, 类型: ${typeName}`;
    if (config.min !== undefined && config.max !== undefined) {
        desc += `, 范围: [${config.min}, ${config.max}]`;
    }
    desc += ')';
    return desc;
}

const filteredCharacters = computed(() => {
    if (!searchQuery.value) return characters.value
    
    const query = searchQuery.value.toLowerCase()
    return characters.value.filter(char => 
        char.name.toLowerCase().includes(query) ||
        char.chs.toLowerCase().includes(query) ||
        char.skills.some(skill => 
            skill.key.toLowerCase().includes(query) ||
            skill.name.toLowerCase().includes(query) ||
            skill.category.toLowerCase().includes(query)
        )
    )
})

function getElementColor(element: string): 'success' | 'info' | 'warning' | 'danger' | '' {
    const colors: Record<string, 'success' | 'info' | 'warning' | 'danger' | ''> = {
        'Pyro': 'danger',
        'Hydro': 'info',
        'Cryo': 'info',
        'Electro': 'warning',
        'Anemo': 'success',
        'Geo': 'warning',
        'Dendro': 'success'
    }
    return colors[element] || 'info'
}
</script>

<style scoped lang="scss">
.dsl-documentation {
    height: 100%;
    overflow: auto;
    background: var(--theme-background-color);

    :deep(.el-tabs--border-card) {
        border: none;
        box-shadow: none;
        background: var(--theme-background-color);
    }

    :deep(.el-tabs__header) {
        background: var(--theme-background-color);
        border-bottom: 1px solid var(--theme-border-color);
    }

    :deep(.el-tabs__nav) {
        background: var(--theme-background-color);
    }

    :deep(.el-tabs__item) {
        border-left: 1px solid var(--theme-border-color);
        background: var(--theme-card-background);
        color: var(--theme-text-color);

        &.is-active {
            background: var(--theme-background-color);
            color: var(--theme-primary-color);
        }

        &:hover {
            color: var(--theme-primary-color);
        }
    }

    :deep(.el-tabs__content) {
        padding: 0;
        background: var(--theme-background-color);
    }

    .doc-content {
        padding: 20px;
        margin: 0 auto;
        background: var(--theme-background-color);

        h2 {
            color: var(--theme-primary-color);
            border-bottom: 2px solid var(--theme-primary-color);
            padding-bottom: 10px;
            margin-bottom: 20px;
        }

        h3 {
            color: var(--theme-text-color);
            margin-top: 24px;
            margin-bottom: 12px;
            font-size: 1.1rem;
            border-left: 4px solid var(--theme-primary-color);
            padding-left: 12px;
        }

        p {
            line-height: 1.8;
            color: var(--theme-text-color);
            margin-bottom: 12px;
        }

        pre {
            background: rgba(0, 0, 0, 0.05);
            border: 1px solid var(--theme-border-color);
            border-radius: 4px;
            padding: 16px;
            margin: 12px 0;
            overflow-x: auto;

            code {
                font-family: 'Consolas', 'Monaco', 'Courier New', monospace;
                font-size: 13px;
                line-height: 1.6;
                color: var(--theme-text-color);
            }
        }

        code {
            padding: 2px 6px;
            border-radius: 3px;
            font-family: 'Consolas', 'Monaco', 'Courier New', monospace;
            font-size: 13px;
            color: #e96900;
            background: rgba(0, 0, 0, 0.05);
        }

        ul {
            padding-left: 24px;
            margin: 12px 0;

            li {
                line-height: 2;
                color: var(--theme-text-color);
                list-style-type: disc;

                strong {
                    color: var(--theme-primary-color);
                }
            }
        }

        table {
            width: 100%;
            border-collapse: collapse;
            margin: 16px 0;

            thead {
                background: rgba(0, 0, 0, 0.05);

                th {
                    padding: 12px;
                    text-align: left;
                    border: 1px solid var(--theme-border-color);
                    font-weight: 600;
                    color: var(--theme-text-color);
                }
            }

            tbody {
                td {
                    padding: 12px;
                    border: 1px solid var(--theme-border-color);
                    color: var(--theme-text-color);
                    line-height: 1.8;
                }
            }
        }
    }

    .search-box {
        margin: 20px 0;

        :deep(.el-input) {
            max-width: 400px;
        }
    }

    .character-list {
        display: grid;
        grid-template-columns: repeat(auto-fill, minmax(280px, 1fr));
        gap: 16px;
        margin-top: 20px;
    }

    .character-card {
        border: 1px solid var(--theme-border-color);
        border-radius: 8px;
        padding: 16px;
        background: var(--theme-card-background);
        transition: all 0.3s;

        &:hover {
            box-shadow: 0 2px 12px rgba(0, 0, 0, 0.1);
            transform: translateY(-2px);
        }

        .character-header {
            display: flex;
            justify-content: space-between;
            align-items: center;
            margin-bottom: 12px;
            padding-bottom: 12px;
            border-bottom: 2px solid var(--theme-primary-color);

            h3 {
                margin: 0;
                color: var(--theme-text-color);
                font-size: 1.2rem;
            }
        }

        .character-info {
            margin-bottom: 12px;

            p {
                margin: 6px 0;
                font-size: 0.9rem;
                color: var(--theme-text-color);
            }
        }

        .skills {
            margin: 12px 0;

            h4 {
                margin: 0 0 8px 0;
                color: var(--theme-text-color);
                font-size: 1rem;
            }

            ul {
                margin: 0;
                padding-left: 0;
                list-style: none;

                li {
                    margin: 6px 0;
                    padding: 6px 10px;
                    background: rgba(0, 0, 0, 0.03);
                    border-radius: 4px;
                    font-size: 0.9rem;
                    border-left: 3px solid var(--theme-primary-color);
                    position: relative;
                    transition: all 0.2s ease;

                    &.hover-item:hover {
                        background: rgba(0, 0, 0, 0.06);
                        
                        .copy-btn {
                            opacity: 1;
                        }
                    }

                    .skill-item {
                        display: flex;
                        justify-content: space-between;
                        align-items: flex-start;
                        gap: 10px;

                        .skill-info {
                            display: flex;
                            flex-direction: column;
                            gap: 2px;
                            flex: 1;
                            min-width: 0;
                        }

                        code {
                            color: #e96900;
                            background: transparent;
                            padding: 0;
                            font-weight: 600;
                            font-size: 0.9rem;
                            word-break: break-all;
                        }

                        .skill-desc {
                            color: var(--theme-text-color);
                            font-size: 0.8rem;
                            line-height: 1.4;
                            opacity: 0.8;
                        }

                        .copy-btn {
                            opacity: 0;
                            transition: opacity 0.2s ease;
                            padding: 0 4px;
                        }
                    }
                }
            }
        }

        .configs {
            margin: 12px 0;

            h4 {
                margin: 0 0 8px 0;
                color: var(--theme-text-color);
                font-size: 1rem;
            }

            .config-desc-box {
                font-size: 12px;
                color: var(--theme-text-color);
                opacity: 0.7;
                background: rgba(0, 0, 0, 0.03);
                padding: 6px 10px;
                border-radius: 4px;
                margin-bottom: 8px;
                line-height: 1.4;

                code {
                    color: var(--theme-primary-color);
                    background: transparent;
                    padding: 0 2px;
                    font-weight: 600;
                }
            }

            ul {
                margin: 0;
                padding-left: 0;
                list-style: none;

                li {
                    margin: 4px 0;
                    padding: 4px 10px;
                    background: rgba(0, 0, 0, 0.02);
                    border-radius: 4px;
                    font-size: 0.85rem;
                    border-left: 3px solid #909399;
                    position: relative;
                    transition: all 0.2s ease;

                    &.hover-item:hover {
                        background: rgba(0, 0, 0, 0.05);
                        
                        .copy-btn {
                            opacity: 1;
                        }
                    }

                    .skill-item {
                        display: flex;
                        justify-content: space-between;
                        align-items: flex-start;
                        gap: 10px;

                        .skill-info {
                            display: flex;
                            flex-direction: column;
                            gap: 2px;
                            flex: 1;
                            min-width: 0;
                        }

                        code {
                            color: #409eff;
                            background: transparent;
                            padding: 0;
                            font-weight: 600;
                            font-size: 0.85rem;
                            word-break: break-all;
                        }

                        .skill-desc {
                            color: var(--theme-text-color);
                            font-size: 0.8rem;
                            line-height: 1.4;
                            opacity: 0.8;
                        }

                        .copy-btn {
                            opacity: 0;
                            transition: opacity 0.2s ease;
                            padding: 0 4px;
                        }
                    }
                }
            }
        }
        
        .no-results {
            text-align: center;
            padding: 40px 20px;
            color: var(--theme-text-color);
            opacity: 0.6;
            
            p {
                font-size: 1.1rem;
            }
        }

        .example {
            margin-top: 12px;
            padding-top: 12px;
            border-top: 1px solid var(--theme-border-color);

            .example-title {
                margin: 0 0 6px 0;
                font-size: 0.85rem;
                color: var(--theme-text-color);
                opacity: 0.7;
                font-weight: 600;
            }

            .code-container {
                position: relative;
                
                &:hover {
                    .copy-code-btn {
                        opacity: 1;
                    }
                }

                .copy-code-btn {
                    position: absolute;
                    top: 8px;
                    right: 8px;
                    opacity: 0;
                    transition: opacity 0.2s ease;
                    z-index: 10;
                }
            }

            pre {
                margin: 0;
                padding: 12px;
                background: #282c34;
                border: none;
                border-radius: 4px;
                overflow-x: auto;

                code {
                    color: #61dafb;
                    font-size: 12px;
                }
            }
        }
    }

    // 新增样式 - 教程区块
    .tutorial-section {
        margin: 32px 0;
        padding: 24px;
        background: var(--theme-card-background);
        border-radius: 8px;
        border-left: 4px solid var(--theme-primary-color);

        h3 {
            margin-top: 0;
            font-size: 1.3rem;
            color: var(--theme-primary-color);
        }

        h4 {
            color: var(--theme-text-color);
            margin-top: 20px;
            margin-bottom: 12px;
            font-size: 1.05rem;
        }

        ol, ul {
            margin: 16px 0;
            padding-left: 28px;

            li {
                margin: 8px 0;
                line-height: 1.8;
            }
        }
    }

    .concept-card {
        background: var(--theme-card-background);
        padding: 16px;
        border-radius: 6px;
        box-shadow: 0 2px 4px rgba(0,0,0,0.05);
        margin: 12px 0;

        h4 {
            margin: 0 0 12px 0;
            color: var(--theme-primary-color);
            font-size: 1rem;
        }

        p {
            margin: 8px 0;
        }
    }

    .tip-box {
        background: rgba(64, 169, 255, 0.1);
        border: 2px solid #409EFF;
        border-radius: 8px;
        padding: 16px 20px;
        margin: 16px 0;
        box-shadow: 0 2px 8px rgba(64, 169, 255, 0.15);

        p {
            margin: 8px 0;
            color: var(--theme-text-color);
            line-height: 1.8;

            strong {
                color: var(--theme-primary-color);
                font-weight: 600;
            }
        }

        ul {
            margin: 12px 0;
            padding-left: 24px;

            li {
                margin: 8px 0;
                color: var(--theme-text-color);
                line-height: 1.6;

                code {
                    background: rgba(0, 0, 0, 0.05);
                    color: var(--theme-primary-color);
                    padding: 2px 6px;
                    border-radius: 3px;
                    font-weight: 600;
                }
            }
        }
    }

    .warning-box {
        background: rgba(230, 162, 60, 0.1);
        border: 2px solid #E6A23C;
        border-radius: 8px;
        padding: 20px;
        margin: 20px 0;
        box-shadow: 0 2px 8px rgba(255, 122, 69, 0.15);

        h4 {
            margin: 0 0 12px 0;
            color: #E6A23C;
            font-size: 1.1rem;
            display: flex;
            align-items: center;
            gap: 8px;
        }

        p {
            margin: 12px 0;
            color: var(--theme-text-color);
            line-height: 1.8;

            strong {
                color: #E6A23C;
                font-weight: 600;
            }

            code {
                background: rgba(0, 0, 0, 0.05);
                color: #E6A23C;
                padding: 3px 8px;
                border-radius: 3px;
                font-weight: 600;
            }

            &.tip {
                margin-top: 16px;
                padding: 12px;
                background: rgba(0, 0, 0, 0.03);
                border-radius: 6px;
                border-left: 4px solid #E6A23C;
                color: var(--theme-text-color);

                strong {
                    color: #E6A23C;
                }
            }
        }

        ul {
            margin: 12px 0;
            padding-left: 24px;

            li {
                margin: 8px 0;
                line-height: 1.8;
                color: var(--theme-text-color);

                code {
                    background: rgba(0, 0, 0, 0.05);
                    color: #E6A23C;
                    padding: 3px 8px;
                    border-radius: 3px;
                    font-weight: 600;
                }
            }
        }
    }

    .reaction-table {
        background: var(--theme-card-background);
        box-shadow: 0 2px 8px rgba(0,0,0,0.06);
        border-radius: 6px;
        overflow: hidden;
        margin: 16px 0;

        thead {
            background: linear-gradient(135deg, #409EFF 0%, #66b1ff 100%);

            th {
                color: white !important;
                font-weight: 600;
                border: none !important;
            }
        }

        tbody {
            tr:hover {
                background: rgba(0, 0, 0, 0.03);
            }

            td {
                border-color: var(--theme-border-color);

                code {
                    background: rgba(64, 158, 255, 0.1);
                    color: var(--theme-primary-color);
                    padding: 3px 8px;
                    font-weight: 600;
                }
            }
        }
    }

    .faq {
        background: var(--theme-card-background);
        padding: 20px;
        border-radius: 6px;
        box-shadow: 0 2px 8px rgba(0,0,0,0.06);

        h4 {
            color: var(--theme-primary-color);
            margin: 16px 0 8px 0;
            font-size: 1rem;

            &:first-child {
                margin-top: 0;
            }
        }

        p {
            margin: 0 0 16px 0;
            padding-left: 16px;
            color: var(--theme-text-color);
        }

        .error-tip {
            margin-top: 16px;
            padding: 16px;
            background: rgba(230, 162, 60, 0.1);
            border-left: 4px solid #E6A23C;
            border-radius: 4px;

            p {
                margin: 8px 0;
                padding-left: 0;
                color: var(--theme-text-color);
                
                strong {
                    color: #F56C6C;
                }
            }

            pre {
                margin: 8px 0;
                padding: 12px;
                background: #2c3e50;
                border: none;
                border-radius: 4px;

                code {
                    color: #61dafb;
                    font-size: 12px;
                    line-height: 1.6;
                }
            }

            .tip-text {
                margin-top: 12px;
                color: #E6A23C;
                font-weight: 500;
                background: rgba(0, 0, 0, 0.03);
                padding: 8px 12px;
                border-radius: 4px;
            }
        }
    }

    .next-steps {
        background: rgba(64, 158, 255, 0.1);
        padding: 24px;
        border-radius: 8px;
        border: 1px solid #91d5ff;
        margin-top: 32px;

        h3 {
            margin-top: 0;
            color: #1890ff;
            font-size: 1.3rem;
        }

        ol {
            margin: 16px 0;
            padding-left: 28px;

            li {
                margin: 12px 0;
                line-height: 1.8;
                color: var(--theme-text-color);

                strong {
                    color: var(--theme-primary-color);
                    font-weight: 600;
                }
            }
        }
    }

    // 速查手册样式
    .subtitle {
        color: var(--theme-text-color);
        opacity: 0.7;
        font-size: 0.95rem;
        margin-top: -12px;
        margin-bottom: 24px;
    }

    .cheatsheet-grid {
        display: grid;
        grid-template-columns: repeat(auto-fit, minmax(320px, 1fr));
        gap: 20px;
        margin: 24px 0;
    }

    .cheat-card {
        background: var(--theme-card-background);
        border-radius: 8px;
        box-shadow: 0 2px 8px rgba(0,0,0,0.08);
        overflow: hidden;
        transition: all 0.3s;
        border: 1px solid var(--theme-border-color);

        &:hover {
            box-shadow: 0 4px 16px rgba(0,0,0,0.12);
            transform: translateY(-2px);
        }

        .card-header {
            background: linear-gradient(135deg, #667eea 0%, #764ba2 100%);
            padding: 16px;
            display: flex;
            align-items: center;
            gap: 12px;

            .icon {
                font-size: 1.5rem;
            }

            h3 {
                margin: 0;
                color: white;
                font-size: 1.1rem;
                font-weight: 600;
            }
        }

        .card-body {
            padding: 16px;
        }

        // 元素反应特定颜色
        &.element-pyro .card-header {
            background: linear-gradient(135deg, #ff6b6b 0%, #ee5a6f 100%);
        }

        &.element-cryo .card-header {
            background: linear-gradient(135deg, #4facfe 0%, #00f2fe 100%);
        }

        &.element-dendro .card-header {
            background: linear-gradient(135deg, #56ab2f 0%, #a8e063 100%);
        }

        &.element-electro .card-header {
            background: linear-gradient(135deg, #b06ab3 0%, #4568dc 100%);
        }

        &.element-hydro .card-header {
            background: linear-gradient(135deg, #2193b0 0%, #6dd5ed 100%);
        }

        &.error-card .card-header {
            background: linear-gradient(135deg, #f093fb 0%, #f5576c 100%);
        }
    }

    .syntax-item {
        display: flex;
        justify-content: space-between;
        align-items: center;
        padding: 8px 12px;
        margin: 6px 0;
        background: var(--theme-card-background);
        border-radius: 4px;
        border-left: 3px solid var(--theme-primary-color);

        code {
            background: transparent;
            color: #e96900;
            font-weight: 600;
        }

        span {
            color: var(--theme-text-color);
            opacity: 0.7;
            font-size: 0.85rem;
        }
    }

    .reaction-item {
        margin: 12px 0;
        padding: 12px;
        background: var(--theme-card-background);
        border-radius: 6px;

        strong {
            display: block;
            color: var(--theme-text-color);
            margin-bottom: 6px;
            font-size: 0.95rem;
        }

        code {
            background: rgba(0, 0, 0, 0.05);
            color: #e96900;
            padding: 4px 10px;
            border-radius: 4px;
            font-weight: 600;
            display: inline-block;
            margin-right: 8px;
        }

        .multiplier {
            color: #67c23a;
            font-weight: 600;
            font-size: 0.9rem;
        }

        .note {
            color: var(--theme-text-color);
            opacity: 0.7;
            font-size: 0.85rem;
            font-style: italic;
        }
    }

    .example-box {
        margin-top: 12px;
        padding: 12px;
        background: rgba(230, 162, 60, 0.1);
        border-left: 3px solid #E6A23C;
        border-radius: 4px;

        strong {
            color: #E6A23C;
            font-size: 0.85rem;
            display: block;
            margin-bottom: 6px;
        }

        pre {
            margin: 6px 0 0 0;
            padding: 8px;
            background: #2c3e50;
            border: none;

            code {
                color: #61dafb;
                font-size: 11px;
                line-height: 1.5;
            }
        }
    }

    .param-item {
        padding: 10px 12px;
        margin: 8px 0;
        background: rgba(64, 158, 255, 0.1);
        border-radius: 4px;
        border-left: 3px solid var(--theme-primary-color);

        strong {
            color: var(--theme-primary-color);
            display: block;
            margin-bottom: 4px;
            font-size: 0.9rem;
        }

        code {
            background: rgba(0, 0, 0, 0.05);
            color: var(--theme-primary-color);
            padding: 4px 8px;
            font-size: 12px;
        }
    }

    .note-box {
        margin-top: 12px;
        padding: 10px 12px;
        background: rgba(230, 162, 60, 0.1);
        border-radius: 4px;
        color: var(--theme-text-color);
        opacity: 0.8;
        font-size: 0.85rem;
    }

    .tip-item {
        margin: 12px 0;
        padding: 12px;
        background: rgba(103, 194, 58, 0.1);
        border-radius: 6px;
        border-left: 3px solid #67c23a;

        strong {
            display: block;
            color: #67c23a;
            margin-bottom: 8px;
            font-size: 0.9rem;
        }

        pre {
            margin: 0;
            padding: 8px;
            background: #2c3e50;
            border: none;

            code {
                color: #61dafb;
                font-size: 11px;
                line-height: 1.6;
            }
        }
    }

    .error-item {
        padding: 10px 12px;
        margin: 8px 0;
        border-radius: 4px;
        display: flex;
        flex-direction: column;
        gap: 4px;

        &:has(.error-mark) {
            background: rgba(245, 108, 108, 0.1);
            border-left: 3px solid #F56C6C;
        }

        &:has(.success-mark) {
            background: rgba(103, 194, 58, 0.1);
            border-left: 3px solid #67c23a;
        }

        .error-mark, .success-mark {
            font-size: 0.9rem;
            margin-bottom: 4px;
        }

        code {
            background: rgba(0, 0, 0, 0.05);
            color: #e96900;
            padding: 4px 8px;
            font-size: 12px;
            display: block;
            margin: 4px 0;
        }

        .error-note {
            color: #F56C6C;
            font-size: 0.8rem;
            margin-top: 4px;
        }

        .success-note {
            color: #67c23a;
            font-size: 0.8rem;
            margin-top: 4px;
        }
    }

    .quick-reference {
        margin-top: 32px;
        padding: 24px;
        background: var(--theme-card-background);
        border-radius: 8px;
        box-shadow: 0 2px 8px rgba(0,0,0,0.06);

        h3 {
            margin-top: 0;
            color: var(--theme-text-color);
            font-size: 1.2rem;
        }
    }

    .reference-table {
        width: 100%;
        margin-top: 16px;
        box-shadow: 0 2px 8px rgba(0,0,0,0.08);

        thead {
            background: linear-gradient(135deg, #409EFF 0%, #5b8ff9 100%);

            th {
                color: #ffffff !important;
                font-size: 0.95rem;
                font-weight: 600;
                text-shadow: 0 1px 2px rgba(0,0,0,0.2);
            }
        }

        tbody {
            tr {
                transition: background 0.2s;

                &:hover {
                    background: rgba(0, 0, 0, 0.03);
                }

                td {
                    font-size: 0.9rem;
                    line-height: 1.8;

                    strong {
                        color: var(--theme-primary-color);
                    }
                }
            }
        }
    }
}
</style>
