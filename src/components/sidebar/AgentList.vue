<script setup lang="ts">
import { onMounted, ref } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { open } from "@tauri-apps/plugin-dialog";
import AgentItem from "./AgentItem.vue";
import type { Agent } from "../../types";


defineProps<{
  currentAgentId: string | null;
}>();

const emit = defineEmits<{
  select: [id: string];
}>();

const agents = ref<Agent[]>([]);
const importing = ref(false);

async function loadAgents() {
  try {
    agents.value = await invoke("get_agents");
  } catch (e) {
    console.error("Failed to load agents:", e);
  }
}

async function importAgent() {
  if (importing.value) return;

  try {
    const selected = await open({
      directory: true,
      multiple: false,
      title: "选择 Agent 目录",
    });

    if (!selected) return;

    importing.value = true;
    await invoke("import_agent", { dirPath: selected });
    await loadAgents();
  } catch (e) {
    console.error("Failed to import agent:", e);
  } finally {
    importing.value = false;
  }
}

onMounted(loadAgents);

defineExpose({ loadAgents });
</script>

<template>
  <div class="py-1 space-y-0.5">
    <!-- Import button -->
    <button
      class="w-full flex items-center justify-center gap-1.5 px-3 py-2 mb-1 text-sm text-emerald-600 border border-dashed border-emerald-300 rounded-lg hover:bg-emerald-50 transition-colors"
      :class="{ 'opacity-50 cursor-not-allowed': importing }"
      :disabled="importing"
      @click="importAgent"
    >
      <svg class="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
        <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M12 4v16m8-8H4" />
      </svg>
      {{ importing ? "导入中..." : "导入 Agent 目录" }}
    </button>

    <AgentItem
      v-for="agent in agents"
      :key="agent.id"
      :agent="agent"
      :active="agent.id === currentAgentId"
      @select="emit('select', agent.id)"
    />
    <div v-if="agents.length === 0" class="text-center text-gray-400 text-sm py-4">
      暂无 Agent，点击上方导入
    </div>
  </div>
</template>
