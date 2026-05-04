<script setup lang="ts">
import { ref, onMounted, computed } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { AlertTriangleIcon, Trash2Icon, MessageCircleIcon, ChevronLeftIcon, FolderIcon } from "lucide-vue-next";
import { cn } from "@/lib/utils";
import { useAgents } from "@/composables/useAgents";
import { useModelProviders } from "@/composables/useModelProviders";
import { useAppNavigation } from "@/composables/useAppNavigation";
import ModelSettings from "../settings/ModelSettings.vue";
import type { Agent } from "@/types";

const props = defineProps<{
  agentId: string;
}>();

const emit = defineEmits<{
  startChat: [agentId: string];
  deleted: [];
}>();

const { getAgent, updateAgent, deleteAgent } = useAgents();
const { providers, loadProviders } = useModelProviders();
const { navigateToWorkspace } = useAppNavigation();

const agent = ref<Agent | null>(null);
const editNickname = ref("");
const selectedProvider = ref("");
const selectedModel = ref("");
const showModelSettings = ref(false);

const currentProvider = computed(() =>
  providers.value.find((p) => p.provider_name === selectedProvider.value)
);
const hasApiKey = computed(() => !!currentProvider.value?.api_key);

async function loadAgent() {
  const a = await getAgent(props.agentId);
  if (a) {
    agent.value = a;
    editNickname.value = a.nickname || "";
    selectedProvider.value = a.model_provider || "";
    selectedModel.value = a.model_name || "";
  }
}

async function saveNickname() {
  const a = agent.value;
  if (!a) return;
  await updateAgent({
    id: a.id,
    nickname: editNickname.value || null,
    avatar: a.avatar,
    modelProvider: selectedProvider.value || null,
    modelName: selectedModel.value || null,
  });
  a.nickname = editNickname.value || null;
}

async function saveModel() {
  const a = agent.value;
  if (!a) return;
  await updateAgent({
    id: a.id,
    nickname: a.nickname,
    avatar: a.avatar,
    modelProvider: selectedProvider.value || null,
    modelName: selectedModel.value || null,
  });
  a.model_provider = selectedProvider.value || null;
  a.model_name = selectedModel.value || null;
}

async function startChat() {
  const a = agent.value;
  if (!a) return;
  if (!selectedProvider.value || !selectedModel.value) {
    alert("请先选择模型");
    return;
  }
  if (!hasApiKey.value) {
    alert("请先为该 Provider 设置 API Key");
    return;
  }
  try {
    await invoke("create_session", {
      agentId: a.id,
      title: a.nickname || a.name || "未命名的会话",
    });
    emit("startChat", a.id);
  } catch (e) {
    console.error("Failed to create session:", e);
  }
}

async function handleDeleteAgent() {
  const a = agent.value;
  if (!a) return;
  const name = a.nickname || a.name || "未命名";
  if (!confirm(`确定删除 Agent「${name}」？关联的会话也会被删除。`)) return;
  await deleteAgent(a.id);
  emit("deleted");
}

onMounted(() => {
  loadAgent();
  loadProviders();
});
</script>

<template>
  <div class="flex h-full flex-col bg-background">
    <!-- Header -->
    <header class="flex items-center gap-3 border-b border-border bg-card px-6 py-3.5">
      <button
        class="flex size-9 items-center justify-center rounded-xl text-muted-foreground transition-colors hover:bg-muted hover:text-foreground"
        @click="$emit('startChat', '')"
      >
        <ChevronLeftIcon class="size-5" />
      </button>
      <h1 class="text-base font-semibold text-foreground">Agent 详情</h1>
    </header>

    <!-- Content -->
    <div class="flex-1 overflow-y-auto px-6 py-8">
      <div v-if="agent" class="mx-auto max-w-md space-y-8">
        <!-- Agent info card -->
        <div class="flex flex-col items-center text-center">
          <div
            :class="
              cn(
                'flex size-20 items-center justify-center rounded-2xl text-2xl font-semibold shadow-sm',
                'bg-primary text-primary-foreground'
              )
            "
          >
            <img
              v-if="agent.avatar"
              :src="agent.avatar"
              class="size-full rounded-2xl object-cover"
              alt=""
            />
            <span v-else>{{
              (agent.nickname || agent.name || "未命名").charAt(0)
            }}</span>
          </div>
          <h2 class="mt-4 text-xl font-semibold text-foreground">
            {{ agent.nickname || agent.name || "未命名" }}
          </h2>
          <p
            v-if="agent.name && agent.nickname"
            class="text-sm text-muted-foreground"
          >
            {{ agent.name }}
          </p>
          <p
            v-if="agent.description"
            class="mt-2 max-w-sm text-sm text-muted-foreground"
          >
            {{ agent.description }}
          </p>
        </div>

        <!-- Settings card -->
        <div class="space-y-6 rounded-2xl border border-border bg-card p-6">
          <!-- Edit nickname -->
          <div class="space-y-2">
            <label class="text-sm font-medium text-foreground">昵称</label>
            <input
              v-model="editNickname"
              class="w-full rounded-xl border border-border bg-background px-4 py-2.5 text-sm transition-colors placeholder:text-muted-foreground focus:border-primary focus:outline-none focus:ring-2 focus:ring-primary/10"
              placeholder="自定义昵称"
              @blur="saveNickname"
            />
          </div>

          <!-- Model selection -->
          <div class="space-y-2">
            <label class="text-sm font-medium text-foreground">模型配置</label>
            <div class="flex gap-3">
              <select
                v-model="selectedProvider"
                class="flex-1 rounded-xl border border-border bg-background px-4 py-2.5 text-sm transition-colors focus:border-primary focus:outline-none focus:ring-2 focus:ring-primary/10"
                @change="saveModel"
              >
                <option value="">选择 Provider</option>
                <option
                  v-for="p in providers"
                  :key="p.id"
                  :value="p.provider_name"
                >
                  {{ p.provider_name }}
                </option>
              </select>
              <input
                v-model="selectedModel"
                class="flex-1 rounded-xl border border-border bg-background px-4 py-2.5 text-sm transition-colors placeholder:text-muted-foreground focus:border-primary focus:outline-none focus:ring-2 focus:ring-primary/10"
                placeholder="模型名称"
                @blur="saveModel"
              />
            </div>

            <!-- API Key warning -->
            <div
              v-if="selectedProvider && !hasApiKey"
              class="flex items-center gap-3 rounded-xl border border-yellow-200 bg-yellow-50 px-4 py-3 dark:border-yellow-900 dark:bg-yellow-950/30"
            >
              <AlertTriangleIcon class="size-5 shrink-0 text-yellow-600 dark:text-yellow-500" />
              <span class="flex-1 text-sm text-yellow-800 dark:text-yellow-200">
                该 Provider 尚未设置 API Key
              </span>
              <button
                class="shrink-0 text-sm font-medium text-primary hover:underline"
                @click="showModelSettings = true"
              >
                去设置
              </button>
            </div>
          </div>
        </div>

        <!-- Actions -->
        <div class="space-y-3">
          <!-- Start chat button -->
          <button
            :class="
              cn(
                'flex w-full items-center justify-center gap-2 rounded-xl py-3 text-sm font-medium transition-all duration-200',
                selectedProvider && selectedModel && hasApiKey
                  ? 'bg-primary text-primary-foreground shadow-sm hover:bg-primary/90 hover:shadow'
                  : 'bg-muted text-muted-foreground cursor-not-allowed'
              )
            "
            :disabled="!selectedProvider || !selectedModel || !hasApiKey"
            @click="startChat"
          >
            <MessageCircleIcon class="size-4" />
            开启对话
          </button>

          <!-- Open workspace button -->
          <button
            class="flex w-full items-center justify-center gap-2 rounded-xl border border-border bg-card py-3 text-sm font-medium text-foreground transition-colors hover:bg-muted"
            @click="navigateToWorkspace(agentId)"
          >
            <FolderIcon class="size-4" />
            打开工作区
          </button>

          <!-- Delete agent -->
          <button
            class="flex w-full items-center justify-center gap-2 rounded-xl py-3 text-sm font-medium text-destructive transition-colors hover:bg-destructive/10"
            @click="handleDeleteAgent"
          >
            <Trash2Icon class="size-4" />
            删除 Agent
          </button>
        </div>
      </div>
    </div>

    <ModelSettings
      :show="showModelSettings"
      @close="showModelSettings = false"
      @update:show="(v: boolean) => { if (!v) loadProviders() }"
    />
  </div>
</template>
