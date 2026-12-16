const template = "https://upload-bbs.mihoyo.com/game_record/genshin/equip/#.png"
const newTemplate = "https://act-webstatic.mihoyo.com/hk4e/e20200928calculate/item_icon_u9b0pg/#.png"
const newerTemplate = "https://act-webstatic.mihoyo.com/hk4e/e20200928calculate/item_icon/#.png"
const getIcon = name => name.startsWith("http") ? name : template.replace("#", name)
const getHash = hash => hash.startsWith("http") ? hash : newTemplate.replace("#", hash)
const getPath = path => path.startsWith("http") ? path : newerTemplate.replace("#", path)

export default {
    {% for a in artifacts %}
    "{{ a.name_mona }}": {
        eng: "{{ a.name_mona }}",
        name2: "{{ a.name }}",
        nameLocale: {{a.name_locale}},
        internalId: {{a.internal_id}},
        minStar: {{ a.min_star }},
        maxStar: {{ a.max_star }},
    {% if a.effect1.is_some() -%}
        effect1: {{a.effect1.unwrap()}},
    {%- endif %}
    {% if a.effect2.is_some() -%}
        effect2: {{a.effect2.unwrap()}},
    {%- endif %}
    {% if a.effect3.is_some() -%}
        effect3: {{a.effect3.unwrap()}},
    {%- endif %}
    {% if a.effect4.is_some() -%}
        effect4: {{a.effect4.unwrap()}},
    {%- endif %}
    {% if a.effect5.is_some() -%}
        effect5: {{a.effect5.unwrap()}},
    {%- endif %}

        {% if a.flower.is_some() -%}
        flower: {
            text: {{a.flower.unwrap()}},
            {% if a.flower_hash == "" -%}
            url: getIcon("{{ a.flower_icon }}")
            {% else -%}
            {% if a.flower_hash.contains("/") -%}
            url: getPath("{{ a.flower_hash }}")
            {% else -%}
            url: getHash("{{ a.flower_hash }}")
            {%- endif -%}
            {%- endif -%}
        },
        {%- endif %}
        {% if a.feather.is_some() -%}
        feather: {
            text: {{a.feather.unwrap()}},
            {% if a.feather_hash == "" -%}
            url: getIcon("{{ a.feather_icon }}")
            {% else -%}
            {% if a.feather_hash.contains("/") -%}
            url: getPath("{{ a.feather_hash }}")
            {% else -%}
            url: getHash("{{ a.feather_hash }}")
            {%- endif -%}
            {%- endif -%}
        },
        {%- endif %}
        {% if a.sand.is_some() -%}
        sand: {
            text: {{a.sand.unwrap()}},
            {% if a.sand_hash == "" -%}
            url: getIcon("{{ a.sand_icon }}")
            {% else -%}
            {% if a.sand_hash.contains("/") -%}
            url: getPath("{{ a.sand_hash }}")
            {% else -%}
            url: getHash("{{ a.sand_hash }}")
            {%- endif -%}
            {%- endif -%}
        },
        {%- endif %}
        {% if a.goblet.is_some() -%}
        cup: {
            text: {{a.goblet.unwrap()}},
            {% if a.goblet_hash == "" -%}
            url: getIcon("{{ a.goblet_icon }}")
            {% else -%}
            {% if a.goblet_hash.contains("/") -%}
            url: getPath("{{ a.goblet_hash }}")
            {% else -%}
            url: getHash("{{ a.goblet_hash }}")
            {%- endif -%}
            {%- endif -%}
        },
        {%- endif %}
        {% if a.head.is_some() -%}
        head: {
            text: {{a.head.unwrap()}},
            {% if a.head_hash == "" -%}
            url: getIcon("{{ a.head_icon }}")
            {% else -%}
            {% if a.head_hash.contains("/") -%}
            url: getPath("{{ a.head_hash }}")
            {% else -%}
            url: getHash("{{ a.head_hash }}")
            {%- endif -%}
            {%- endif -%}
        },
        {%- endif %}
        config4: [
            {% for config in a.config4 %}
            {{ config|e("none") }},
            {% endfor %}
        ],
        config2: [
            {% for config in a.config2 %}
            {{ config|e("none") }},
            {% endfor %}
        ],
    },
    {% endfor %}
}
