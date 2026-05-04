<script setup lang="ts">
import { ref, onMounted } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { ArrowLeftIcon, ExternalLinkIcon } from "lucide-vue-next";
import type { Agent } from "@/types";

const props = defineProps<{
  agentId: string;
}>();

const emit = defineEmits<{
  back: [];
}>();

const agent = ref<Agent | null>(null);
const pageUrl = ref<string | null>(null);
const hasPages = ref(false);

async function loadAgent() {
  try {
    agent.value = await invoke("get_agent", { id: props.agentId });
    if (agent.value) {
      pageUrl.value = `agent://localhost/${props.agentId}/pages/index.html`;
      hasPages.value = true;
    }
  } catch (e) {
    console.error("Failed to load agent:", e);
  }
}

onMounted(loadAgent);
</script>

<template>
  <div class="flex h-full flex-col bg-background">
    <!-- Header -->
    <header class="flex items-center gap-3 border-b border-border bg-card px-6 py-3.5">
      <button
        class="flex size-9 items-center justify-center rounded-xl text-muted-foreground transition-colors hover:bg-muted hover:text-foreground"
        @click="emit('back')"
      >
        <ArrowLeftIcon class="size-5" />
      </button>
      <div class="flex min-w-0 flex-1 items-center gap-3">
        <div class="flex size-8 items-center justify-center rounded-lg bg-primary/10 text-primary">
          <span class="text-sm font-medium">
            {{ agent?.nickname?.charAt(0) || agent?.name?.charAt(0) || "?" }}
          </span>
        </div>
        <div class="min-w-0">
          <h1 class="truncate text-base font-semibold text-foreground">
            {{ agent?.nickname || agent?.name || "个性化展示" }}
          </h1>
        </div>
      </div>
      <a
        v-if="pageUrl"
        :href="pageUrl"
        target="_blank"
        class="flex size-9 items-center justify-center rounded-xl text-muted-foreground transition-colors hover:bg-muted hover:text-foreground"
        title="在新窗口打开"
      >
        <ExternalLinkIcon class="size-4" />
      </a>
    </header>

    <!-- Iframe container -->
    <div class="relative flex-1 bg-background">
      <iframe
        v-if="pageUrl && hasPages"
        :src="pageUrl"
        sandbox="allow-scripts"
        class="size-full border-0"
      />
      <div
        v-else
        class="flex size-full flex-col items-center justify-center gap-4 text-muted-foreground"
      >
        <div class="flex size-16 items-center justify-center rounded-2xl bg-muted">
          <ExternalLinkIcon class="size-8 text-muted-foreground/50" />
        </div>
        <div class="text-center">
          <p class="text-base font-medium text-foreground">暂无个性化展示页</p>
          <p class="mt-1 text-sm text-muted-foreground">
            该 Agent 尚未配置展示页面
          </p>
        </div>
      </div>
    </div>
  </div>
</template>
