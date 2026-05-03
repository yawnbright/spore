<script setup lang="ts">
import { onMounted, ref } from "vue";
import { invoke } from "@tauri-apps/api/core";
import SessionItem from "./SessionItem.vue";
import type { Session } from "../../types";

defineProps<{
  currentSessionId: string | null;
}>();

const emit = defineEmits<{
  select: [id: string];
  deleted: [id: string];
}>();

const sessions = ref<Session[]>([]);

async function loadSessions() {
  try {
    sessions.value = await invoke("get_sessions");
  } catch (e) {
    console.error("Failed to load sessions:", e);
  }
}

async function deleteSession(id: string) {
  try {
    await invoke("delete_session", { id });
    await loadSessions();
    emit("deleted", id);
  } catch (e) {
    console.error("Failed to delete session:", e);
  }
}

onMounted(loadSessions);

defineExpose({ loadSessions });
</script>

<template>
  <div class="py-1 space-y-0.5">
    <SessionItem
      v-for="session in sessions"
      :key="session.id"
      :session="session"
      :active="session.id === currentSessionId"
      @select="emit('select', session.id)"
      @delete="deleteSession(session.id)"
    />
    <div v-if="sessions.length === 0" class="text-center text-gray-400 text-sm py-8">
      暂无会话
    </div>
  </div>
</template>
