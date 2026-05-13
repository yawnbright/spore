<script setup lang="ts">
import { useToast } from "@/composables/useToast";
import { useDevice } from "@/composables/useDevice";
import ToastItem from "./ToastItem.vue";

const { toasts, removeToast } = useToast();
const { isMobile } = useDevice();
</script>

<template>
  <!-- Mobile: top center with safe area -->
  <div
    v-if="isMobile"
    class="fixed inset-x-0 top-0 z-50 flex flex-col items-center gap-2 px-4 pt-safe"
    style="pointer-events: none"
  >
    <TransitionGroup
      name="toast-mobile"
      tag="div"
      class="flex w-full max-w-sm flex-col gap-2 pt-2"
      style="pointer-events: auto"
    >
      <ToastItem
        v-for="toast in toasts"
        :key="toast.id"
        :toast="toast"
        @close="removeToast(toast.id)"
      />
    </TransitionGroup>
  </div>

  <!-- Desktop: bottom right -->
  <div
    v-else
    class="fixed bottom-4 right-4 z-50 flex flex-col items-end gap-2"
  >
    <TransitionGroup name="toast-desktop">
      <ToastItem
        v-for="toast in toasts"
        :key="toast.id"
        :toast="toast"
        @close="removeToast(toast.id)"
      />
    </TransitionGroup>
  </div>
</template>

<style scoped>
/* Mobile animations - slide down from top */
.toast-mobile-enter-active {
  transition: all 0.3s cubic-bezier(0.16, 1, 0.3, 1);
}

.toast-mobile-leave-active {
  transition: all 0.2s ease-in;
}

.toast-mobile-enter-from {
  opacity: 0;
  transform: translateY(-100%);
}

.toast-mobile-leave-to {
  opacity: 0;
  transform: translateY(-50%) scale(0.95);
}

.toast-mobile-move {
  transition: transform 0.3s cubic-bezier(0.16, 1, 0.3, 1);
}

/* Desktop animations - slide in from right */
.toast-desktop-enter-active {
  transition: all 0.3s cubic-bezier(0.16, 1, 0.3, 1);
}

.toast-desktop-leave-active {
  transition: all 0.2s ease-in;
}

.toast-desktop-enter-from {
  opacity: 0;
  transform: translateX(100%);
}

.toast-desktop-leave-to {
  opacity: 0;
  transform: translateX(50%) scale(0.95);
}

.toast-desktop-move {
  transition: transform 0.3s cubic-bezier(0.16, 1, 0.3, 1);
}
</style>
