import { defineStore } from "pinia";
import { ref } from "vue";
import { invoke } from "@tauri-apps/api/core";
import type { User } from "@/types";

export const useUserStore = defineStore("user", () => {
  // State
  const user = ref<User | null>(null);

  // Actions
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
    user,
    loadUser,
    updateUser,
  };
});
