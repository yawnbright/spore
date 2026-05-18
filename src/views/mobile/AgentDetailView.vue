<script setup lang="ts">
import { ref, onMounted } from "vue";
import { useRoute } from "vue-router";
import { useAgentStore, useSessionStore } from "@/stores";
import { useMobileNavigation } from "@/composables/useMobileNavigation";
import {
  ArrowLeftIcon,
  MessageCircleIcon,
  FolderIcon,
  BotIcon,
  ChevronRightIcon,
  Trash2Icon,
} from "lucide-vue-next";
import type { Agent } from "@/types";

const route = useRoute();
const agentStore = useAgentStore();
const sessionStore = useSessionStore();
const { goBack, navigateToChat, navigateToWorkspace } = useMobileNavigation();

const agent = ref<Agent | null>(null);
const agentId = route.params.agentId as string;
const editNickname = ref("");

onMounted(async () => {
  agent.value = await agentStore.getAgent(agentId);
  if (agent.value) {
    editNickname.value = agent.value.nickname || "";
  }
});

async function saveNickname() {
  if (!agent.value) return;
  await agentStore.updateAgent({
    id: agentId,
    nickname: editNickname.value,
    avatar: agent.value.avatar,
    modelProvider: agent.value.model_provider,
    modelName: agent.value.model_name,
  });
}

async function startChat() {
  // Check if session already exists for this agent
  const existingSession = sessionStore.getSessionByAgentId(agentId);
  if (existingSession) {
    navigateToChat(existingSession.id);
    return;
  }

  // Create new session with agent name as title
  const title = editNickname.value || agent.value?.name || "未命名";
  const session = await sessionStore.createSession(agentId, title);
  if (session) {
    navigateToChat(session.id);
  }
}

function openWorkspace() {
  navigateToWorkspace(agentId);
}

async function handleDeleteAgent() {
  if (!agent.value) return;
  const name = agent.value.nickname || agent.value.name || "未命名";
  if (!confirm(`确定删除 Agent「${name}」？关联的会话也会被删除。`)) return;
  await agentStore.deleteAgent(agentId);
  goBack();
}
</script>

<template>
  <div class="flex h-full flex-col bg-background">
    <header class="flex items-center border-b border-border bg-card px-4 py-3 pt-safe">
      <button
        class="flex size-10 items-center justify-center rounded-xl text-muted-foreground transition-colors hover:bg-muted"
        @click="goBack"
      >
        <ArrowLeftIcon class="size-5" />
      </button>
      <h1 class="ml-3 text-base font-semibold text-foreground">Agent 详情</h1>
    </header>

    <div class="flex-1 overflow-y-auto p-4">
      <div v-if="agent" class="space-y-4">
        <div class="flex items-center gap-4 rounded-2xl bg-card p-4">
          <div class="flex size-16 items-center justify-center overflow-hidden rounded-2xl bg-primary/10 text-primary">
            <img v-if="agent.avatar" :src="agent.avatar" class="size-full object-cover" alt="" />
            <BotIcon v-else class="size-8" />
          </div>
          <div class="flex-1">
            <input
              v-model="editNickname"
              type="text"
              class="w-full bg-transparent text-lg font-semibold text-foreground outline-none"
              placeholder="输入昵称"
              @blur="saveNickname"
            />
            <p class="text-sm text-muted-foreground">{{ agent.name }}</p>
          </div>
        </div>

        <div class="rounded-2xl bg-card p-4">
          <h3 class="mb-2 text-sm font-medium text-muted-foreground">描述</h3>
          <p class="text-sm text-foreground">{{ agent.description || "暂无描述" }}</p>
        </div>

        <div class="space-y-2">
          <button
            class="flex w-full items-center gap-3 rounded-xl bg-primary p-4 text-primary-foreground transition-colors active:bg-primary/90"
            @click="startChat"
          >
            <MessageCircleIcon class="size-5" />
            <span class="font-medium">开始对话</span>
          </button>

          <button
            class="flex w-full items-center gap-3 rounded-xl bg-card p-4 text-foreground transition-colors active:bg-muted"
            @click="openWorkspace"
          >
            <FolderIcon class="size-5 text-muted-foreground" />
            <span class="font-medium">工作空间</span>
            <ChevronRightIcon class="ml-auto size-4 text-muted-foreground" />
          </button>

          <button
            class="flex w-full items-center gap-3 rounded-xl bg-card p-4 text-destructive transition-colors active:bg-destructive/10"
            @click="handleDeleteAgent"
          >
            <Trash2Icon class="size-5" />
            <span class="font-medium">删除 Agent</span>
          </button>
        </div>
      </div>

      <div v-else class="flex flex-col items-center justify-center py-12">
        <div class="size-8 animate-spin rounded-full border-2 border-primary border-t-transparent" />
        <p class="mt-4 text-sm text-muted-foreground">加载中...</p>
      </div>
    </div>
  </div>
</template>
