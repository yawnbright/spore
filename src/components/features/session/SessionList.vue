<script setup lang="ts">
import { onMounted } from "vue";
import { MessageSquareIcon } from "lucide-vue-next";
import { useSessionStore } from "@/stores";
import SessionItem from "./SessionItem.vue";

defineProps<{
  currentSessionId: string | null;
}>();

const emit = defineEmits<{
  select: [id: string];
  deleted: [id: string];
}>();

const sessionStore = useSessionStore();

async function handleDelete(id: string) {
  await sessionStore.deleteSession(id);
  emit("deleted", id);
}

onMounted(() => sessionStore.loadSessions());
</script>

<template>
  <div class="space-y-1 py-2">
    <div class="space-y-0.5">
      <SessionItem
        v-for="session in sessionStore.sortedSessions"
        :key="session.id"
        :session="session"
        :active="session.id === currentSessionId"
        @select="emit('select', session.id)"
        @delete="handleDelete(session.id)"
      />
    </div>

    <div
      v-if="sessionStore.sessions.length === 0"
      class="flex flex-col items-center justify-center gap-3 py-12 text-center"
    >
      <div class="flex size-12 items-center justify-center rounded-2xl bg-muted">
        <MessageSquareIcon class="size-6 text-muted-foreground/50" />
      </div>
      <div class="space-y-1">
        <p class="text-sm font-medium text-foreground">暂无会话</p>
        <p class="text-xs text-muted-foreground">选择一个 Agent 开始对话</p>
      </div>
    </div>
  </div>
</template>
