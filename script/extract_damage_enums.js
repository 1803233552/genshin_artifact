/**
 * 从 Rust 源码中提取所有角色的 DamageEnum 名称
 * 生成一个映射文件: src/assets/_gen_damage_enums.js
 */

const fs = require('fs');
const path = require('path');

// 递归遍历目录
function walkDir(dir, callback) {
    const files = fs.readdirSync(dir);
    files.forEach(file => {
        const filePath = path.join(dir, file);
        const stat = fs.statSync(filePath);
        if (stat.isDirectory()) {
            walkDir(filePath, callback);
        } else if (stat.isFile() && file.endsWith('.rs')) {
            callback(filePath);
        }
    });
}

// 提取角色名称(从文件名)
function getCharacterName(filePath) {
    const fileName = path.basename(filePath, '.rs');
    // 转换为大驼峰命名
    return fileName.split('_').map(word => 
        word.charAt(0).toUpperCase() + word.slice(1)
    ).join('');
}

// 解析 damage_enum! 宏或手动定义的 enum
function extractDamageEnum(content, charName) {
    // 方法1: 匹配 damage_enum!( EnumName ... )
    const macroRegex = /damage_enum!\(\s*(\w+)\s+([\s\S]*?)\);/;
    const macroMatch = content.match(macroRegex);
    
    if (macroMatch) {
        const enumName = macroMatch[1];
        const enumBody = macroMatch[2];
        
        // 提取所有枚举项(去除注释和空行)
        const items = enumBody
            .split('\n')
            .map(line => line.trim())
            .filter(line => line && !line.startsWith('//'))
            .map(line => line.replace(/,$/, '').trim());
        
        return {
            charName,
            enumName,
            items
        };
    }
    
    // 方法2: 匹配手动定义的 pub enum XxxDamageEnum { ... }
    const manualRegex = /pub enum (\w+DamageEnum)\s*\{([\s\S]*?)\n\}/;
    const manualMatch = content.match(manualRegex);
    
    if (manualMatch) {
        const enumName = manualMatch[1];
        const enumBody = manualMatch[2];
        
        // 提取所有枚举项(去除注释和空行)
        const items = enumBody
            .split('\n')
            .map(line => line.trim())
            .filter(line => line && !line.startsWith('//') && line.length > 0)
            .map(line => line.replace(/,$/, '').trim());
        
        return {
            charName,
            enumName,
            items
        };
    }
    
    return null;
}

// 解析 ItemConfig
function extractConfigs(content) {
    function parseBlock(blockName) {
        const regex = new RegExp(`const ${blockName}: Option<&'static \\[ItemConfig\\]> = Some\\(&\\[([\\s\\S]*?)\\]\\);`);
        const match = content.match(regex);
        if (!match) return [];

        const configs = [];
        const itemRegex = /ItemConfig\s*\{([\s\S]*?)\}/g;
        let itemMatch;
        while ((itemMatch = itemRegex.exec(match[1])) !== null) {
            const body = itemMatch[1];
            const nameMatch = body.match(/name:\s*"(\w+)"/);
            const zhMatch = body.match(/zh_cn:\s*"([^"]+)"/);
            const typeMatch = body.match(/config:\s*ItemConfigType::(\s*)?(\w+)/);
            
            if (nameMatch && typeMatch) {
                const configItem = {
                    name: nameMatch[1],
                    title: zhMatch ? zhMatch[1] : nameMatch[1],
                    type: typeMatch[2],
                };

                // 提取默认值和其他可选参数
                const defaultMatch = body.match(/default:\s*([\w\.]+)/);
                if (defaultMatch) {
                    let val = defaultMatch[1];
                    if (val === 'true') val = true;
                    else if (val === 'false') val = false;
                    else val = parseFloat(val);
                    configItem.default = val;
                }

                // 提取数值范围
                const minMatch = body.match(/min:\s*([\d\.\-]+)/);
                if (minMatch) configItem.min = parseFloat(minMatch[1]);
                
                const maxMatch = body.match(/max:\s*([\d\.\-]+)/);
                if (maxMatch) configItem.max = parseFloat(maxMatch[1]);

                configs.push(configItem);
            }
        }
        return configs;
    }

    return {
        configData: parseBlock('CONFIG_DATA'),
        configSkill: parseBlock('CONFIG_SKILL')
    };
}

// 主函数
function main() {
    const characterDir = path.join(__dirname, '../mona_core/src/character/characters');
    const outputFile = path.join(__dirname, '../src/assets/_gen_damage_enums.js');
    
    const characterData = {};
    const elementStats = {
        anemo: [],
        cryo: [],
        dendro: [],
        electro: [],
        geo: [],
        hydro: [],
        pyro: [],
        traveller: [],
        multi: []
    };
    
    // 根据文件路径判断元素
    function getElement(filePath) {
        const lowerPath = filePath.toLowerCase().replace(/\\/g, "/");
        if (lowerPath.includes("/anemo/")) return "anemo";
        if (lowerPath.includes("/cryo/")) return "cryo";
        if (lowerPath.includes("/dendro/")) return "dendro";
        if (lowerPath.includes("/electro/")) return "electro";
        if (lowerPath.includes("/geo/")) return "geo";
        if (lowerPath.includes("/hydro/")) return "hydro";
        if (lowerPath.includes("/pyro/")) return "pyro";
        if (lowerPath.includes("/traveller/")) return "traveller";
        if (lowerPath.includes("/multi/")) return "multi";
        return "other";
    }
    
    walkDir(characterDir, (filePath) => {
        const content = fs.readFileSync(filePath, "utf-8");
        const charName = getCharacterName(filePath);
        
        const enumData = extractDamageEnum(content, charName);
        if (enumData) {
            // 创建索引到名称的映射
            const indexMap = {};
            enumData.items.forEach((item, index) => {
                indexMap[index] = item;
            });
            
            const configs = extractConfigs(content);
            
            characterData[charName] = {
                skillEnums: indexMap,
                ...configs
            };
            
            // 统计元素分类
            const element = getElement(filePath);
            elementStats[element].push(charName);
        }
    });
    
    // 生成 JS 文件
    const output = `// generated file, do not edit
// 角色技能及参数元数据
export default ${JSON.stringify(characterData, null, 2)}
`;
    
    fs.writeFileSync(outputFile, output, "utf-8");
    
    // 输出简洁的统计信息
    console.log("\n✓ Character metadata extracted successfully");
    console.log(`  - Anemo: ${elementStats.anemo.length} characters`);
    console.log(`  - Cryo: ${elementStats.cryo.length} characters`);
    console.log(`  - Dendro: ${elementStats.dendro.length} characters`);
    console.log(`  - Electro: ${elementStats.electro.length} characters`);
    console.log(`  - Geo: ${elementStats.geo.length} characters`);
    console.log(`  - Hydro: ${elementStats.hydro.length} characters`);
    console.log(`  - Pyro: ${elementStats.pyro.length} characters`);
    console.log(`  - Traveller: ${elementStats.traveller.length} characters`);
    console.log(`  - Multi: ${elementStats.multi.length} characters`);
    console.log(`  → Total: ${Object.keys(characterData).length} characters`);
    console.log(`  → Output: ${outputFile}\n`);
}

main();
