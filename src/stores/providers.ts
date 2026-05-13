import { defineStore } from "pinia";
import { ref, computed } from "vue";
import { invoke } from "@tauri-apps/api/core";
import type { ModelProvider, PresetModel } from "@/types";

export const useProviderStore = defineStore("providers", () => {
  // State
  const providers = ref<ModelProvider[]>([]);

  // Getters
  const presetProviders = computed(() => providers.value.filter((p) => p.is_preset));
  const customProviders = computed(() => providers.value.filter((p) => !p.is_preset));

  // Actions
  async function loadProviders() {
    try {
      providers.value = await invoke("get_model_providers");
    } catch (e) {
      console.error("Failed to load providers:", e);
    }
  }

  async function getModelsByProvider(providerName: string): Promise<PresetModel[]> {
    try {
      return await invoke("get_models_by_provider", { providerName });
    } catch (e) {
      console.error("Failed to load models:", e);
      return [];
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

  async function addCustomProvider(params: {
    providerName: string;
    baseUrl: string;
    apiType: string;
    apiKey: string | null;
  }) {
    try {
      await invoke("add_custom_provider", params);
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

  function getProviderByName(name: string) {
    return providers.value.find((p) => p.provider_name === name) ?? null;
  }

  return {
    providers,
    presetProviders,
    customProviders,
    loadProviders,
    getModelsByProvider,
    saveApiKey,
    addCustomProvider,
    deleteProvider,
    getProviderByName,
  };
});
