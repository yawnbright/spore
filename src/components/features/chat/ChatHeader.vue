<script setup lang="ts">
import { computed } from "vue";
import { useSessionStore } from "@/stores";
import { ArrowLeftIcon, SparklesIcon, FolderIcon } from "lucide-vue-next";

defineProps<{
  sessionId: string;
}>();

const emit = defineEmits<{
  openPersonalPage: [agentId: string | null];
  openWorkspace: [agentId: string];
}>();

const sessionStore = useSessionStore();

const sessionTitle = computed(() => sessionStore.currentSession?.title || "聊天");
const currentAgentId = computed(() => sessionStore.currentSession?.agent_id ?? null);
</script>

<template>
  <header class="flex items-center justify-between border-b border-border bg-card px-6 py-3.5">
    <div class="flex items-center gap-3">
      <button
        class="flex size-9 items-center justify-center rounded-xl text-muted-foreground transition-colors hover:bg-muted hover:text-foreground"
        @click="emit('openPersonalPage', null)"
      >
        <ArrowLeftIcon class="size-5" />
      </button>
      <h1 class="max-w-[300px] truncate text-base font-semibold text-foreground">
        {{ sessionTitle }}
      </h1>
    </div>
    <div class="flex items-center gap-1">
      <button
        v-if="currentAgentId"
        class="flex size-9 items-center justify-center rounded-xl text-muted-foreground transition-colors hover:bg-muted hover:text-foreground"
        @click="emit('openWorkspace', currentAgentId)"
      >
        <FolderIcon class="size-5" />
      </button>
      <button
        v-if="currentAgentId"
        class="flex size-9 items-center justify-center rounded-xl text-muted-foreground transition-colors hover:bg-muted hover:text-foreground"
        @click="emit('openPersonalPage', currentAgentId)"
      >
        <SparklesIcon class="size-5" />
      </button>
    </div>
  </header>
</template>
