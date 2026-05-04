<script setup lang="ts">
import { ref } from "vue";
import { useAppNavigation } from "@/composables/useAppNavigation";
import ChatView from "../chat/ChatView.vue";
import AgentDetail from "../agent/AgentDetail.vue";
import PersonalPage from "../display/PersonalPage.vue";
import WorkspaceView from "../workspace/WorkspaceView.vue";

const {
  currentView,
  currentSessionId,
  currentAgentId,
  navigateToPersonalPage,
  navigateToAgentDetail,
  navigateBack,
} = useAppNavigation();

const personalPageAgentId = ref<string | null>(null);

function openPersonalPage(agentId: string | null) {
  if (agentId) {
    personalPageAgentId.value = agentId;
  }
  navigateToPersonalPage(agentId || currentAgentId.value || "");
}

function backToChat() {
  navigateBack();
}

async function startChat(_agentId: string) {
  navigateBack();
}

function onAgentDeleted() {
  navigateBack();
}
</script>

<template>
  <main class="flex h-full flex-1 flex-col bg-background">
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
      v-else-if="
        currentView === 'personalPage' &&
        (personalPageAgentId || currentAgentId)
      "
      :agent-id="personalPageAgentId || currentAgentId!"
      @back="backToChat"
    />
    <WorkspaceView
      v-else-if="currentView === 'workspace' && currentAgentId"
      :agent-id="currentAgentId"
      @back="navigateToAgentDetail(currentAgentId)"
    />
    <div
      v-else
      class="flex flex-1 flex-col items-center justify-center gap-4 text-muted-foreground"
    >
      <div class="flex size-16 items-center justify-center rounded-2xl bg-muted">
        <svg
          class="size-8 text-muted-foreground/50"
          fill="none"
          viewBox="0 0 24 24"
          stroke="currentColor"
        >
          <path
            stroke-linecap="round"
            stroke-linejoin="round"
            stroke-width="1.5"
            d="M8 12h.01M12 12h.01M16 12h.01M21 12c0 4.418-4.03 8-9 8a9.863 9.863 0 01-4.255-.949L3 20l1.395-3.72C3.512 15.042 3 13.574 3 12c0-4.418 4.03-8 9-8s9 3.582 9 8z"
          />
        </svg>
      </div>
      <div class="text-center">
        <p class="text-base font-medium text-foreground">开始对话</p>
        <p class="mt-1 text-sm text-muted-foreground">
          选择一个会话或 Agent 开始聊天
        </p>
      </div>
    </div>
  </main>
</template>
