<script setup lang="ts">
import { ref, onMounted } from "vue";
import { invoke } from "@tauri-apps/api/core";
import Avatar from "../common/Avatar.vue";
import UserSettings from "../settings/UserSettings.vue";
import AboutDialog from "../settings/AboutDialog.vue";
import ModelSettings from "../settings/ModelSettings.vue";
import type { User } from "../../types";

const user = ref<User | null>(null);
const showMenu = ref(false);
const showUserSettings = ref(false);
const showAbout = ref(false);
const showModelSettings = ref(false);

async function loadUser() {
  try {
    user.value = await invoke("get_user");
  } catch (e) {
    console.error("Failed to load user:", e);
  }
}

onMounted(loadUser);

function openUserSettings() {
  showMenu.value = false;
  showUserSettings.value = true;
}

function openAbout() {
  showMenu.value = false;
  showAbout.value = true;
}

function openModelSettings() {
  showMenu.value = false;
  showModelSettings.value = true;
}

async function onUserUpdated() {
  await loadUser();
}
</script>

<template>
  <div class="relative">
    <div
      class="flex items-center gap-3 px-2 py-1.5 rounded-lg cursor-pointer hover:bg-gray-50 transition-colors"
      @click="showMenu = !showMenu"
    >
      <Avatar :name="user?.name || '用户'" :avatar="user?.avatar" size="sm" />
      <span class="text-sm text-gray-700 truncate">{{ user?.name || "用户" }}</span>
    </div>

    <!-- Dropdown menu -->
    <div
      v-if="showMenu"
      class="absolute bottom-full left-0 mb-1 w-48 bg-white rounded-lg shadow-lg border border-gray-200 py-1 z-50"
    >
      <button
        class="w-full text-left px-4 py-2 text-sm text-gray-700 hover:bg-gray-50 transition-colors"
        @click="openUserSettings"
      >
        用户信息
      </button>
      <button
        class="w-full text-left px-4 py-2 text-sm text-gray-700 hover:bg-gray-50 transition-colors"
        @click="openModelSettings"
      >
        模型配置
      </button>
      <button
        class="w-full text-left px-4 py-2 text-sm text-gray-700 hover:bg-gray-50 transition-colors"
        @click="openAbout"
      >
        关于
      </button>
    </div>

    <!-- Click outside to close -->
    <div
      v-if="showMenu"
      class="fixed inset-0 z-40"
      @click="showMenu = false"
    />

    <UserSettings
      :show="showUserSettings"
      :user="user"
      @close="showUserSettings = false"
      @updated="onUserUpdated"
    />
    <ModelSettings
      :show="showModelSettings"
      @close="showModelSettings = false"
    />
    <AboutDialog
      :show="showAbout"
      @close="showAbout = false"
    />
  </div>
</template>
