<script setup lang="ts">
import { useMobileNavigation } from "@/composables/useMobileNavigation";
import ModelSettings from "@/components/features/settings/ModelSettings.vue";
import { ArrowLeftIcon } from "lucide-vue-next";

const { goBack } = useMobileNavigation();
</script>

<template>
  <div class="flex h-full flex-col bg-background">
    <header class="flex items-center border-b border-border bg-card px-4 py-3 pt-safe">
      <button
        class="flex size-10 items-center justify-center rounded-xl text-muted-foreground transition-colors hover:bg-muted"
        @click="goBack"
      >
        <ArrowLeftIcon class="size-5" />
      </button>
      <h1 class="ml-3 text-base font-semibold text-foreground">模型配置</h1>
    </header>
    <div class="flex-1 overflow-y-auto p-4">
      <ModelSettings />
    </div>
  </div>
</template>
