<script setup lang="ts">
import { SparklesIcon } from "lucide-vue-next";
import { cn } from "@/lib/utils";

defineProps<{
  class?: string;
}>();
</script>

<template>
  <div
    :class="
      cn(
        'flex flex-col items-center justify-center gap-4 py-16 text-center',
        $props.class
      )
    "
  >
    <div class="flex size-14 items-center justify-center rounded-2xl bg-primary/10">
      <SparklesIcon class="size-7 text-primary" />
    </div>
    <div class="space-y-1.5">
      <h3 class="text-base font-medium text-foreground">开始新的对话</h3>
      <p class="text-sm text-muted-foreground">
        发送消息开始与 AI 助手交流
      </p>
    </div>
  </div>
</template>
