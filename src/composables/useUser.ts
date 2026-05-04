import { ref, readonly, type Ref } from "vue";
import { invoke } from "@tauri-apps/api/core";
import type { User } from "@/types";

interface UseUserReturn {
  user: Readonly<Ref<User | null>>;
  loadUser: () => Promise<void>;
  updateUser: (name: string, avatar: string | null) => Promise<void>;
}

export function useUser(): UseUserReturn {
  const user = ref<User | null>(null);

  async function loadUser() {
    try {
      user.value = await invoke("get_user");
    } catch (e) {
      console.error("Failed to load user:", e);
    }
  }

  async function updateUser(name: string, avatar: string | null) {
    try {
      await invoke("update_user", { name, avatar });
      await loadUser();
    } catch (e) {
      console.error("Failed to update user:", e);
    }
  }

  return {
    user: readonly(user),
    loadUser,
    updateUser,
  };
}
