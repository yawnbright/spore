<script setup lang="ts">
import { ref } from "vue";
import Logo from "../sidebar/Logo.vue";
import SessionList from "../sidebar/SessionList.vue";
import AgentList from "../sidebar/AgentList.vue";
import UserAvatar from "../sidebar/UserAvatar.vue";
import type { ViewMode } from "../../types";

const props = defineProps<{
  currentView: ViewMode;
  currentSessionId: string | null;
  currentAgentId: string | null;
}>();

const emit = defineEmits<{
  "update:currentView": [value: ViewMode];
  "update:currentSessionId": [value: string | null];
  "update:currentAgentId": [value: string | null];
}>();

type SidebarTab = "sessions" | "agents";
const activeTab = ref<SidebarTab>("sessions");

function selectSession(id: string) {
  emit("update:currentSessionId", id);
  emit("update:currentAgentId", null);
  emit("update:currentView", "chat");
}

function onSessionDeleted(id: string) {
  if (props.currentSessionId === id) {
    emit("update:currentSessionId", null);
  }
}

function selectAgent(id: string) {
  emit("update:currentAgentId", id);
  emit("update:currentSessionId", null);
  emit("update:currentView", "agentDetail");
}
</script>

<template>
  <div class="flex flex-col w-[280px] min-w-[280px] h-full bg-white border-r border-gray-200">
    <!-- Logo -->
    <div class="px-4 pt-4 pb-2">
      <Logo />
    </div>

    <!-- Tab switcher -->
    <div class="flex mx-4 mb-2 bg-gray-100 rounded-lg p-1">
      <button
        class="flex-1 py-1.5 text-sm rounded-md transition-colors"
        :class="activeTab === 'sessions' ? 'bg-white text-gray-900 shadow-sm' : 'text-gray-500 hover:text-gray-700'"
        @click="activeTab = 'sessions'"
      >
        会话
      </button>
      <button
        class="flex-1 py-1.5 text-sm rounded-md transition-colors"
        :class="activeTab === 'agents' ? 'bg-white text-gray-900 shadow-sm' : 'text-gray-500 hover:text-gray-700'"
        @click="activeTab = 'agents'"
      >
        Agent
      </button>
    </div>

    <!-- List area -->
    <div class="flex-1 overflow-y-auto px-2">
      <SessionList
        v-if="activeTab === 'sessions'"
        :current-session-id="currentSessionId"
        @select="selectSession"
        @deleted="onSessionDeleted"
      />
      <AgentList
        v-else
        :current-agent-id="currentAgentId"
        @select="selectAgent"
      />
    </div>

    <!-- User avatar -->
    <div class="border-t border-gray-200 p-3">
      <UserAvatar />
    </div>
  </div>
</template>
