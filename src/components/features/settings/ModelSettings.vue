<script setup lang="ts">
import { ref, onMounted } from "vue";
import { useProviderStore } from "@/stores";
import { maskApiKey } from "@/lib/formatters";
import { KeyIcon, BotIcon, Trash2Icon } from "lucide-vue-next";

const providerStore = useProviderStore();

const editingProvider = ref<string | null>(null);
const apiKeyInput = ref("");

onMounted(() => providerStore.loadProviders());

function startEditApiKey(providerId: string, currentKey: string | null) {
  editingProvider.value = providerId;
  apiKeyInput.value = currentKey || "";
}

async function saveApiKeyForProvider(providerId: string) {
  await providerStore.saveApiKey(providerId, apiKeyInput.value);
  editingProvider.value = null;
  apiKeyInput.value = "";
}

async function handleDeleteProvider(providerId: string, isPreset: boolean) {
  if (isPreset) {
    alert("预设 Provider 不能删除");
    return;
  }
  if (!confirm("确定删除这个 Provider 吗？")) return;
  await providerStore.deleteProvider(providerId);
}
</script>

<template>
  <div class="space-y-3">
    <div
      v-for="provider in providerStore.providers"
      :key="provider.id"
      class="rounded-2xl bg-card p-4"
    >
      <div class="flex items-center justify-between">
        <div class="flex items-center gap-3">
          <div class="flex size-10 items-center justify-center rounded-xl bg-primary/10 text-primary">
            <BotIcon class="size-5" />
          </div>
          <div>
            <h3 class="font-medium text-foreground">{{ provider.provider_name }}</h3>
            <p class="text-xs text-muted-foreground">{{ provider.api_type }}</p>
          </div>
        </div>
        <button
          v-if="!provider.is_preset"
          class="flex size-8 items-center justify-center rounded-lg text-muted-foreground transition-colors hover:bg-destructive/10 hover:text-destructive"
          @click="handleDeleteProvider(provider.id, provider.is_preset)"
        >
          <Trash2Icon class="size-4" />
        </button>
      </div>

      <div class="mt-4 border-t border-border pt-4">
        <div class="flex items-center justify-between">
          <div class="flex items-center gap-2">
            <KeyIcon class="size-4 text-muted-foreground" />
            <span class="text-sm text-muted-foreground">API Key</span>
          </div>
          <button
            v-if="editingProvider !== provider.id"
            class="text-sm text-primary"
            @click="startEditApiKey(provider.id, provider.api_key)"
          >
            {{ provider.api_key ? "修改" : "设置" }}
          </button>
        </div>

        <div v-if="editingProvider === provider.id" class="mt-2">
          <input
            v-model="apiKeyInput"
            type="password"
            placeholder="输入 API Key"
            class="w-full rounded-xl border border-border bg-background px-3 py-2 text-sm text-foreground outline-none"
          />
          <div class="mt-2 flex gap-2">
            <button
              class="flex-1 rounded-lg bg-primary py-2 text-sm font-medium text-primary-foreground"
              @click="saveApiKeyForProvider(provider.id)"
            >
              保存
            </button>
            <button
              class="flex-1 rounded-lg border border-border py-2 text-sm font-medium text-foreground"
              @click="editingProvider = null"
            >
              取消
            </button>
          </div>
        </div>
        <p v-else class="mt-1 font-mono text-sm text-foreground">
          {{ maskApiKey(provider.api_key) }}
        </p>
      </div>
    </div>
  </div>
</template>
