<script setup lang="ts">
import { ref, onMounted } from "vue";
import { useRoute } from "vue-router";
import { useAgentStore, useSessionStore, useProviderStore } from "@/stores";
import { useMobileNavigation } from "@/composables/useMobileNavigation";
import {
  ArrowLeftIcon,
  MessageCircleIcon,
  FolderIcon,
  BotIcon,
  ChevronRightIcon,
} from "lucide-vue-next";
import type { Agent, PresetModel } from "@/types";

const route = useRoute();
const agentStore = useAgentStore();
const sessionStore = useSessionStore();
const providerStore = useProviderStore();
const { goBack, navigateToChat, navigateToWorkspace } = useMobileNavigation();

const agent = ref<Agent | null>(null);
const agentId = route.params.agentId as string;
const editNickname = ref("");
const selectedProvider = ref("");
const selectedModel = ref("");
const showModelSelector = ref(false);
const availableModels = ref<PresetModel[]>([]);

async function loadModelsForProvider(providerName: string) {
  availableModels.value = await providerStore.getModelsByProvider(providerName);
}

onMounted(async () => {
  await providerStore.loadProviders();
  agent.value = await agentStore.getAgent(agentId);
  if (agent.value) {
    editNickname.value = agent.value.nickname || "";
    selectedProvider.value = agent.value.model_provider || "";
    selectedModel.value = agent.value.model_name || "";
    if (selectedProvider.value) {
      await loadModelsForProvider(selectedProvider.value);
    }
  }
});

async function onProviderChange(providerName: string) {
  selectedProvider.value = providerName;
  selectedModel.value = "";
  await loadModelsForProvider(providerName);
  await saveAgentConfig();
}

async function onModelChange(modelName: string) {
  selectedModel.value = modelName;
  showModelSelector.value = false;
  await saveAgentConfig();
}

async function saveAgentConfig() {
  if (!agent.value) return;
  await agentStore.updateAgent({
    id: agentId,
    nickname: editNickname.value,
    avatar: agent.value.avatar,
    modelProvider: selectedProvider.value,
    modelName: selectedModel.value,
  });
}

async function startChat() {
  const session = await sessionStore.createSession(
    agentId,
    editNickname.value || agent.value?.name || "未命名"
  );
  if (session) {
    navigateToChat(session.id);
  }
}

function openWorkspace() {
  navigateToWorkspace(agentId);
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
              @blur="saveAgentConfig"
            />
            <p class="text-sm text-muted-foreground">{{ agent.name }}</p>
          </div>
        </div>

        <div class="rounded-2xl bg-card p-4">
          <h3 class="mb-3 text-sm font-medium text-muted-foreground">模型配置</h3>
          <div class="mb-3">
            <label class="mb-1 block text-xs text-muted-foreground">Provider</label>
            <select
              v-model="selectedProvider"
              class="w-full rounded-xl border border-border bg-background px-3 py-2.5 text-sm text-foreground outline-none"
              @change="onProviderChange(($event.target as HTMLSelectElement).value)"
            >
              <option value="">选择 Provider</option>
              <option v-for="provider in providerStore.providers" :key="provider.id" :value="provider.provider_name">
                {{ provider.provider_name }}
              </option>
            </select>
          </div>
          <div>
            <label class="mb-1 block text-xs text-muted-foreground">模型</label>
            <button
              class="flex w-full items-center justify-between rounded-xl border border-border bg-background px-3 py-2.5 text-sm text-foreground"
              @click="showModelSelector = true"
            >
              <span>{{ selectedModel || "选择模型" }}</span>
              <ChevronRightIcon class="size-4 text-muted-foreground" />
            </button>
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
        </div>
      </div>

      <div v-else class="flex flex-col items-center justify-center py-12">
        <div class="size-8 animate-spin rounded-full border-2 border-primary border-t-transparent" />
        <p class="mt-4 text-sm text-muted-foreground">加载中...</p>
      </div>
    </div>

    <div
      v-if="showModelSelector"
      class="absolute inset-0 z-50 flex items-end bg-black/50"
      @click.self="showModelSelector = false"
    >
      <div class="h-[70%] w-full rounded-t-3xl bg-card p-4">
        <div class="mb-4 flex items-center justify-between">
          <h2 class="text-lg font-semibold text-foreground">选择模型</h2>
          <button class="rounded-lg p-2 text-muted-foreground hover:bg-muted" @click="showModelSelector = false">
            取消
          </button>
        </div>
        <div class="space-y-2 overflow-y-auto">
          <button
            v-for="model in availableModels"
            :key="model.id"
            class="flex w-full items-center justify-between rounded-xl bg-muted p-3 text-left transition-colors active:bg-muted/80"
            @click="onModelChange(model.model_name)"
          >
            <div>
              <p class="font-medium text-foreground">{{ model.model_name }}</p>
            </div>
            <div
              v-if="selectedModel === model.model_name"
              class="flex size-5 items-center justify-center rounded-full bg-primary text-primary-foreground"
            >
              <svg class="size-3" fill="none" viewBox="0 0 24 24" stroke="currentColor">
                <path stroke-linecap="round" stroke-linejoin="round" stroke-width="3" d="M5 13l4 4L19 7" />
              </svg>
            </div>
          </button>
        </div>
      </div>
    </div>
  </div>
</template>
