<script setup lang="ts">
import Modal from "../common/Modal.vue";

defineProps<{
  show: boolean;
}>();

const emit = defineEmits<{
  close: [];
}>();
</script>

<template>
  <Modal :show="show" title="关于 Spore" @close="emit('close')">
    <div class="text-center space-y-3">
      <div class="w-16 h-16 rounded-2xl bg-emerald-500 flex items-center justify-center mx-auto">
        <span class="text-white font-bold text-2xl">S</span>
      </div>
      <div>
        <h3 class="text-lg font-semibold text-gray-900">Spore</h3>
        <p class="text-sm text-gray-500">v0.1.0</p>
      </div>
      <p class="text-sm text-gray-600">一个 Agent 平台，让 AI 不只是聊天。</p>
    </div>
  </Modal>
</template>
