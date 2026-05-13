<script setup lang="ts">
import { useRoute } from "vue-router";
import { useMobileNavigation } from "@/composables/useMobileNavigation";
import PersonalPage from "@/components/features/common/PersonalPage.vue";

const route = useRoute();
const { goBack } = useMobileNavigation();

const agentId = route.params.agentId as string;
</script>

<template>
  <PersonalPage :agent-id="agentId" @back="goBack" />
</template>
