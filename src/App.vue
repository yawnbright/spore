<script setup lang="ts">
import { provideAppNavigation } from "@/composables/useAppNavigation";
import { provideToast } from "@/composables/useToast";
import LeftSidebar from "@/components/layout/LeftSidebar.vue";
import RightPanel from "@/components/layout/RightPanel.vue";
import ToastContainer from "@/components/common/ToastContainer.vue";

provideAppNavigation();
provideToast();
</script>

<template>
  <div class="flex h-screen w-screen bg-background">
    <LeftSidebar />
    <RightPanel />
    <ToastContainer />
  </div>
</template>
