<script setup lang="ts">
import { onMounted } from "vue";
import { useUserStore } from "@/stores";
import MobileLayout from "@/layouts/MobileLayout.vue";

const userStore = useUserStore();

onMounted(() => userStore.loadUser());
</script>

<template>
  <MobileLayout />
</template>
