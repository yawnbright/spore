import { ref, readonly, type Ref } from "vue";
import { invoke } from "@tauri-apps/api/core";
import type { Session } from "@/types";

interface UseSessionsReturn {
  sessions: Readonly<Ref<readonly Session[]>>;
  loadSessions: () => Promise<void>;
  deleteSession: (id: string) => Promise<void>;
  createSession: (agentId: string | null, title: string) => Promise<Session | null>;
}

export function useSessions(): UseSessionsReturn {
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
    } catch (e) {
      console.error("Failed to delete session:", e);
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

  return {
    sessions: readonly(sessions),
    loadSessions,
    deleteSession,
    createSession,
  };
}
