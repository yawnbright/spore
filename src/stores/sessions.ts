import { defineStore } from "pinia";
import { ref, computed } from "vue";
import { invoke } from "@tauri-apps/api/core";
import type { Session } from "@/types";

export const useSessionStore = defineStore("sessions", () => {
  // State
  const sessions = ref<Session[]>([]);
  const currentSessionId = ref<string | null>(null);

  // Getters
  const currentSession = computed(() =>
    sessions.value.find((s) => s.id === currentSessionId.value) ?? null
  );

  const sortedSessions = computed(() =>
    [...sessions.value].sort(
      (a, b) => new Date(b.updated_at).getTime() - new Date(a.updated_at).getTime()
    )
  );

  // Actions
  async function loadSessions() {
    try {
      sessions.value = await invoke("get_sessions");
    } catch (e) {
      console.error("Failed to load sessions:", e);
    }
  }

  async function getSession(id: string): Promise<Session | null> {
    try {
      return await invoke("get_session", { id });
    } catch (e) {
      console.error("Failed to get session:", e);
      return null;
    }
  }

  async function createSession(agentId: string | null, title: string): Promise<Session | null> {
    try {
      const session: Session = await invoke("create_session", { agentId, title });
      await loadSessions();
      return session;
    } catch (e) {
      console.error("Failed to create session:", e);
      return null;
    }
  }

  async function deleteSession(id: string) {
    try {
      await invoke("delete_session", { id });
      if (currentSessionId.value === id) {
        currentSessionId.value = null;
      }
      await loadSessions();
    } catch (e) {
      console.error("Failed to delete session:", e);
    }
  }

  async function updateSessionModel(id: string, modelProvider: string, modelName: string) {
    try {
      await invoke("update_session_model", { id, modelProvider, modelName });
      // Update local state
      const session = sessions.value.find((s) => s.id === id);
      if (session) {
        session.model_provider = modelProvider;
        session.model_name = modelName;
      }
    } catch (e) {
      console.error("Failed to update session model:", e);
    }
  }

  function setCurrentSession(id: string | null) {
    currentSessionId.value = id;
  }

  function getSessionByAgentId(agentId: string): Session | null {
    return sessions.value.find((s) => s.agent_id === agentId) ?? null;
  }

  return {
    sessions,
    currentSessionId,
    currentSession,
    sortedSessions,
    loadSessions,
    getSession,
    getSessionByAgentId,
    createSession,
    deleteSession,
    updateSessionModel,
    setCurrentSession,
  };
});
