<script setup lang="ts">
import { ref, onMounted } from "vue";
import { useModelProviders } from "@/composables/useModelProviders";
import {
  Dialog,
  DialogContent,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";

defineProps<{
  show: boolean;
}>();

const emit = defineEmits<{
  close: [];
}>();

const { providers, loadProviders, saveApiKey, addCustomProvider, deleteProvider } =
  useModelProviders();

const newBaseUrl = ref("");
const newApiKey = ref("");
const newProviderName = ref("");
const newApiType = ref("openai");

async function handleAddProvider() {
  if (!newBaseUrl.value || !newProviderName.value) return;
  await addCustomProvider({
    baseUrl: newBaseUrl.value,
    apiType: newApiType.value,
    apiKey: newApiKey.value || null,
    providerName: newProviderName.value,
  });
  newBaseUrl.value = "";
  newApiKey.value = "";
  newProviderName.value = "";
}

async function handleDeleteProvider(id: string) {
  await deleteProvider(id);
}

onMounted(loadProviders);
</script>

<template>
  <Dialog :open="show" @update:open="(v: boolean) => { if (!v) emit('close') }">
    <DialogContent>
      <DialogHeader>
        <DialogTitle>模型配置</DialogTitle>
      </DialogHeader>
      <div class="max-h-96 space-y-4 overflow-y-auto">
        <!-- Existing providers -->
        <div
          v-for="p in providers"
          :key="p.id"
          class="space-y-2 rounded-lg bg-muted p-3"
        >
          <div class="flex items-center justify-between">
            <span class="text-sm font-medium text-foreground">{{
              p.provider_name
            }}</span>
            <button
              v-if="!p.is_preset"
              class="text-xs text-destructive hover:text-destructive/80"
              @click="handleDeleteProvider(p.id)"
            >
              删除
            </button>
          </div>
          <p class="text-xs text-muted-foreground">{{ p.base_url }}</p>
          <input
            :value="p.api_key || ''"
            type="password"
            class="w-full rounded border border-border bg-background px-2 py-1.5 text-xs transition-colors focus:border-primary focus:outline-none"
            placeholder="API Key"
            @blur="
              (e: Event) =>
                saveApiKey(p.id, (e.target as HTMLInputElement).value)
            "
          />
        </div>

        <!-- Add custom provider -->
        <div class="space-y-2 border-t border-border pt-4">
          <p class="text-sm font-medium text-foreground">
            添加自定义 Provider
          </p>
          <input
            v-model="newProviderName"
            class="w-full rounded-lg border border-border bg-background px-3 py-2 text-sm transition-colors placeholder:text-muted-foreground focus:border-primary focus:outline-none"
            placeholder="Provider 名称"
          />
          <input
            v-model="newBaseUrl"
            class="w-full rounded-lg border border-border bg-background px-3 py-2 text-sm transition-colors placeholder:text-muted-foreground focus:border-primary focus:outline-none"
            placeholder="Base URL"
          />
          <input
            v-model="newApiKey"
            type="password"
            class="w-full rounded-lg border border-border bg-background px-3 py-2 text-sm transition-colors placeholder:text-muted-foreground focus:border-primary focus:outline-none"
            placeholder="API Key"
          />
          <button
            class="w-full rounded-lg bg-primary py-2 text-sm text-primary-foreground transition-colors hover:bg-primary/90"
            @click="handleAddProvider"
          >
            添加
          </button>
        </div>
      </div>
    </DialogContent>
  </Dialog>
</template>
