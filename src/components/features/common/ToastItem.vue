<script setup lang="ts">
import { computed, ref } from "vue";
import { XIcon, CheckCircleIcon, XCircleIcon, AlertTriangleIcon, InfoIcon } from "lucide-vue-next";
import { cn } from "@/lib/utils";
import type { Toast } from "@/composables/useToast";

const props = defineProps<{
  toast: Toast;
}>();

const emit = defineEmits<{
  close: [];
}>();

const icon = computed(() => {
  switch (props.toast.type) {
    case "success":
      return CheckCircleIcon;
    case "error":
      return XCircleIcon;
    case "warning":
      return AlertTriangleIcon;
    default:
      return InfoIcon;
  }
});

const iconClass = computed(() => {
  switch (props.toast.type) {
    case "success":
      return "text-green-500";
    case "error":
      return "text-destructive";
    case "warning":
      return "text-yellow-500";
    default:
      return "text-primary";
  }
});

const bgClass = computed(() => {
  switch (props.toast.type) {
    case "error":
      return "border-destructive/20 bg-destructive/5";
    default:
      return "border-border bg-card";
  }
});

// Swipe to dismiss (mobile)
const touchStartX = ref(0);
const touchCurrentX = ref(0);
const isSwiping = ref(false);

const swipeOffset = computed(() => {
  if (!isSwiping.value) return 0;
  return touchCurrentX.value - touchStartX.value;
});

const swipeOpacity = computed(() => {
  const offset = Math.abs(swipeOffset.value);
  return Math.max(0, 1 - offset / 150);
});

function onTouchStart(e: TouchEvent) {
  touchStartX.value = e.touches[0].clientX;
  touchCurrentX.value = e.touches[0].clientX;
  isSwiping.value = true;
}

function onTouchMove(e: TouchEvent) {
  if (!isSwiping.value) return;
  touchCurrentX.value = e.touches[0].clientX;
}

function onTouchEnd() {
  if (!isSwiping.value) return;
  const delta = touchCurrentX.value - touchStartX.value;
  if (Math.abs(delta) > 100) {
    emit("close");
  }
  isSwiping.value = false;
  touchStartX.value = 0;
  touchCurrentX.value = 0;
}
</script>

<template>
  <div
    :class="
      cn(
        'flex items-center gap-3 rounded-xl border px-4 py-3 shadow-lg backdrop-blur-sm transition-all',
        bgClass
      )
    "
    :style="{
      transform: isSwiping ? `translateX(${swipeOffset}px)` : undefined,
      opacity: isSwiping ? swipeOpacity : 1,
    }"
    @touchstart.passive="onTouchStart"
    @touchmove.passive="onTouchMove"
    @touchend="onTouchEnd"
  >
    <component :is="icon" :class="cn('size-5 shrink-0', iconClass)" />
    <p class="min-w-0 flex-1 break-all text-sm text-foreground">{{ toast.message }}</p>
    <button
      class="shrink-0 rounded-md p-1 text-muted-foreground transition-colors hover:bg-muted hover:text-foreground"
      @click="emit('close')"
    >
      <XIcon class="size-4" />
    </button>
  </div>
</template>
