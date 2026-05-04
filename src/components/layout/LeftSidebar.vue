<script setup lang="ts">
import { ref } from "vue";
import { cn } from "@/lib/utils";
import { useAppNavigation } from "@/composables/useAppNavigation";
import { PanelRight } from "lucide-vue-next";
import Logo from "../sidebar/Logo.vue";
import SessionList from "../sidebar/SessionList.vue";
import AgentList from "../sidebar/AgentList.vue";
import UserAvatar from "../sidebar/UserAvatar.vue";

const { currentSessionId, currentAgentId, navigateToChat, navigateToAgentDetail } =
  useAppNavigation();

type SidebarTab = "sessions" | "agents";
const activeTab = ref<SidebarTab>("sessions");
const isCollapsed = ref(false);

function selectSession(id: string) {
  navigateToChat(id);
}

function onSessionDeleted(id: string) {
  if (currentSessionId.value === id) {
    // Current session was deleted, stay on chat view but clear session
  }
}

function selectAgent(id: string) {
  navigateToAgentDetail(id);
}

function toggleCollapse() {
  isCollapsed.value = !isCollapsed.value;
}
</script>

<template>
  <aside
    :class="
      cn(
        'flex h-full flex-col bg-card transition-all duration-300 ease-in-out',
        isCollapsed ? 'w-[60px]' : 'w-[280px]'
      )
    "
  >
    <!-- Logo area -->
    <div
      :class="
        cn(
          'flex items-center py-4',
          isCollapsed ? 'justify-center px-2' : 'justify-between px-5'
        )
      "
    >
      <!-- Collapsed: Logo icon as expand button -->
      <button
        v-if="isCollapsed"
        class="flex size-8 items-center justify-center rounded-xl bg-primary text-sm font-bold text-primary-foreground shadow-sm transition-transform hover:scale-105"
        @click="toggleCollapse"
      >
        S
      </button>
      <template v-else>
        <Logo />
        <!-- Collapse toggle button -->
        <button
          class="flex items-center justify-center rounded-lg p-1.5 text-muted-foreground transition-colors hover:bg-muted hover:text-foreground"
          @click="toggleCollapse"
          title="关闭边栏"
        >
          <PanelRight class="size-4" />
        </button>
      </template>
    </div>

    <!-- Tab switcher -->
    <div v-if="!isCollapsed" class="mx-3 mb-3 flex rounded-lg bg-muted p-1">
      <button
        :class="
          cn(
            'flex-1 rounded-md py-1.5 text-sm font-medium transition-all duration-200',
            activeTab === 'sessions'
              ? 'bg-background text-foreground shadow-sm'
              : 'text-muted-foreground hover:text-foreground'
          )
        "
        @click="activeTab = 'sessions'"
      >
        会话
      </button>
      <button
        :class="
          cn(
            'flex-1 rounded-md py-1.5 text-sm font-medium transition-all duration-200',
            activeTab === 'agents'
              ? 'bg-background text-foreground shadow-sm'
              : 'text-muted-foreground hover:text-foreground'
          )
        "
        @click="activeTab = 'agents'"
      >
        Agent
      </button>
    </div>

    <!-- List area -->
    <div v-if="!isCollapsed" class="flex-1 overflow-y-auto px-3">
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

    <!-- Spacer to push avatar to bottom when collapsed -->
    <div v-if="isCollapsed" class="flex-1"></div>

    <!-- User avatar -->
    <div :class="cn('py-2', isCollapsed ? 'px-2' : 'px-4')">
      <!-- Collapsed: show only avatar icon -->
      <div
        v-if="isCollapsed"
        class="flex cursor-pointer items-center justify-center"
      >
        <div
          class="flex size-9 items-center justify-center overflow-hidden rounded-full bg-primary text-xs font-medium text-primary-foreground"
        >
          <span>U</span>
        </div>
      </div>
      <UserAvatar v-else />
    </div>
  </aside>
</template>
