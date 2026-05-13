<script setup lang="ts">
import { useMobileNavigation } from "@/composables/useMobileNavigation";
import UserSettings from "@/components/features/settings/UserSettings.vue";
import { ArrowLeftIcon } from "lucide-vue-next";

const { goBack } = useMobileNavigation();
</script>

<template>
  <div class="flex h-full flex-col bg-background">
    <header class="flex items-center justify-between border-b border-border bg-card px-4 py-3 pt-safe">
      <button
        class="flex size-10 items-center justify-center rounded-xl text-muted-foreground transition-colors hover:bg-muted"
        @click="goBack"
      >
        <ArrowLeftIcon class="size-5" />
      </button>
      <h1 class="text-base font-semibold text-foreground">编辑资料</h1>
      <div class="size-10" />
    </header>
    <div class="flex-1 p-4">
      <UserSettings @saved="goBack" />
    </div>
  </div>
</template>
