<template>
    <div class="dsl-doc-page">
        <div class="page-header">
            <h1>MONA-DSL 语法文档</h1>
            <p class="page-description">原神伤害计算领域特定语言完整参考</p>
        </div>
        <DSLDocumentation />
    </div>
</template>

<script setup lang="ts">
import DSLDocumentation from '@/pages/MonaPlaygroundPage/DSLDocumentation.vue'
</script>

<style scoped lang="scss">
.dsl-doc-page {
    max-width: 1400px;
    margin: 0 auto;

    .page-header {
        text-align: center;
        margin-bottom: 32px;
        padding: 24px;
        background: linear-gradient(135deg, #667eea 0%, #764ba2 100%);
        border-radius: 8px;
        color: white;

        h1 {
            font-size: 2rem;
            margin: 0 0 12px 0;
            font-weight: 600;
        }

        .page-description {
            margin: 0;
            font-size: 1.1rem;
            opacity: 0.95;
        }
    }
}
</style>
