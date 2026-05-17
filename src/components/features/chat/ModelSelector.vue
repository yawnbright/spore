<script setup lang="ts">
import { ref, computed, onMounted } from "vue";
import { SettingsIcon, CheckIcon, ChevronDownIcon, BotIcon } from "lucide-vue-next";
import { useProviderStore, useSessionStore, useAgentStore } from "@/stores";
import { cn } from "@/lib/utils";
import type { PresetModel } from "@/types";

const emit = defineEmits<{
  openSettings: [];
}>();

const providerStore = useProviderStore();
const sessionStore = useSessionStore();
const agentStore = useAgentStore();

const isOpen = ref(false);
const modelsByProvider = ref<Record<string, PresetModel[]>>({});

const currentSession = computed(() => sessionStore.currentSession);
const currentAgent = computed(() => {
  const agentId = currentSession.value?.agent_id;
  if (!agentId) return null;
  return agentStore.agents.find((a) => a.id === agentId) ?? null;
});

const currentProvider = computed(() => currentSession.value?.model_provider ?? currentAgent.value?.model_provider ?? null);
const currentModel = computed(() => currentSession.value?.model_name ?? currentAgent.value?.model_name ?? null);

const displayText = computed(() => {
  if (currentModel.value) return currentModel.value;
  return "选择模型";
});

async function loadModels() {
  await providerStore.loadProviders();
  const result: Record<string, PresetModel[]> = {};
  for (const provider of providerStore.providers) {
    const models = await providerStore.getModelsByProvider(provider.provider_name);
    if (models.length > 0) {
      result[provider.provider_name] = models;
    }
  }
  modelsByProvider.value = result;
}

async function selectModel(providerName: string, modelName: string) {
  const session = currentSession.value;
  if (!session) return;

  // Update session model
  await sessionStore.updateSessionModel(session.id, providerName, modelName);
  isOpen.value = false;
}

function openModelSettings() {
  isOpen.value = false;
  emit("openSettings");
}

onMounted(() => {
  loadModels();
});
</script>

<template>
  <div class="relative">
    <button
      class="flex items-center gap-1.5 rounded-lg px-2.5 py-1.5 text-xs text-muted-foreground transition-colors hover:bg-muted hover:text-foreground"
      @click="isOpen = !isOpen"
    >
      <BotIcon class="size-3.5" />
      <span class="max-w-[120px] truncate">{{ displayText }}</span>
      <ChevronDownIcon
        :class="cn('size-3 transition-transform', isOpen && 'rotate-180')"
      />
    </button>

    <!-- Dropdown -->
    <Transition
      enter-active-class="transition ease-out duration-100"
      enter-from-class="opacity-0 scale-95"
      enter-to-class="opacity-100 scale-100"
      leave-active-class="transition ease-in duration-75"
      leave-from-class="opacity-100 scale-100"
      leave-to-class="opacity-0 scale-95"
    >
      <div
        v-if="isOpen"
        class="absolute bottom-full left-0 z-50 mb-2 w-72 overflow-hidden rounded-xl border border-border bg-card shadow-lg"
      >
        <div class="max-h-[300px] overflow-y-auto p-2">
          <!-- Provider groups -->
          <div
            v-for="(models, providerName) in modelsByProvider"
            :key="providerName"
            class="mb-2 last:mb-0"
          >
            <div class="px-2 py-1.5 text-xs font-medium text-muted-foreground">
              {{ providerName }}
            </div>
            <div class="space-y-0.5">
              <button
                v-for="model in models"
                :key="model.id"
                :class="
                  cn(
                    'flex w-full items-center justify-between rounded-lg px-2 py-2 text-sm transition-colors hover:bg-muted',
                    currentProvider === providerName && currentModel === model.model_name
                      ? 'text-primary'
                      : 'text-foreground'
                  )
                "
                @click="selectModel(providerName, model.model_name)"
              >
                <span class="truncate">{{ model.model_name }}</span>
                <CheckIcon
                  v-if="currentProvider === providerName && currentModel === model.model_name"
                  class="size-4 shrink-0 text-primary"
                />
              </button>
            </div>
          </div>

          <!-- Empty state -->
          <div
            v-if="Object.keys(modelsByProvider).length === 0"
            class="px-2 py-4 text-center text-sm text-muted-foreground"
          >
            暂无可用模型
          </div>
        </div>

        <!-- Settings button -->
        <div class="border-t border-border p-2">
          <button
            class="flex w-full items-center gap-2 rounded-lg px-2 py-2 text-sm text-muted-foreground transition-colors hover:bg-muted hover:text-foreground"
            @click="openModelSettings"
          >
            <SettingsIcon class="size-4" />
            <span>模型配置</span>
          </button>
        </div>
      </div>
    </Transition>

    <!-- Backdrop -->
    <div
      v-if="isOpen"
      class="fixed inset-0 z-40"
      @click="isOpen = false"
    />
  </div>
</template>
