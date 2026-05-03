<script setup lang="ts">
import { ref, onMounted, computed } from "vue";
import { invoke } from "@tauri-apps/api/core";
import Avatar from "../common/Avatar.vue";
import ModelSettings from "../settings/ModelSettings.vue";
import type { Agent, ModelProvider } from "../../types";

const props = defineProps<{
  agentId: string;
}>();

const emit = defineEmits<{
  startChat: [agentId: string];
  deleted: [];
}>();

const agent = ref<Agent | null>(null);
const editNickname = ref("");
const providers = ref<ModelProvider[]>([]);
const selectedProvider = ref<string>("");
const selectedModel = ref<string>("");
const showModelSettings = ref(false);

const currentProvider = computed(() =>
  providers.value.find(p => p.provider_name === selectedProvider.value)
);
const hasApiKey = computed(() => !!currentProvider.value?.api_key);

async function loadAgent() {
  try {
    const a: Agent = await invoke("get_agent", { id: props.agentId });
    agent.value = a;
    editNickname.value = a.nickname || "";
    selectedProvider.value = a.model_provider || "";
    selectedModel.value = a.model_name || "";
  } catch (e) {
    console.error("Failed to load agent:", e);
  }
}

async function loadProviders() {
  try {
    providers.value = await invoke("get_model_providers");
  } catch (e) {
    console.error("Failed to load providers:", e);
  }
}

async function saveNickname() {
  const a = agent.value;
  if (!a) return;
  try {
    await invoke("update_agent", {
      id: a.id,
      nickname: editNickname.value || null,
      avatar: a.avatar,
      modelProvider: selectedProvider.value || null,
      modelName: selectedModel.value || null,
    });
    a.nickname = editNickname.value || null;
  } catch (e) {
    console.error("Failed to save nickname:", e);
  }
}

async function saveModel() {
  const a = agent.value;
  if (!a) return;
  try {
    await invoke("update_agent", {
      id: a.id,
      nickname: a.nickname,
      avatar: a.avatar,
      modelProvider: selectedProvider.value || null,
      modelName: selectedModel.value || null,
    });
    a.model_provider = selectedProvider.value || null;
    a.model_name = selectedModel.value || null;
  } catch (e) {
    console.error("Failed to save model:", e);
  }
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

async function deleteAgent() {
  const a = agent.value;
  if (!a) return;
  const name = a.nickname || a.name || "未命名";
  if (!confirm(`确定删除 Agent「${name}」？关联的会话也会被删除。`)) return;
  try {
    await invoke("remove_agent", { id: a.id });
    emit("deleted");
  } catch (e) {
    console.error("Failed to delete agent:", e);
  }
}

onMounted(() => {
  loadAgent();
  loadProviders();
});
</script>

<template>
  <div class="flex flex-col h-full bg-white">
    <div class="flex-1 overflow-y-auto px-6 py-8">
      <div v-if="agent" class="max-w-md mx-auto space-y-6">
        <!-- Agent info -->
        <div class="flex flex-col items-center text-center">
          <Avatar :name="agent.nickname || agent.name || '未命名'" :avatar="agent.avatar" size="lg" />
          <h2 class="mt-3 text-lg font-semibold text-gray-900">{{ agent.nickname || agent.name || "未命名" }}</h2>
          <p v-if="agent.name && agent.nickname" class="text-sm text-gray-500">{{ agent.name }}</p>
          <p v-if="agent.description" class="mt-2 text-sm text-gray-600">{{ agent.description }}</p>
        </div>

        <!-- Edit nickname -->
        <div class="space-y-1.5">
          <label class="text-sm font-medium text-gray-700">昵称</label>
          <input
            v-model="editNickname"
            class="w-full px-3 py-2 text-sm border border-gray-200 rounded-lg focus:outline-none focus:border-emerald-400"
            placeholder="自定义昵称"
            @blur="saveNickname"
          />
        </div>

        <!-- Model selection -->
        <div class="space-y-1.5">
          <label class="text-sm font-medium text-gray-700">模型</label>
          <div class="flex gap-2">
            <select
              v-model="selectedProvider"
              class="flex-1 px-3 py-2 text-sm border border-gray-200 rounded-lg focus:outline-none focus:border-emerald-400"
              @change="saveModel"
            >
              <option value="">选择 Provider</option>
              <option v-for="p in providers" :key="p.id" :value="p.provider_name">{{ p.provider_name }}</option>
            </select>
            <input
              v-model="selectedModel"
              class="flex-1 px-3 py-2 text-sm border border-gray-200 rounded-lg focus:outline-none focus:border-emerald-400"
              placeholder="模型名称"
              @blur="saveModel"
            />
          </div>

          <!-- API Key warning -->
          <div
            v-if="selectedProvider && !hasApiKey"
            class="flex items-center gap-2 px-3 py-2 bg-amber-50 border border-amber-200 rounded-lg"
          >
            <svg class="w-4 h-4 text-amber-500 shrink-0" fill="none" stroke="currentColor" viewBox="0 0 24 24">
              <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M12 9v2m0 4h.01m-6.938 4h13.856c1.54 0 2.502-1.667 1.732-2.5L13.732 4c-.77-.833-1.964-.833-2.732 0L4.082 16.5c-.77.833.192 2.5 1.732 2.5z" />
            </svg>
            <span class="text-xs text-amber-700 flex-1">该 Provider 尚未设置 API Key</span>
            <button
              class="text-xs text-emerald-600 font-medium hover:underline shrink-0"
              @click="showModelSettings = true"
            >
              去设置
            </button>
          </div>
        </div>

        <!-- Start chat button -->
        <button
          class="w-full py-2.5 bg-emerald-500 text-white text-sm font-medium rounded-lg hover:bg-emerald-600 transition-colors"
          @click="startChat"
        >
          开启对话
        </button>

        <!-- Delete agent -->
        <button
          class="w-full py-2 text-sm text-red-500 hover:text-red-700 hover:bg-red-50 rounded-lg transition-colors"
          @click="deleteAgent"
        >
          删除 Agent
        </button>
      </div>
    </div>

    <ModelSettings
      :show="showModelSettings"
      @close="showModelSettings = false; loadProviders()"
    />
  </div>
</template>
