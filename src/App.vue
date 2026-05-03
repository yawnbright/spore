<script setup lang="ts">
import { ref } from "vue";
import LeftSidebar from "./components/layout/LeftSidebar.vue";
import RightPanel from "./components/layout/RightPanel.vue";
import type { ViewMode } from "./types";

const currentView = ref<ViewMode>("chat");
const currentSessionId = ref<string | null>(null);
const currentAgentId = ref<string | null>(null);
</script>

<template>
  <div class="flex h-screen w-screen bg-gray-50">
    <LeftSidebar
      :current-view="currentView"
      :current-session-id="currentSessionId"
      :current-agent-id="currentAgentId"
      @update:currentView="currentView = $event"
      @update:currentSessionId="currentSessionId = $event"
      @update:currentAgentId="currentAgentId = $event"
    />
    <RightPanel
      :current-view="currentView"
      :current-session-id="currentSessionId"
      :current-agent-id="currentAgentId"
      @update:currentView="currentView = $event"
      @update:currentSessionId="currentSessionId = $event"
      @update:currentAgentId="currentAgentId = $event"
    />
  </div>
</template>
