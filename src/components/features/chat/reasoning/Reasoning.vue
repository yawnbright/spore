<script setup lang="ts">
import { ref, watch, provide, computed } from "vue";
import { ReasoningKey } from "./context";

const props = withDefaults(
  defineProps<{
    isStreaming?: boolean;
    defaultOpen?: boolean;
    duration?: number;
  }>(),
  {
    isStreaming: false,
    defaultOpen: true,
    duration: undefined,
  }
);

const emit = defineEmits<{
  "update:duration": [value: number];
}>();

const isOpen = ref(props.defaultOpen);
const internalDuration = ref<number | undefined>(props.duration);
const startTime = ref<number | null>(null);
const hasAutoClosed = ref(false);

const MS_IN_S = 1000;
const AUTO_CLOSE_DELAY = 1000;

function setIsOpen(val: boolean) {
  isOpen.value = val;
}

watch(
  () => props.duration,
  (newVal) => {
    internalDuration.value = newVal;
  }
);

// Track duration when streaming starts and ends
watch(
  () => props.isStreaming,
  (streaming) => {
    if (streaming) {
      isOpen.value = true;
      if (startTime.value === null && props.duration === undefined) {
        startTime.value = Date.now();
      }
    } else if (startTime.value !== null) {
      const calculatedDuration = Math.ceil(
        (Date.now() - startTime.value) / MS_IN_S
      );
      internalDuration.value = calculatedDuration;
      emit("update:duration", calculatedDuration);
      startTime.value = null;
    }
  },
  { immediate: true }
);

// Auto-close logic
watch(
  [() => props.isStreaming, isOpen, () => props.defaultOpen, hasAutoClosed],
  ([streaming, open, defaultOpen, autoClosed], _, onCleanup) => {
    if (defaultOpen && !streaming && open && !autoClosed) {
      const timer = setTimeout(() => {
        isOpen.value = false;
        hasAutoClosed.value = true;
      }, AUTO_CLOSE_DELAY);

      onCleanup(() => clearTimeout(timer));
    }
  },
  { immediate: true }
);

provide(ReasoningKey, {
  isStreaming: computed(() => props.isStreaming),
  isOpen,
  setIsOpen,
  duration: computed(() => internalDuration.value),
});
</script>

<template>
  <div class="not-prose mb-4">
    <slot />
  </div>
</template>
