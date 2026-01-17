// generated file, do not edit
{% for b in buffs %}
{% if b.image_type == "misc" %}
import {{ b.name }}_image from "@image/{{ b.image }}"
{% endif %}
{% endfor %}

const template = "https://upload-bbs.mihoyo.com/game_record/genshin/character_icon/UI_AvatarIcon_#.png"
const newTemplate = "https://act-webstatic.mihoyo.com/hk4e/e20200928calculate/item_icon_u9b0pg/#.png"
const newerTemplate = "https://act-webstatic.mihoyo.com/hk4e/e20200928calculate/item_icon/#.png"
const getImage = name => template.replace("#", name)
const getHash = hash => hash.startsWith("http") ? hash : newTemplate.replace("#", hash)
const getPath = path => path.startsWith("http") ? path : newerTemplate.replace("#", path)
const templateWeapon = "https://upload-bbs.mihoyo.com/game_record/genshin/equip/UI_EquipIcon_#.png"
const getImageW = name => templateWeapon.replace("#", name)
const templateArtifact = "https://upload-bbs.mihoyo.com/game_record/genshin/equip/#.png"
const getImageA = name => templateArtifact.replace("#", name)

export default {
    {% for b in buffs %}
    "{{ b.name }}": {
        name: "{{ b.name }}",
        nameLocale: {{b.name_locale}},
        {% if b.description.is_some() %}
        description: {{b.description.unwrap()}},
        {% else %}
        description: null,
        {% endif %}
        {% if b.image_type == "character" %}
            {% if b.icon_path != "" %}
            badge: getPath("{{ b.icon_path }}"),
            {% else if b.icon_hash != "" %}
            badge: getHash("{{ b.icon_hash }}"),
            {% else %}
            badge: getImage("{{ b.character_internal_name }}"),
            {% endif %}
        {% else if b.image_type == "weapon" %}
            {% if b.icon_path != "" %}
            badge: getPath("{{ b.icon_path }}"),
            {% else if b.icon_hash != "" %}
            badge: getHash("{{ b.icon_hash }}"),
            {% else %}
            badge: getImageW("{{ b.weapon_internal_name }}"),
            {% endif %}
        {% else if b.image_type == "artifact" %}
            {% if b.icon_path != "" %}
            badge: getPath("{{ b.icon_path }}"),
            {% else if b.icon_hash != "" %}
            badge: getHash("{{ b.icon_hash }}"),
            {% else %}
            badge: getImageA("{{ b.artifact_internal_name }}"),
            {% endif %}
        {% else %}
        badge: {{ b.name }}_image,
        {% endif %}
        genre: "{{ b.genre }}",
        config: [
            {% for config in b.config %}
            {{ config|e("none") }},
            {% endfor %}
        ],
    },
    {% endfor %}
}