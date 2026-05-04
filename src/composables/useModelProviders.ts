import { ref, readonly, type Ref } from "vue";
import { invoke } from "@tauri-apps/api/core";
import type { ModelProvider } from "@/types";

interface UseModelProvidersReturn {
  providers: Readonly<Ref<readonly ModelProvider[]>>;
  loadProviders: () => Promise<void>;
  saveApiKey: (providerId: string, apiKey: string) => Promise<void>;
  addCustomProvider: (params: {
    providerName: string;
    baseUrl: string;
    apiType: string;
    apiKey: string | null;
  }) => Promise<void>;
  deleteProvider: (id: string) => Promise<void>;
}

export function useModelProviders(): UseModelProvidersReturn {
  const providers = ref<ModelProvider[]>([]);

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

  return {
    providers: readonly(providers),
    loadProviders,
    saveApiKey,
    addCustomProvider,
    deleteProvider,
  };
}
