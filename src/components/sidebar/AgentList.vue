<script setup lang="ts">
import { onMounted, ref } from "vue";
import { open } from "@tauri-apps/plugin-dialog";
import { PlusIcon, Loader2Icon, FolderOpenIcon } from "lucide-vue-next";
import { cn } from "@/lib/utils";
import { useAgents } from "@/composables/useAgents";
import AgentItem from "./AgentItem.vue";

defineProps<{
  currentAgentId: string | null;
}>();

const emit = defineEmits<{
  select: [id: string];
}>();

const { agents, loadAgents, importAgent } = useAgents();
const importing = ref(false);

async function handleImport() {
  if (importing.value) return;

  try {
    const selected = await open({
      directory: true,
      multiple: false,
      title: "选择 Agent 目录",
    });

    if (!selected) return;

    importing.value = true;
    await importAgent(selected);
  } finally {
    importing.value = false;
  }
}

onMounted(loadAgents);

defineExpose({ loadAgents });
</script>

<template>
  <div class="space-y-1 py-2">
    <!-- Import button -->
    <button
      :class="
        cn(
          'mb-2 flex w-full items-center justify-center gap-2 rounded-xl border border-dashed border-border px-3 py-3 text-sm text-muted-foreground transition-all duration-200',
          'hover:border-primary/40 hover:bg-primary/5 hover:text-primary',
          importing && 'cursor-not-allowed opacity-50'
        )
      "
      :disabled="importing"
      @click="handleImport"
    >
      <Loader2Icon v-if="importing" class="size-4 animate-spin" />
      <PlusIcon v-else class="size-4" />
      <span>{{ importing ? "导入中..." : "导入 Agent" }}</span>
    </button>

    <!-- Agent list -->
    <div class="space-y-0.5">
      <AgentItem
        v-for="agent in agents"
        :key="agent.id"
        :agent="agent"
        :active="agent.id === currentAgentId"
        @select="emit('select', agent.id)"
      />
    </div>

    <!-- Empty state -->
    <div
      v-if="agents.length === 0"
      class="flex flex-col items-center justify-center gap-3 py-12 text-center"
    >
      <div class="flex size-12 items-center justify-center rounded-2xl bg-muted">
        <FolderOpenIcon class="size-6 text-muted-foreground/50" />
      </div>
      <div class="space-y-1">
        <p class="text-sm font-medium text-foreground">暂无 Agent</p>
        <p class="text-xs text-muted-foreground">点击上方导入 Agent 目录</p>
      </div>
    </div>
  </div>
</template>
