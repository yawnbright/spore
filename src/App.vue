<script setup lang="ts">
import { provideAppNavigation } from "@/composables/useAppNavigation";
import LeftSidebar from "@/components/layout/LeftSidebar.vue";
import RightPanel from "@/components/layout/RightPanel.vue";

provideAppNavigation();
</script>

<template>
  <div class="flex h-screen w-screen bg-background">
    <LeftSidebar />
    <RightPanel />
  </div>
</template>
