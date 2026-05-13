<script setup lang="ts">
import { computed, ref, onMounted } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { ChevronLeftIcon, ExternalLinkIcon, RefreshCwIcon } from "lucide-vue-next";
import type { Agent } from "@/types";

const props = defineProps<{
  agentId: string;
}>();

const emit = defineEmits<{
  back: [];
}>();

const agent = ref<Agent | null>(null);
const iframeRef = ref<HTMLIFrameElement | null>(null);
const isLoading = ref(true);
const hasError = ref(false);

const pageUrl = computed(() => {
  if (!props.agentId) return "";
  return `agent://localhost/${props.agentId}/pages/index.html`;
});

async function loadAgent() {
  try {
    agent.value = await invoke("get_agent", { id: props.agentId });
  } catch (e) {
    console.error("Failed to load agent:", e);
  }
}

function handleLoad() {
  isLoading.value = false;
  hasError.value = false;
}

function handleError() {
  isLoading.value = false;
  hasError.value = true;
}

function handleRefresh() {
  isLoading.value = true;
  hasError.value = false;
  if (iframeRef.value) {
    iframeRef.value.src = pageUrl.value;
  }
}

function openInBrowser() {
  window.open(pageUrl.value, "_blank");
}

onMounted(() => {
  loadAgent();
});
</script>

<template>
  <div class="flex h-full flex-col bg-background">
    <header class="flex items-center gap-3 border-b border-border bg-card px-6 py-3.5 pt-safe">
      <button
        class="flex size-9 items-center justify-center rounded-xl text-muted-foreground transition-colors hover:bg-muted hover:text-foreground"
        @click="emit('back')"
      >
        <ChevronLeftIcon class="size-5" />
      </button>
      <div class="flex min-w-0 flex-1 items-center gap-3">
        <div class="min-w-0">
          <h1 class="truncate text-base font-semibold text-foreground">
            {{ agent?.nickname || agent?.name || "个性化页面" }}
          </h1>
          <p class="truncate text-xs text-muted-foreground">自定义展示页</p>
        </div>
      </div>
      <div class="flex items-center gap-1">
        <button
          class="flex size-9 items-center justify-center rounded-xl text-muted-foreground transition-colors hover:bg-muted hover:text-foreground"
          title="刷新"
          @click="handleRefresh"
        >
          <RefreshCwIcon class="size-4" />
        </button>
        <button
          class="flex size-9 items-center justify-center rounded-xl text-muted-foreground transition-colors hover:bg-muted hover:text-foreground"
          title="在浏览器中打开"
          @click="openInBrowser"
        >
          <ExternalLinkIcon class="size-4" />
        </button>
      </div>
    </header>

    <div class="flex-1 overflow-hidden">
      <!-- Loading state -->
      <div
        v-if="isLoading"
        class="flex h-full flex-col items-center justify-center gap-3 text-muted-foreground"
      >
        <div class="size-8 animate-spin rounded-full border-2 border-primary border-t-transparent" />
        <p class="text-sm">加载中...</p>
      </div>

      <!-- Error state -->
      <div
        v-else-if="hasError"
        class="flex h-full flex-col items-center justify-center gap-3 text-muted-foreground"
      >
        <div class="text-center">
          <p class="text-sm font-medium text-foreground">页面加载失败</p>
          <p class="mt-1 text-xs">请确保 Agent 工作区中存在 pages/index.html</p>
        </div>
        <button
          class="mt-2 rounded-lg bg-primary px-4 py-2 text-sm text-primary-foreground transition-colors hover:bg-primary/90"
          @click="handleRefresh"
        >
          重试
        </button>
      </div>

      <!-- iframe -->
      <iframe
        v-show="!isLoading && !hasError"
        ref="iframeRef"
        :src="pageUrl"
        class="size-full border-0"
        @load="handleLoad"
        @error="handleError"
      />
    </div>
  </div>
</template>
