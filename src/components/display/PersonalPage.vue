<script setup lang="ts">
import { ref, onMounted } from "vue";
import { invoke } from "@tauri-apps/api/core";
import type { Agent } from "../../types";

const props = defineProps<{
  agentId: string;
}>();

const emit = defineEmits<{
  back: [];
}>();

const agent = ref<Agent | null>(null);
const pageUrl = ref<string | null>(null);
const hasPages = ref(false);

async function loadAgent() {
  try {
    agent.value = await invoke("get_agent", { id: props.agentId });
    if (agent.value) {
      // Use agent:// protocol — the Rust handler resolves the path from the DB
      // URL format: agent://localhost/{agent_id}/{path}
      pageUrl.value = `agent://localhost/${props.agentId}/pages/index.html`;
      hasPages.value = true;
    }
  } catch (e) {
    console.error("Failed to load agent:", e);
  }
}

onMounted(loadAgent);
</script>

<template>
  <div class="flex flex-col h-full bg-white">
    <!-- Back button (outside iframe, always visible) -->
    <div class="flex items-center px-4 py-2 border-b border-gray-200">
      <button
        class="flex items-center gap-1.5 px-3 py-1.5 text-sm text-gray-600 hover:text-gray-900 hover:bg-gray-100 rounded-lg transition-colors"
        @click="emit('back')"
      >
        <svg class="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
          <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M15 19l-7-7 7-7" />
        </svg>
        返回会话
      </button>
      <span class="ml-3 text-sm text-gray-500">{{ agent?.nickname || agent?.name || "个性化展示" }}</span>
    </div>

    <!-- Iframe container -->
    <div class="flex-1 relative">
      <iframe
        v-if="pageUrl && hasPages"
        :src="pageUrl"
        sandbox="allow-scripts"
        class="w-full h-full border-0"
      />
      <div v-else class="flex items-center justify-center h-full text-gray-400">
        <p>该 Agent 暂无个性化展示页</p>
      </div>
    </div>
  </div>
</template>
