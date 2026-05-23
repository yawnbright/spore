<script setup lang="ts">
import { ref, onMounted } from "vue";
import { useMobileNavigation } from "@/composables/useMobileNavigation";
import { useSessionStore, useAgentStore } from "@/stores";
import { useToast } from "@/composables/useToast";
import { getInitials } from "@/lib/formatters";
import { MenuIcon, MessageSquareIcon, BotIcon, PlusIcon, Loader2Icon, GithubIcon } from "lucide-vue-next";
import { cn } from "@/lib/utils";
import SessionItem from "@/components/features/session/SessionItem.vue";
import RemoteImportDialog from "@/components/features/agent/RemoteImportDialog.vue";

const { openDrawer, navigateToChat, navigateToAgent } = useMobileNavigation();
const sessionStore = useSessionStore();
const agentStore = useAgentStore();
const { addToast } = useToast();

const activeTab = ref<"sessions" | "agents">("sessions");
const showMenu = ref(false);
const isCreating = ref(false);
const showRemoteImportDialog = ref(false);
const importing = ref(false);

onMounted(() => {
  sessionStore.loadSessions();
  agentStore.loadAgents();
});

async function handleCreateAgent() {
  if (isCreating.value) return;
  
  isCreating.value = true;
  showMenu.value = false;
  
  try {
    const agent = await agentStore.createAgent();
    if (agent) {
      navigateToAgent(agent.id);
    }
  } finally {
    isCreating.value = false;
  }
}

async function handleRemoteImport(url: string) {
  if (importing.value) return;

  try {
    importing.value = true;

    await agentStore.importAgentFromRemote(url);

    importing.value = false;
    showRemoteImportDialog.value = false;
    showMenu.value = false;
    // addToast({ type: "success", message: "Agent 导入成功" });
  } catch (e) {
    console.error("Failed to import from remote:", e);
    addToast({ type: "error", message: `导入失败: ${e}` });
    importing.value = false;
  }
}

async function handleDeleteSession(id: string) {
  await sessionStore.deleteSession(id);
}
</script>

<template>
  <div class="flex h-full flex-col bg-background">
    <header class="flex items-center justify-between border-b border-border bg-card px-4 py-3 pt-safe">
      <button
        class="flex size-10 items-center justify-center rounded-xl text-muted-foreground transition-colors hover:bg-muted"
        @click="openDrawer"
      >
        <MenuIcon class="size-5" />
      </button>
      <h1 class="text-lg font-semibold text-foreground">Spore</h1>
      <div class="relative">
        <button
          class="flex size-10 items-center justify-center rounded-xl text-muted-foreground transition-colors hover:bg-muted"
          :disabled="isCreating"
          @click="showMenu = !showMenu"
        >
          <Loader2Icon v-if="isCreating" class="size-5 animate-spin" />
          <PlusIcon v-else class="size-5" />
        </button>
        
        <!-- Popup menu -->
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
            class="absolute right-0 top-12 z-50 w-48 rounded-xl border border-border bg-card py-1 shadow-lg"
          >
            <button
              class="flex w-full items-center gap-3 px-4 py-3 text-sm text-foreground transition-colors hover:bg-muted"
              @click="handleCreateAgent"
            >
              <BotIcon class="size-4 text-muted-foreground" />
              创建 Agent
            </button>
            <button
              class="flex w-full items-center gap-3 px-4 py-3 text-sm text-foreground transition-colors hover:bg-muted"
              @click="showRemoteImportDialog = true; showMenu = false"
            >
              <GithubIcon class="size-4 text-muted-foreground" />
              从 GitHub 导入
            </button>
          </div>
        </Transition>
      </div>
    </header>

    <!-- Overlay to close menu -->
    <div
      v-if="showMenu"
      class="fixed inset-0 z-40"
      @click="showMenu = false"
    />

    <div class="mx-4 mt-3 flex rounded-xl bg-muted p-1">
      <button
        :class="
          cn(
            'flex flex-1 items-center justify-center gap-2 rounded-lg py-2 text-sm font-medium transition-all',
            activeTab === 'sessions'
              ? 'bg-background text-foreground shadow-sm'
              : 'text-muted-foreground'
          )
        "
        @click="activeTab = 'sessions'"
      >
        <MessageSquareIcon class="size-4" />
        会话
      </button>
      <button
        :class="
          cn(
            'flex flex-1 items-center justify-center gap-2 rounded-lg py-2 text-sm font-medium transition-all',
            activeTab === 'agents'
              ? 'bg-background text-foreground shadow-sm'
              : 'text-muted-foreground'
          )
        "
        @click="activeTab = 'agents'"
      >
        <BotIcon class="size-4" />
        Agents
      </button>
    </div>

    <div class="flex-1 overflow-y-auto px-4 py-3">
      <div v-if="activeTab === 'sessions'" class="space-y-1">
        <SessionItem
          v-for="session in sessionStore.sortedSessions"
          :key="session.id"
          :session="session"
          @select="navigateToChat(session.id)"
          @delete="handleDeleteSession"
        />

        <div
          v-if="sessionStore.sessions.length === 0"
          class="flex flex-col items-center justify-center gap-3 py-12 text-center"
        >
          <div class="flex size-16 items-center justify-center rounded-2xl bg-muted">
            <MessageSquareIcon class="size-8 text-muted-foreground/50" />
          </div>
          <div class="space-y-1">
            <p class="text-sm font-medium text-foreground">暂无会话</p>
            <p class="text-xs text-muted-foreground">点击右上角 + 开始新对话</p>
          </div>
        </div>
      </div>

      <div v-else class="space-y-2">
        <div
          v-for="agent in agentStore.agents"
          :key="agent.id"
          class="flex cursor-pointer items-center gap-3 rounded-xl bg-card p-3 transition-colors active:bg-muted"
          @click="navigateToAgent(agent.id)"
        >
          <div class="flex size-12 shrink-0 items-center justify-center overflow-hidden rounded-full bg-primary/10 text-primary">
            <img v-if="agent.avatar" :src="agent.avatar" class="size-full object-cover" alt="" />
            <span v-else class="text-sm font-medium">
              {{ getInitials(agent.nickname || agent.name) }}
            </span>
          </div>
          <div class="min-w-0 flex-1">
            <h3 class="truncate text-sm font-medium text-foreground">
              {{ agent.nickname || agent.name || "未命名" }}
            </h3>
            <p class="truncate text-xs text-muted-foreground">
              {{ agent.description || "暂无描述" }}
            </p>
          </div>
        </div>

        <div
          v-if="agentStore.agents.length === 0"
          class="flex flex-col items-center justify-center gap-3 py-12 text-center"
        >
          <div class="flex size-16 items-center justify-center rounded-2xl bg-muted">
            <BotIcon class="size-8 text-muted-foreground/50" />
          </div>
          <div class="space-y-1">
            <p class="text-sm font-medium text-foreground">暂无 Agent</p>
            <p class="text-xs text-muted-foreground">导入 Agent 开始使用</p>
          </div>
        </div>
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
