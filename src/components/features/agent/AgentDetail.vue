<script setup lang="ts">
import { ChevronLeftIcon } from "lucide-vue-next";
import AgentDetailContent from "./AgentDetailContent.vue";

const props = defineProps<{
  agentId: string;
}>();

const emit = defineEmits<{
  startChat: [agentId: string];
  deleted: [];
  openWorkspace: [agentId: string];
  back: [];
}>();

function handleStartChat(_sessionId: string) {
  emit("startChat", props.agentId);
}

function handleOpenWorkspace(agentId: string) {
  emit("openWorkspace", agentId);
}

function handleDeleted() {
  emit("deleted");
}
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
      <h1 class="text-base font-semibold text-foreground">Agent 详情</h1>
    </header>

    <div class="flex-1 overflow-y-auto px-6 py-8">
      <div class="mx-auto max-w-md">
        <AgentDetailContent
          :agent-id="agentId"
          @start-chat="handleStartChat"
          @open-workspace="handleOpenWorkspace"
          @deleted="handleDeleted"
        />
      </div>
    </div>
  </div>
</template>
