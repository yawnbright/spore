import { defineStore } from "pinia";
import { ref, computed } from "vue";
import { invoke } from "@tauri-apps/api/core";
import type { Agent } from "@/types";

export const useAgentStore = defineStore("agents", () => {
  // State
  const agents = ref<Agent[]>([]);
  const currentAgentId = ref<string | null>(null);

  // Getters
  const currentAgent = computed(() =>
    agents.value.find((a) => a.id === currentAgentId.value) ?? null
  );

  // Actions
  async function loadAgents() {
    try {
      agents.value = await invoke("get_agents");
    } catch (e) {
      console.error("Failed to load agents:", e);
    }
  }

  async function createAgent(): Promise<Agent | null> {
    try {
      const agent: Agent = await invoke("create_agent");
      await loadAgents();
      return agent;
    } catch (e) {
      console.error("Failed to create agent:", e);
      return null;
    }
  }

  async function getAgent(id: string): Promise<Agent | null> {
    try {
      return await invoke("get_agent", { id });
    } catch (e) {
      console.error("Failed to get agent:", e);
      return null;
    }
  }

  async function importAgent(dirPath: string) {
    try {
      await invoke("import_agent", { dirPath });
      await loadAgents();
    } catch (e) {
      console.error("Failed to import agent:", e);
    }
  }

  async function importAgentFromRemote(url: string) {
    try {
      await invoke("import_agent_from_remote", { url });
      await loadAgents();
    } catch (e) {
      console.error("Failed to import agent from remote:", e);
      throw e;
    }
  }

  async function updateAgent(params: {
    id: string;
    nickname: string | null;
    avatar: string | null;
    modelProvider: string | null;
    modelName: string | null;
  }) {
    try {
      await invoke("update_agent", params);
      await loadAgents();
    } catch (e) {
      console.error("Failed to update agent:", e);
    }
  }

  async function deleteAgent(id: string) {
    try {
      await invoke("remove_agent", { id });
      if (currentAgentId.value === id) {
        currentAgentId.value = null;
      }
      await loadAgents();
    } catch (e) {
      console.error("Failed to delete agent:", e);
    }
  }

  function setCurrentAgent(id: string | null) {
    currentAgentId.value = id;
  }

  return {
    agents,
    currentAgentId,
    currentAgent,
    loadAgents,
    getAgent,
    createAgent,
    importAgent,
    importAgentFromRemote,
    updateAgent,
    deleteAgent,
    setCurrentAgent,
  };
});
