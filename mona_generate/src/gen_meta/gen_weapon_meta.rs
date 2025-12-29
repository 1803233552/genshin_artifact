use std::collections::HashMap;
use askama::{Template};
use mona::common::item_config_type::ItemConfig;
use mona::weapon::weapons::get_static_data;
use mona::weapon::weapon_name::WeaponName;
use mona::weapon::weapon_static_data::WeaponStaticData;
use crate::gen_meta::gen_locale::get_index_mapping;
use crate::utils::config_to_json;
use crate::utils::icon_hashmap::{ICON_HASHMAP, ICON_PATH_MAP};

struct WeaponMetaDataForJS {
    name: String,
    internal_name: String,
    icon_hash: String,
    icon_path: String,
    name_index: usize,
    star: usize,
    t: String,
    effect: Option<usize>,
    configs: Vec<String>,
}

#[derive(Template)]
#[template(path = "weapon_meta_template.js")]
struct WeaponMetaAllForJS {
    weapons: Vec<WeaponMetaDataForJS>,
}

pub fn gen_weapon_meta_as_js_file() -> String {
    let mut data: Vec<WeaponMetaDataForJS> = Vec::new();
    let index_map = get_index_mapping();
    let icon_hashmap = &ICON_HASHMAP;
    let icon_path_map = &ICON_PATH_MAP;

    for i in 0_usize..WeaponName::LEN {
        let weapon_name: WeaponName = num::FromPrimitive::from_usize(i).unwrap();

        let meta_data: WeaponStaticData = weapon_name.get_static_data();
        let config_data: Option<&[ItemConfig]> = weapon_name.get_config_data();
        let mut configs: Vec<String> = Vec::new();

        if let Some(x) = config_data {
            for config in x.iter() {
                configs.push(config_to_json(&config));
            }
        }

        let weapon_name_str = weapon_name.to_string();
        // 先查找 ICON_PATH_MAP (新格式 directory/hash)
        let icon_path: String = icon_path_map.get(weapon_name_str.as_str())
            .map_or(String::new(), |&path| path.to_string());
        // 再查找 ICON_HASHMAP (旧格式单一 hash)
        let icon_hash: String = icon_hashmap.get(weapon_name_str.as_str())
            .map_or(String::new(), |&hash| hash.to_string());

        let my_data = WeaponMetaDataForJS {
            name: weapon_name.to_string(),
            // internal_name: get_internal_weapon_name(weapon_name),
            internal_name: String::from(meta_data.internal_name),
            icon_hash,
            icon_path,
            name_index: *index_map.get(&meta_data.name_locale).unwrap(),
            star: meta_data.star,
            t: meta_data.weapon_type.to_string(),
            effect: if let Some(ref s) = meta_data.effect {
                Some(*index_map.get(s).unwrap())
            } else {
                None
            },
            configs,
        };
        data.push(my_data);
    }

    let t = WeaponMetaAllForJS {
        weapons: data
    };

    t.render().unwrap()
}
