<script setup lang="ts">
import { inject, computed } from "vue";
import { ToolCallKey } from "./context";

const context = inject(ToolCallKey);

const isVisible = computed(() => context?.isOpen.value ?? false);
</script>

<template>
  <Transition
    enter-active-class="transition-all duration-200 ease-out"
    enter-from-class="opacity-0 max-h-0"
    enter-to-class="opacity-100 max-h-[500px]"
    leave-active-class="transition-all duration-200 ease-in"
    leave-from-class="opacity-100 max-h-[500px]"
    leave-to-class="opacity-0 max-h-0"
  >
    <div v-if="isVisible" class="overflow-hidden border-t">
      <slot />
    </div>
  </Transition>
</template>
