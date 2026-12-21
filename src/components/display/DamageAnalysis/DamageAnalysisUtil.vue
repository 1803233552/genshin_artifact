<template>
    <div style="min-width: 100px">
        <div class="header" :title="result">{{ title }}</div>
        <div>
            <div
                v-for="(item, index) in arr"
                :key="index"
                class="item"
            >
                <div class="item-top">
                    <el-checkbox v-model="item.checked">
                        <span class="name-text">{{ item.name }}</span>
                    </el-checkbox>
                </div>
                <div class="item-bottom">
                    <input type="text" v-model.number="item.value" class="input" />
                </div>
            </div>
        </div>
    </div>
</template>

<script>
export default {
    name: "DamageAnalysisUtil",
    props: {
        arr: {},
        title: {
            default: "title"
        },
    },
    computed: {
        result() {
            let s = 0
            for (let item of this.arr) {
                if (item.checked) {
                    s += parseFloat(item.value)
                }
            }
            return Math.round(s*100000)/100000
        }
    }
}
</script>

<style lang="scss" scoped>
.header {
    display: flex;
    height: 32px;
    justify-content: center;
    align-items: center;
    background: rgb(236, 245, 255);
    color: #303133 !important;
}

.item {
    padding: 4px;
    //border-bottom: 1px solid #00000011;

    .item-top {
        display: flex;
        align-items: center;
        margin-bottom: 4px;
    }

    .name {
        margin: 0 4px;
    }

    .name-text {
        display: inline-block;
        max-width: 120px;
        white-space: normal;
        word-break: break-all;
        vertical-align: middle;
        line-height: 1.2;
    }

    :deep(.el-checkbox) {
        display: flex;
        align-items: flex-start;
        height: auto;
        margin-right: 0;

        .el-checkbox__label {
            white-space: normal;
            word-break: break-all;
            line-height: 1.2;
            padding-left: 8px;
        }

        .el-checkbox__input {
            margin-top: 2px;
        }
    }

    .input {
        border: none;
        outline: none;
        width: 100%;
        box-sizing: border-box;
        padding: 4px;
        transition: 200ms;
        border-bottom: 1px solid transparent;
        //transform-origin: left;

        &:focus {
            //background-color: #00000005;
            border-bottom: 1px solid #409EFF;
        }
    }
}
</style>