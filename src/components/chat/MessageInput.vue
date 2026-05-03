<script setup lang="ts">
import { ref } from "vue";

const props = defineProps<{
  disabled?: boolean;
}>();

const emit = defineEmits<{
  send: [content: string];
}>();

const input = ref("");

function handleSend() {
  if (!input.value.trim() || props.disabled) return;
  emit("send", input.value.trim());
  input.value = "";
}

function handleKeydown(e: KeyboardEvent) {
  if (e.key === "Enter" && !e.shiftKey) {
    e.preventDefault();
    handleSend();
  }
}
</script>

<template>
  <div class="border-t border-gray-200 px-4 py-3">
    <div class="flex items-end gap-2">
      <textarea
        v-model="input"
        class="flex-1 resize-none rounded-xl border border-gray-200 px-4 py-2.5 text-sm focus:outline-none focus:border-emerald-400 transition-colors max-h-32"
        rows="1"
        placeholder="输入消息..."
        :disabled="disabled"
        @keydown="handleKeydown"
      />
      <button
        class="shrink-0 w-9 h-9 rounded-xl flex items-center justify-center transition-colors"
        :class="input.trim() && !disabled
          ? 'bg-emerald-500 text-white hover:bg-emerald-600'
          : 'bg-gray-100 text-gray-400'"
        :disabled="!input.trim() || disabled"
        @click="handleSend"
      >
        <svg class="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
          <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M5 12h14M12 5l7 7-7 7" />
        </svg>
      </button>
    </div>
  </div>
</template>
