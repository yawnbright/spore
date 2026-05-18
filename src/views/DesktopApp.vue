<script setup lang="ts">
import { provideDesktopNavigation } from "@/composables/useDesktopNavigation";
import { useSessionStore, useAgentStore } from "@/stores";
import DesktopLayout from "@/layouts/DesktopLayout.vue";
import ChatView from "@/components/features/chat/ChatView.vue";
import AgentDetail from "@/components/features/agent/AgentDetail.vue";
import WorkspaceView from "@/components/features/workspace/WorkspaceView.vue";
import PersonalPage from "@/components/features/common/PersonalPage.vue";
import SessionList from "@/components/features/session/SessionList.vue";
import AgentList from "@/components/features/agent/AgentList.vue";
import ModelSettingsView from "@/components/features/settings/ModelSettingsView.vue";
import UserSettingsView from "@/components/features/settings/UserSettingsView.vue";
import AboutView from "@/components/features/common/AboutView.vue";

const {
  currentView,
  currentSessionId,
  currentAgentId,
  navigateToChat,
  navigateToAgentDetail,
  navigateToPersonalPage,
  navigateToWorkspace,
  navigateToModelSettings,
  navigateBack,
} = provideDesktopNavigation();

const sessionStore = useSessionStore();
const agentStore = useAgentStore();

function selectSession(id: string) {
  navigateToChat(id);
}

function selectAgent(id: string) {
  navigateToAgentDetail(id);
}

async function handleStartChat(agentId: string) {
  // Check if session already exists for this agent
  const existingSession = sessionStore.getSessionByAgentId(agentId);
  if (existingSession) {
    navigateToChat(existingSession.id);
    return;
  }

  // Get agent name for session title
  const agent = await agentStore.getAgent(agentId);
  const title = agent?.nickname || agent?.name || "未命名";

  // Create new session
  const session = await sessionStore.createSession(agentId, title);
  if (session) {
    navigateToChat(session.id);
  }
}

function handleOpenWorkspace(agentId: string) {
  navigateToWorkspace(agentId);
}

function handleOpenPersonalPage(agentId: string | null) {
  if (agentId) {
    navigateToPersonalPage(agentId);
  }
}
</script>

<template>
  <DesktopLayout>
    <template #sidebar-content="{ activeTab }">
      <SessionList
        v-if="activeTab === 'sessions'"
        :current-session-id="currentSessionId"
        @select="selectSession"
      />
      <AgentList
        v-else
        :current-agent-id="currentAgentId"
        @select="selectAgent"
      />
    </template>

    <ChatView
      v-if="currentView === 'chat' && currentSessionId"
      :session-id="currentSessionId"
      @open-personal-page="handleOpenPersonalPage"
      @open-workspace="handleOpenWorkspace"
      @open-model-settings="navigateToModelSettings"
    />
    <AgentDetail
      v-else-if="currentView === 'agentDetail' && currentAgentId"
      :agent-id="currentAgentId"
      @start-chat="handleStartChat"
      @deleted="navigateBack"
      @open-workspace="handleOpenWorkspace"
      @back="navigateBack"
    />
    <WorkspaceView
      v-else-if="currentView === 'workspace' && currentAgentId"
      :agent-id="currentAgentId"
      @back="navigateBack"
    />
    <PersonalPage
      v-else-if="currentView === 'personalPage' && currentAgentId"
      :agent-id="currentAgentId"
      @back="navigateBack"
    />
    <ModelSettingsView
      v-else-if="currentView === 'modelSettings'"
      @back="navigateBack"
    />
    <UserSettingsView
      v-else-if="currentView === 'userSettings'"
      @back="navigateBack"
    />
    <AboutView
      v-else-if="currentView === 'about'"
      @back="navigateBack"
    />
    <div
      v-else
      class="flex flex-1 flex-col items-center justify-center gap-4 text-muted-foreground"
    >
      <div class="flex size-16 items-center justify-center rounded-2xl bg-muted">
        <svg class="size-8 text-muted-foreground/50" fill="none" viewBox="0 0 24 24" stroke="currentColor">
          <path stroke-linecap="round" stroke-linejoin="round" stroke-width="1.5"
            d="M8 12h.01M12 12h.01M16 12h.01M21 12c0 4.418-4.03 8-9 8a9.863 9.863 0 01-4.255-.949L3 20l1.395-3.72C3.512 15.042 3 13.574 3 12c0-4.418 4.03-8 9-8s9 3.582 9 8z" />
        </svg>
      </div>
      <div class="text-center">
        <p class="text-base font-medium text-foreground">开始对话</p>
        <p class="mt-1 text-sm text-muted-foreground">选择一个会话或 Agent 开始聊天</p>
      </div>
    </div>
  </DesktopLayout>
</template>
