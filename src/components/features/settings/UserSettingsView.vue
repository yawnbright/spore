<script setup lang="ts">
import { ChevronLeftIcon } from "lucide-vue-next";
import UserSettings from "@/components/features/settings/UserSettings.vue";

const emit = defineEmits<{
  back: [];
}>();
</script>

<template>
  <div class="flex h-full flex-col bg-background">
    <header class="flex items-center gap-3 border-b border-border bg-card px-6 py-3.5">
      <button
        class="flex size-9 items-center justify-center rounded-xl text-muted-foreground transition-colors hover:bg-muted hover:text-foreground"
        @click="emit('back')"
      >
        <ChevronLeftIcon class="size-5" />
      </button>
      <h1 class="text-base font-semibold text-foreground">用户设置</h1>
    </header>
    <div class="flex-1 overflow-y-auto p-6">
      <div class="mx-auto max-w-md">
        <UserSettings @saved="emit('back')" />
      </div>
    </div>
  </div>
</template>
