<script setup lang="ts">
import { inject, computed } from "vue";
import { Markdown } from "vue-stream-markdown";
import { ReasoningKey } from "./context";

defineProps<{
  content: string;
}>();

const context = inject(ReasoningKey);

const isVisible = computed(() => context?.isOpen.value ?? true);
</script>

<template>
  <Transition
    enter-active-class="transition-all duration-200 ease-out"
    enter-from-class="opacity-0 max-h-0"
    enter-to-class="opacity-100 max-h-[1000px]"
    leave-active-class="transition-all duration-200 ease-in"
    leave-from-class="opacity-100 max-h-[1000px]"
    leave-to-class="opacity-0 max-h-0"
  >
    <div
      v-if="isVisible && content"
      class="mt-2 overflow-hidden text-sm text-muted-foreground"
    >
      <div class="stream-markdown">
        <Markdown :content="content" />
      </div>
    </div>
  </Transition>
</template>
