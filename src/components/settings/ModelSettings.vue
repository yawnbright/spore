<script setup lang="ts">
import { ref, onMounted } from "vue";
import { invoke } from "@tauri-apps/api/core";
import Modal from "../common/Modal.vue";
import type { ModelProvider } from "../../types";

defineProps<{
  show: boolean;
}>();

const emit = defineEmits<{
  close: [];
}>();

const providers = ref<ModelProvider[]>([]);
const newBaseUrl = ref("");
const newApiKey = ref("");
const newProviderName = ref("");
const newApiType = ref("openai");

async function loadProviders() {
  try {
    providers.value = await invoke("get_model_providers");
  } catch (e) {
    console.error("Failed to load providers:", e);
  }
}

async function saveApiKey(providerId: string, apiKey: string) {
  try {
    await invoke("update_provider_api_key", { providerId, apiKey });
    await loadProviders();
  } catch (e) {
    console.error("Failed to save API key:", e);
  }
}

async function addCustomProvider() {
  if (!newBaseUrl.value || !newProviderName.value) return;
  try {
    await invoke("add_custom_provider", {
      baseUrl: newBaseUrl.value,
      apiType: newApiType.value,
      apiKey: newApiKey.value || null,
      providerName: newProviderName.value,
    });
    newBaseUrl.value = "";
    newApiKey.value = "";
    newProviderName.value = "";
    await loadProviders();
  } catch (e) {
    console.error("Failed to add provider:", e);
  }
}

async function deleteProvider(id: string) {
  try {
    await invoke("delete_provider", { id });
    await loadProviders();
  } catch (e) {
    console.error("Failed to delete provider:", e);
  }
}

onMounted(loadProviders);
</script>

<template>
  <Modal :show="show" title="模型配置" @close="emit('close')">
    <div class="space-y-4 max-h-96 overflow-y-auto">
      <!-- Existing providers -->
      <div v-for="p in providers" :key="p.id" class="p-3 bg-gray-50 rounded-lg space-y-2">
        <div class="flex items-center justify-between">
          <span class="text-sm font-medium text-gray-900">{{ p.provider_name }}</span>
          <button
            v-if="!p.is_preset"
            class="text-xs text-red-500 hover:text-red-700"
            @click="deleteProvider(p.id)"
          >删除</button>
        </div>
        <p class="text-xs text-gray-500">{{ p.base_url }}</p>
        <input
          :value="p.api_key || ''"
          type="password"
          class="w-full px-2 py-1.5 text-xs border border-gray-200 rounded focus:outline-none focus:border-emerald-400"
          placeholder="API Key"
          @blur="(e: Event) => saveApiKey(p.id, (e.target as HTMLInputElement).value)"
        />
      </div>

      <!-- Add custom provider -->
      <div class="border-t border-gray-200 pt-4 space-y-2">
        <p class="text-sm font-medium text-gray-700">添加自定义 Provider</p>
        <input
          v-model="newProviderName"
          class="w-full px-3 py-2 text-sm border border-gray-200 rounded-lg focus:outline-none focus:border-emerald-400"
          placeholder="Provider 名称"
        />
        <input
          v-model="newBaseUrl"
          class="w-full px-3 py-2 text-sm border border-gray-200 rounded-lg focus:outline-none focus:border-emerald-400"
          placeholder="Base URL"
        />
        <input
          v-model="newApiKey"
          type="password"
          class="w-full px-3 py-2 text-sm border border-gray-200 rounded-lg focus:outline-none focus:border-emerald-400"
          placeholder="API Key"
        />
        <button
          class="w-full py-2 bg-emerald-500 text-white text-sm rounded-lg hover:bg-emerald-600 transition-colors"
          @click="addCustomProvider"
        >
          添加
        </button>
      </div>
    </div>
  </Modal>
</template>
