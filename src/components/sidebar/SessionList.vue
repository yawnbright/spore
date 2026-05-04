<script setup lang="ts">
import { onMounted } from "vue";
import { MessageSquareIcon } from "lucide-vue-next";
import { useSessions } from "@/composables/useSessions";
import SessionItem from "./SessionItem.vue";

defineProps<{
  currentSessionId: string | null;
}>();

const emit = defineEmits<{
  select: [id: string];
  deleted: [id: string];
}>();

const { sessions, loadSessions, deleteSession } = useSessions();

async function handleDelete(id: string) {
  await deleteSession(id);
  emit("deleted", id);
}

onMounted(loadSessions);

defineExpose({ loadSessions });
</script>

<template>
  <div class="space-y-0.5 py-2">
    <!-- Session list -->
    <SessionItem
      v-for="session in sessions"
      :key="session.id"
      :session="session"
      :active="session.id === currentSessionId"
      @select="emit('select', session.id)"
      @delete="handleDelete(session.id)"
    />

    <!-- Empty state -->
    <div
      v-if="sessions.length === 0"
      class="flex flex-col items-center justify-center gap-3 py-12 text-center"
    >
      <div class="flex size-12 items-center justify-center rounded-2xl bg-muted">
        <MessageSquareIcon class="size-6 text-muted-foreground/50" />
      </div>
      <div class="space-y-1">
        <p class="text-sm font-medium text-foreground">暂无会话</p>
        <p class="text-xs text-muted-foreground">开始一个新的对话</p>
      </div>
    </div>
  </div>
</template>
