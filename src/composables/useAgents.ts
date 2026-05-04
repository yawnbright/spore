import { ref, readonly, type Ref } from "vue";
import { invoke } from "@tauri-apps/api/core";
import type { Agent } from "@/types";

interface UseAgentsReturn {
  agents: Readonly<Ref<readonly Agent[]>>;
  loadAgents: () => Promise<void>;
  getAgent: (id: string) => Promise<Agent | null>;
  importAgent: (dirPath: string) => Promise<void>;
  updateAgent: (params: {
    id: string;
    nickname: string | null;
    avatar: string | null;
    modelProvider: string | null;
    modelName: string | null;
  }) => Promise<void>;
  deleteAgent: (id: string) => Promise<void>;
}

export function useAgents(): UseAgentsReturn {
  const agents = ref<Agent[]>([]);

  async function loadAgents() {
    try {
      agents.value = await invoke("get_agents");
    } catch (e) {
      console.error("Failed to load agents:", e);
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

  async function updateAgent(params: {
    id: string;
    nickname: string | null;
    avatar: string | null;
    modelProvider: string | null;
    modelName: string | null;
  }) {
    try {
      await invoke("update_agent", params);
    } catch (e) {
      console.error("Failed to update agent:", e);
    }
  }

  async function deleteAgent(id: string) {
    try {
      await invoke("remove_agent", { id });
      await loadAgents();
    } catch (e) {
      console.error("Failed to delete agent:", e);
    }
  }

  return {
    agents: readonly(agents),
    loadAgents,
    getAgent,
    importAgent,
    updateAgent,
    deleteAgent,
  };
}
