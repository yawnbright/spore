<script setup lang="ts">
import { computed, inject } from "vue";
import { BrainIcon, ChevronDownIcon } from "lucide-vue-next";
import { ReasoningKey } from "./context";

const context = inject(ReasoningKey);

const thinkingMessage = computed(() => {
  if (!context) return "default_done";
  if (context.isStreaming.value || context.duration.value === 0) {
    return "thinking";
  }
  if (context.duration.value === undefined) {
    return "default_done";
  }
  return "duration_done";
});

function toggle() {
  if (context) {
    context.setIsOpen(!context.isOpen.value);
  }
}
</script>

<template>
  <button
    class="flex w-full items-center gap-2 text-sm text-muted-foreground transition-colors hover:text-foreground"
    @click="toggle"
  >
    <BrainIcon class="size-4" />

    <template v-if="thinkingMessage === 'thinking'">
      <span class="animate-pulse">思考中...</span>
    </template>

    <template v-else-if="thinkingMessage === 'default_done'">
      <span>思考完成</span>
    </template>

    <template v-else>
      <span>思考了 {{ context?.duration.value }} 秒</span>
    </template>

    <ChevronDownIcon
      :class="[
        'size-4 transition-transform',
        context?.isOpen.value ? 'rotate-180' : 'rotate-0',
      ]"
    />
  </button>
</template>
