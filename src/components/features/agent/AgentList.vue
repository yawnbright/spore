<script setup lang="ts">
import { onMounted, ref } from "vue";
import { open } from "@tauri-apps/plugin-dialog";
import { PlusIcon, Loader2Icon, FolderOpenIcon, GithubIcon, ChevronDownIcon } from "lucide-vue-next";
import { cn } from "@/lib/utils";
import { useAgentStore } from "@/stores";
import { useToast } from "@/composables/useToast";
import AgentItem from "./AgentItem.vue";
import RemoteImportDialog from "./RemoteImportDialog.vue";

defineProps<{
  currentAgentId: string | null;
}>();

const emit = defineEmits<{
  select: [id: string];
}>();

const agentStore = useAgentStore();
const { addToast } = useToast();
const importing = ref(false);
const showMenu = ref(false);
const showRemoteImportDialog = ref(false);

async function handleImportLocal() {
  if (importing.value) return;

  try {
    const selected = await open({
      directory: true,
      multiple: false,
      title: "选择 Agent 目录",
    });

    if (!selected) return;

    importing.value = true;
    showMenu.value = false;
    await agentStore.importAgent(selected);
  } finally {
    importing.value = false;
  }
}

async function handleCreateAgent() {
  showMenu.value = false;
  const agent = await agentStore.createAgent();
  if (agent) {
    emit("select", agent.id);
  }
}

async function handleRemoteImport(url: string) {
  if (importing.value) return;

  try {
    importing.value = true;
    await agentStore.importAgentFromRemote(url);
    showRemoteImportDialog.value = false;
  } catch (e) {
    console.error("Failed to import from remote:", e);
    addToast({ type: "error", message: `导入失败: ${e}` });
  } finally {
    importing.value = false;
  }
}

onMounted(() => agentStore.loadAgents());
</script>

<template>
  <div class="space-y-1 py-2">
    <div class="relative mb-2">
      <button
        :class="
          cn(
            'flex w-full items-center justify-center gap-2 rounded-xl border border-dashed border-border px-3 py-3 text-sm text-muted-foreground transition-all duration-200',
            'hover:border-primary/40 hover:bg-primary/5 hover:text-primary',
            importing && 'cursor-not-allowed opacity-50'
          )
        "
        :disabled="importing"
        @click="showMenu = !showMenu"
      >
        <Loader2Icon v-if="importing" class="size-4 animate-spin" />
        <PlusIcon v-else class="size-4" />
        <span>{{ importing ? "导入中..." : "导入 Agent" }}</span>
        <ChevronDownIcon
          :class="cn('size-4 transition-transform', showMenu && 'rotate-180')"
        />
      </button>
      
      <!-- Dropdown menu -->
      <Transition
        enter-active-class="transition ease-out duration-100"
        enter-from-class="transform opacity-0 scale-95"
        enter-to-class="transform opacity-100 scale-100"
        leave-active-class="transition ease-in duration-75"
        leave-from-class="transform opacity-100 scale-100"
        leave-to-class="transform opacity-0 scale-95"
      >
        <div
          v-if="showMenu"
          class="absolute left-0 right-0 top-full z-50 mt-1 rounded-xl border border-border bg-card py-1 shadow-lg"
        >
          <button
            class="flex w-full items-center gap-3 px-4 py-2.5 text-sm text-foreground transition-colors hover:bg-muted"
            @click="handleCreateAgent"
          >
            <PlusIcon class="size-4 text-muted-foreground" />
            创建新 Agent
          </button>
          <button
            class="flex w-full items-center gap-3 px-4 py-2.5 text-sm text-foreground transition-colors hover:bg-muted"
            @click="handleImportLocal"
          >
            <FolderOpenIcon class="size-4 text-muted-foreground" />
            从本地导入
          </button>
          <button
            class="flex w-full items-center gap-3 px-4 py-2.5 text-sm text-foreground transition-colors hover:bg-muted"
            @click="showRemoteImportDialog = true; showMenu = false"
          >
            <GithubIcon class="size-4 text-muted-foreground" />
            从 GitHub 导入
          </button>
        </div>
      </Transition>
    </div>

    <!-- Overlay to close menu -->
    <div
      v-if="showMenu"
      class="fixed inset-0 z-40"
      @click="showMenu = false"
    />

    <div class="space-y-0.5">
      <AgentItem
        v-for="agent in agentStore.agents"
        :key="agent.id"
        :agent="agent"
        :active="agent.id === currentAgentId"
        @select="emit('select', agent.id)"
      />
    </div>

    <div
      v-if="agentStore.agents.length === 0"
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

    <RemoteImportDialog
      :open="showRemoteImportDialog"
      :importing="importing"
      @close="showRemoteImportDialog = false"
      @import="handleRemoteImport"
    />
  </div>
</template>
