<script setup lang="ts">
import { MessageSquareIcon } from "lucide-vue-next";
</script>

<template>
  <div class="flex flex-col items-center justify-center py-12 text-center">
    <div class="flex size-16 items-center justify-center rounded-2xl bg-muted">
      <MessageSquareIcon class="size-8 text-muted-foreground/50" />
    </div>
    <p class="mt-4 text-sm text-muted-foreground">开始发送消息</p>
  </div>
</template>
