<template>
    <div>
<!--        <h3 class="config-title">{{ // params.title }}</h3>-->
        <h3 class="config-title">{{ title }}</h3>
        <template v-if="type === 'float'">
            <el-slider
                :modelValue="modelValue"
                @update:modelValue="handleChangeValue"
                :min="params.min"
                :max="params.max"
                :step="0.1"
                :show-input="true"
                :show-input-controls="false"
            ></el-slider>
        </template>
        <template v-if="type === 'int'">
            <el-slider
                :modelValue="modelValue"
                @update:modelValue="handleChangeValue"
                :min="params.min"
                :max="params.max"
                :step="1"
            ></el-slider>
        </template>
        <template v-if="type === 'intInput'">
            <el-input-number
                :modelValue="modelValue"
                @update:modelValue="handleChangeValue"
                :min="params.min"
                :max="params.max"
            ></el-input-number>
        </template>
        <template v-if="type === 'bool'">
            <el-switch
                :modelValue="modelValue"
                @update:modelValue="handleChangeValue"
                active-text="是"
            ></el-switch>
        </template>
        <template v-if="type === 'floatPercentageInput'">
            <el-input
                :modelValue="displayValue"
                @input="handleRawInput"
                @blur="handleInputBlur"
                @keyup.enter="handleInputBlur"
            >
                <template slot="append">%</template>
            </el-input>
        </template>
        <template v-if="type === 'floatInput'">
            <el-input
                :modelValue="displayValue"
                @input="handleRawInput"
                @blur="handleInputBlur"
                @keyup.enter="handleInputBlur"
            >
            </el-input>
        </template>
        <template v-if="type === 'element4'">
            <select-element-type
                :modelValue="modelValue"
                @update:modelValue="handleChangeValue"
                :elements="['Pyro', 'Cryo', 'Electro', 'Hydro']"
            ></select-element-type>
        </template>
        <template v-if="type === 'element8'">
            <select-element-type
                :modelValue="modelValue"
                @update:modelValue="handleChangeValue"
                :elements="['Pyro', 'Cryo', 'Electro', 'Hydro', 'Anemo', 'Geo', 'Dendro', 'Physical']"
            ></select-element-type>
        </template>
        <template v-if="type === 'element8multi'">
            <select-element-multi
                :modelValue="modelValue"
                @update:modelValue="handleChangeValue"
            ></select-element-multi>
        </template>
        <template v-if="type === 'skill4'">
            <select-skill-type
                :modelValue="modelValue"
                @update:modelValue="handleChangeValue"
            ></select-skill-type>
        </template>
        <template v-if="type === 'option'">
            <el-radio-group
                :modelValue="modelValue"
                @update:modelValue="handleChangeValue"
            >
                <el-radio-button
                    v-for="(option, index) in params.options"
                    :key="index"
                    :label="index"
                >{{ option }}</el-radio-button>
            </el-radio-group>
        </template>
    </div>
</template>

<script>
import SelectElementType from "@c/select/SelectElementType"
import SelectSkillType from "@c/select/SelectSkillType"

export default {
    name: "ConfigItem",
    components: { SelectSkillType, SelectElementType },
    props: {
        modelValue: {},
        type: {},
        params: {},
        title: {},
    },
    emits: ["update:modelValue"],
    data() {
        return {
            // 用于输入框显示的临时值，允许中间状态如 "-" 或 "."
            tempInputValue: null,
            isEditing: false,
        }
    },
    computed: {
        // 显示值：编辑时显示临时值，否则显示实际值
        displayValue() {
            if (this.isEditing && this.tempInputValue !== null) {
                return this.tempInputValue
            }
            return this.modelValue
        }
    },
    watch: {
        modelValue() {
            // 当外部值变化时，如果不在编辑状态，重置临时值
            if (!this.isEditing) {
                this.tempInputValue = null
            }
        }
    },
    methods: {
        // 处理原始输入，允许中间状态
        handleRawInput(value) {
            this.isEditing = true
            this.tempInputValue = value
        },

        // 失去焦点时解析并提交值
        handleInputBlur() {
            this.isEditing = false
            if (this.tempInputValue !== null) {
                let v = 0
                const value = this.tempInputValue
                if (value === "" || value === "-" || value === ".") {
                    v = 0
                } else {
                    v = parseFloat(value)
                    if (isNaN(v)) {
                        v = 0
                    }
                }
                this.tempInputValue = null
                this.handleChangeValue(v)
            }
        },

        handleInputValue(value) {
            let v = 0
            if (value === "") {
                v = 0
            } else {
                v = parseFloat(value)
                if (isNaN(v)) {
                    v = 0
                }
            }
            
            this.handleChangeValue(v)
        },

        handleChangeValue(value) {
            // console.log("change value", value)
            // it may be an element plus bug, when value is not changed, slider will also emit update:modelValue
            if (value !== this.modelValue) {
                // console.log("model value", this.modelValue)
                this.$emit("update:modelValue", value)
            }
            // this.$emit("update:modelValue", value)
        },
    }
}
</script>

<style lang="scss" scoped>
.config-title {
    font-size: 12px;
    color: #666666;
    margin: 0 0 12px 0;
}

// .config-item {
//     margin-bottom: 8px;

//     &:last-of-type {
//         margin-bottom: 0;
//     }
// }
</style>
