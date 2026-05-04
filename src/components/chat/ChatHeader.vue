<script setup lang="ts">
import { ref, onMounted } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { MonitorIcon, MoreHorizontalIcon } from "lucide-vue-next";
import type { Session } from "@/types";

const props = defineProps<{
  sessionId: string;
}>();

const emit = defineEmits<{
  openPersonalPage: [agentId: string | null];
}>();

const session = ref<Session | null>(null);

async function loadSession() {
  try {
    session.value = await invoke("get_session", { id: props.sessionId });
  } catch (e) {
    console.error("Failed to load session:", e);
  }
}

onMounted(loadSession);
</script>

<template>
  <header class="flex items-center justify-between border-b border-border/50 bg-card px-6 py-3.5">
    <!-- Title -->
    <div class="flex items-center gap-3 min-w-0">
      <div class="flex size-8 shrink-0 items-center justify-center rounded-full bg-primary/10 text-primary">
        <span class="text-sm font-medium">
          {{ session?.title?.charAt(0) || "?" }}
        </span>
      </div>
      <h2 class="truncate text-base font-semibold text-foreground">
        {{ session?.title || "未命名的会话" }}
      </h2>
    </div>
    
    <!-- Actions -->
    <div class="flex items-center gap-1">
      <button
        class="flex size-9 items-center justify-center rounded-xl text-muted-foreground transition-colors hover:bg-muted hover:text-foreground"
        title="个性化展示页"
        @click="emit('openPersonalPage', session?.agent_id ?? null)"
      >
        <MonitorIcon class="size-5" />
      </button>
      <button
        class="flex size-9 items-center justify-center rounded-xl text-muted-foreground transition-colors hover:bg-muted hover:text-foreground"
        title="更多选项"
      >
        <MoreHorizontalIcon class="size-5" />
      </button>
    </div>
  </header>
</template>
