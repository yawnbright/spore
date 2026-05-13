<script setup lang="ts">
import type { Component } from "vue";

defineProps<{
  icon: Component;
  title: string;
  description?: string;
}>();
</script>

<template>
  <div class="flex flex-col items-center justify-center gap-3 py-12 text-center text-muted-foreground">
    <div class="flex size-16 items-center justify-center rounded-2xl bg-muted">
      <component :is="icon" class="size-8 text-muted-foreground/50" />
    </div>
    <div class="space-y-1">
      <p class="text-sm font-medium text-foreground">{{ title }}</p>
      <p v-if="description" class="text-xs text-muted-foreground">{{ description }}</p>
    </div>
  </div>
</template>
