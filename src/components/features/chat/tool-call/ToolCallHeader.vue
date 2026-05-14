<script setup lang="ts">
import { inject, computed } from "vue";
import {
  WrenchIcon,
  ChevronDownIcon,
  Loader2Icon,
  CheckCircleIcon,
  XCircleIcon,
} from "lucide-vue-next";
import { ToolCallKey } from "./context";

const props = defineProps<{
  name?: string;
}>();

const context = inject(ToolCallKey);

const statusIcon = computed(() => {
  if (!context) return "done";
  return context.status.value;
});

function toggle() {
  if (context) {
    context.setIsOpen(!context.isOpen.value);
  }
}
</script>

<template>
  <button
    class="flex w-full items-center justify-between gap-4 p-3"
    @click="toggle"
  >
    <div class="flex items-center gap-2">
      <WrenchIcon class="size-4 text-muted-foreground" />
      <span class="text-sm font-medium">{{ props.name || "工具调用" }}</span>
      <Loader2Icon
        v-if="statusIcon === 'running'"
        class="size-3.5 animate-spin text-primary"
      />
      <CheckCircleIcon
        v-else-if="statusIcon === 'done'"
        class="size-3.5 text-green-500"
      />
      <XCircleIcon v-else class="size-3.5 text-destructive" />
    </div>
    <ChevronDownIcon
      :class="[
        'size-4 text-muted-foreground transition-transform',
        context?.isOpen.value ? 'rotate-180' : 'rotate-0',
      ]"
    />
  </button>
</template>
