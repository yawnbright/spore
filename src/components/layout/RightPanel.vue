<script setup lang="ts">
import { ref } from "vue";
import ChatView from "../chat/ChatView.vue";
import AgentDetail from "../agent/AgentDetail.vue";
import PersonalPage from "../display/PersonalPage.vue";
import type { ViewMode } from "../../types";

defineProps<{
  currentView: ViewMode;
  currentSessionId: string | null;
  currentAgentId: string | null;
}>();

const emit = defineEmits<{
  "update:currentView": [value: ViewMode];
  "update:currentSessionId": [value: string | null];
  "update:currentAgentId": [value: string | null];
}>();

const personalPageAgentId = ref<string | null>(null);

function openPersonalPage(agentId: string | null) {
  personalPageAgentId.value = agentId;
  emit("update:currentView", "personalPage");
}

function backToChat() {
  emit("update:currentView", "chat");
}

async function startChat(_agentId: string) {
  emit("update:currentView", "chat");
}

function onAgentDeleted() {
  emit("update:currentAgentId", null);
  emit("update:currentView", "chat");
}
</script>

<template>
  <div class="flex-1 h-full flex flex-col">
    <ChatView
      v-if="currentView === 'chat' && currentSessionId"
      :session-id="currentSessionId"
      @open-personal-page="openPersonalPage"
    />
    <AgentDetail
      v-else-if="currentView === 'agentDetail' && currentAgentId"
      :agent-id="currentAgentId"
      @start-chat="startChat"
      @deleted="onAgentDeleted"
    />
    <PersonalPage
      v-else-if="currentView === 'personalPage' && (personalPageAgentId || currentAgentId)"
      :agent-id="personalPageAgentId || currentAgentId!"
      @back="backToChat"
    />
    <div v-else class="flex-1 flex items-center justify-center text-gray-400">
      <p class="text-lg">选择一个会话或 Agent 开始</p>
    </div>
  </div>
</template>
