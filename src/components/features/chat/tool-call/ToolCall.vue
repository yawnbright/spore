<script setup lang="ts">
import { ref, provide, computed } from "vue";
import { ToolCallKey } from "./context";

const props = withDefaults(
  defineProps<{
    status?: "running" | "done" | "error";
    defaultOpen?: boolean;
  }>(),
  {
    status: "running",
    defaultOpen: false,
  }
);

const isOpen = ref(props.defaultOpen);

function setIsOpen(val: boolean) {
  isOpen.value = val;
}

provide(ToolCallKey, {
  isOpen,
  setIsOpen,
  status: computed(() => props.status),
});
</script>

<template>
  <div class="not-prose mb-4 w-full rounded-md border">
    <slot />
  </div>
</template>
