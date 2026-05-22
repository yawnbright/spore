<script setup lang="ts">
import { useRoute } from "vue-router";
import { useMobileNavigation } from "@/composables/useMobileNavigation";
import { ArrowLeftIcon } from "lucide-vue-next";
import AgentDetailContent from "@/components/features/agent/AgentDetailContent.vue";

const route = useRoute();
const { goBack, navigateToChat, navigateToWorkspace } = useMobileNavigation();

const agentId = route.params.agentId as string;

function handleStartChat(sessionId: string) {
  navigateToChat(sessionId, true);
}

function handleOpenWorkspace(agentId: string) {
  navigateToWorkspace(agentId);
}

function handleDeleted() {
  goBack();
}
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
      <h1 class="ml-3 text-base font-semibold text-foreground">Agent 详情</h1>
    </header>

    <div class="flex-1 overflow-y-auto p-4">
      <AgentDetailContent
        :agent-id="agentId"
        @start-chat="handleStartChat"
        @open-workspace="handleOpenWorkspace"
        @deleted="handleDeleted"
      />
    </div>
  </div>
</template>
