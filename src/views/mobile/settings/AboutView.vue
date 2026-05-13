<script setup lang="ts">
import { useMobileNavigation } from "@/composables/useMobileNavigation";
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
      <h1 class="ml-3 text-base font-semibold text-foreground">关于</h1>
    </header>
    <div class="flex flex-1 flex-col items-center justify-center p-4">
      <div class="flex size-20 items-center justify-center rounded-2xl bg-primary text-3xl font-bold text-primary-foreground">
        S
      </div>
      <h2 class="mt-4 text-xl font-semibold text-foreground">Spore</h2>
      <p class="mt-2 text-sm text-muted-foreground">AI Agent 管理工具</p>
      <p class="mt-1 text-xs text-muted-foreground">版本 0.1.0</p>
    </div>
  </div>
</template>
