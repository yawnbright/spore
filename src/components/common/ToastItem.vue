<script setup lang="ts">
import { computed } from "vue";
import { XIcon, CheckCircleIcon, AlertCircleIcon, AlertTriangleIcon, InfoIcon } from "lucide-vue-next";
import type { Toast, ToastType } from "@/composables/useToast";

const props = defineProps<{
  toast: Toast;
}>();

const emit = defineEmits<{
  dismiss: [];
}>();

const config: Record<ToastType, { icon: typeof CheckCircleIcon; classes: string }> = {
  success: {
    icon: CheckCircleIcon,
    classes: "border-green-200 bg-green-50 text-green-800 dark:border-green-900 dark:bg-green-950/40 dark:text-green-200",
  },
  error: {
    icon: AlertCircleIcon,
    classes: "border-red-200 bg-red-50 text-red-800 dark:border-red-900 dark:bg-red-950/40 dark:text-red-200",
  },
  warning: {
    icon: AlertTriangleIcon,
    classes: "border-yellow-200 bg-yellow-50 text-yellow-800 dark:border-yellow-900 dark:bg-yellow-950/40 dark:text-yellow-200",
  },
  info: {
    icon: InfoIcon,
    classes: "border-blue-200 bg-blue-50 text-blue-800 dark:border-blue-900 dark:bg-blue-950/40 dark:text-blue-200",
  },
};

const current = computed(() => config[props.toast.type]);
</script>

<template>
  <div
    :class="[
      'pointer-events-auto flex items-start gap-3 rounded-xl border px-4 py-3 shadow-lg backdrop-blur-sm transition-all',
      current.classes,
    ]"
    role="alert"
  >
    <component :is="current.icon" class="mt-0.5 size-4 shrink-0" />
    <p class="flex-1 text-sm">{{ toast.message }}</p>
    <button
      class="shrink-0 rounded-md p-0.5 opacity-60 transition-opacity hover:opacity-100"
      @click="emit('dismiss')"
    >
      <XIcon class="size-3.5" />
    </button>
  </div>
</template>
