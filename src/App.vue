<script setup lang="ts">
import { watch } from "vue";
import { useRouter, useRoute } from "vue-router";
import { useDevice } from "@/composables/useDevice";
import { provideToast } from "@/composables/useToast";

provideToast();

const router = useRouter();
const route = useRoute();
const { isMobile } = useDevice();

watch(
  [isMobile, () => route.path],
  ([mobile, path]) => {
    if (mobile && path === "/") {
      router.replace("/mobile");
    } else if (!mobile && path.startsWith("/mobile")) {
      router.replace("/");
    }
  },
  { immediate: true }
);
</script>

<template>
  <router-view />
</template>
