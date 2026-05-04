<script setup lang="ts">
import { computed } from "vue";
import { ArrowDownIcon } from "lucide-vue-next";
import { useStickToBottomContext } from "vue-stick-to-bottom";
import { cn } from "@/lib/utils";

defineProps<{
  class?: string;
}>();

const { isAtBottom, scrollToBottom } = useStickToBottomContext();
const showScrollButton = computed(() => !isAtBottom.value);
</script>

<template>
  <button
    v-if="showScrollButton"
    :class="
      cn(
        'absolute bottom-4 left-1/2 flex size-8 -translate-x-1/2 items-center justify-center rounded-full border border-border bg-background text-foreground shadow-sm transition-colors hover:bg-muted',
        $props.class
      )
    "
    aria-label="滚动到底部"
    @click="scrollToBottom()"
  >
    <ArrowDownIcon class="size-4" />
  </button>
</template>
