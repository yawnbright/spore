<script setup lang="ts">
import { ref, onMounted } from "vue";
import { invoke } from "@tauri-apps/api/core";
import type { Session } from "../../types";

const props = defineProps<{
  sessionId: string;
}>();

const emit = defineEmits<{
  openPersonalPage: [agentId: string | null];
}>();

const session = ref<Session | null>(null);

async function loadSession() {
  try {
    session.value = await invoke("get_session", { id: props.sessionId });
  } catch (e) {
    console.error("Failed to load session:", e);
  }
}

onMounted(loadSession);
</script>

<template>
  <div class="flex items-center justify-between px-4 py-3 border-b border-gray-200">
    <div class="flex items-center gap-2">
      <h2 class="text-base font-semibold text-gray-900">{{ session?.title || "未命名的会话" }}</h2>
    </div>
    <div class="flex items-center gap-1">
      <button
        class="p-2 text-gray-400 hover:text-gray-600 hover:bg-gray-100 rounded-lg transition-colors"
        title="个性化展示页"
        @click="emit('openPersonalPage', session?.agent_id ?? null)"
      >
        <svg class="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
          <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M9.75 17L9 20l-1 1h8l-1-1-.75-3M3 13h18M5 17h14a2 2 0 002-2V5a2 2 0 00-2-2H5a2 2 0 00-2 2v10a2 2 0 002 2z" />
        </svg>
      </button>
    </div>
  </div>
</template>
