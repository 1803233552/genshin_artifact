// generated file, do not edit
{% for weapon in weapons %}
{# {% if weapon.name == "Azurelight" -%}
import {{ weapon.name }}_tn from "@image/weapons/{{ weapon.name }}_tn"
{% endif -%} #}
{% if weapon.name != "Azurelight" -%}
// import {{ weapon.name }}_tn from "@image/weapons/{{ weapon.name }}_tn"
{% endif -%}
{% endfor %}

const template = "https://upload-bbs.mihoyo.com/game_record/genshin/equip/UI_EquipIcon_#.png"
const newTemplate = "https://act-webstatic.mihoyo.com/hk4e/e20200928calculate/item_icon_u9b0pg/#.png"
const newerTemplate = "https://act-webstatic.mihoyo.com/hk4e/e20200928calculate/item_icon/#.png"
const imageUrl = name => name.startsWith("http") ? name : template.replace("#", name)
const newImageUrl = hash => hash.startsWith("http") ? hash : newTemplate.replace("#", hash)
const getPath = path => path.startsWith("http") ? path : newerTemplate.replace("#", path)

export default {
{% for weapon in weapons %}
    {{ weapon.name }}: {
        name: "{{ weapon.name }}",
        internalName: "{{ weapon.internal_name }}",
        nameLocale: {{weapon.name_index}},
        star: {{ weapon.star }},
        {# {% if weapon.name == "Azurelight" -%}
        url: {{ weapon.name }}_tn,
        {%- else -%} #}
        {% if weapon.icon_path != "" -%}
        url: getPath("{{ weapon.icon_path }}"),
        {%- else if weapon.icon_hash != "" -%}
        url: newImageUrl("{{ weapon.icon_hash }}"),
        {%- else -%}
        url: imageUrl("{{ weapon.internal_name }}"),
        {%- endif %}
        {# {%- endif %} #}
        type: "{{ weapon.t }}",

        {% if weapon.effect.is_some() %}
        effect: {{weapon.effect.unwrap()}},
        {% endif %}
        {% if weapon.configs.len() > 0 %}
        configs: [
            {% for config in weapon.configs %}
            {{ config|e("none") }},
            {% endfor %}
        ],
        {% else %}
        configs: null,
        {% endif %}
    },
{% endfor %}
}
