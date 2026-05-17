<script setup lang="ts">
import { ref, onMounted } from "vue";
import { Trash2Icon, MessageCircleIcon, ChevronLeftIcon, FolderIcon } from "lucide-vue-next";
import { cn } from "@/lib/utils";
import { useAgentStore } from "@/stores";
import type { Agent } from "@/types";

const props = defineProps<{
  agentId: string;
}>();

const emit = defineEmits<{
  startChat: [agentId: string];
  deleted: [];
  openWorkspace: [agentId: string];
  back: [];
}>();

const agentStore = useAgentStore();

const agent = ref<Agent | null>(null);
const editNickname = ref("");

async function loadAgent() {
  const a = await agentStore.getAgent(props.agentId);
  if (a) {
    agent.value = a;
    editNickname.value = a.nickname || "";
  }
}

async function saveNickname() {
  const a = agent.value;
  if (!a) return;
  await agentStore.updateAgent({
    id: a.id,
    nickname: editNickname.value || null,
    avatar: a.avatar,
    modelProvider: a.model_provider,
    modelName: a.model_name,
  });
  a.nickname = editNickname.value || null;
}

async function startChat() {
  const a = agent.value;
  if (!a) return;
  emit("startChat", a.id);
}

async function handleDeleteAgent() {
  const a = agent.value;
  if (!a) return;
  const name = a.nickname || a.name || "未命名";
  if (!confirm(`确定删除 Agent「${name}」？关联的会话也会被删除。`)) return;
  await agentStore.deleteAgent(a.id);
  emit("deleted");
}

onMounted(() => {
  loadAgent();
});
</script>

<template>
  <div class="flex h-full flex-col bg-background">
    <header class="flex items-center gap-3 border-b border-border bg-card px-6 py-3.5">
      <button
        class="flex size-9 items-center justify-center rounded-xl text-muted-foreground transition-colors hover:bg-muted hover:text-foreground"
        @click="emit('back')"
      >
        <ChevronLeftIcon class="size-5" />
      </button>
      <h1 class="text-base font-semibold text-foreground">Agent 详情</h1>
    </header>

    <div class="flex-1 overflow-y-auto px-6 py-8">
      <div v-if="agent" class="mx-auto max-w-md space-y-8">
        <div class="flex flex-col items-center text-center">
          <div
            :class="
              cn(
                'flex size-20 items-center justify-center rounded-2xl text-2xl font-semibold shadow-sm',
                'bg-primary text-primary-foreground'
              )
            "
          >
            <img v-if="agent.avatar" :src="agent.avatar" class="size-full rounded-2xl object-cover" alt="" />
            <span v-else>{{ (agent.nickname || agent.name || "未命名").charAt(0) }}</span>
          </div>
          <h2 class="mt-4 text-xl font-semibold text-foreground">
            {{ agent.nickname || agent.name || "未命名" }}
          </h2>
          <p v-if="agent.name && agent.nickname" class="text-sm text-muted-foreground">
            {{ agent.name }}
          </p>
          <p v-if="agent.description" class="mt-2 max-w-sm text-sm text-muted-foreground">
            {{ agent.description }}
          </p>
        </div>

        <div class="space-y-6 rounded-2xl border border-border bg-card p-6">
          <div class="space-y-2">
            <label class="text-sm font-medium text-foreground">昵称</label>
            <input
              v-model="editNickname"
              class="w-full rounded-xl border border-border bg-background px-4 py-2.5 text-sm transition-colors placeholder:text-muted-foreground focus:border-primary focus:outline-none focus:ring-2 focus:ring-primary/10"
              placeholder="自定义昵称"
              @blur="saveNickname"
            />
          </div>
        </div>

        <div class="space-y-3">
          <button
            class="flex w-full items-center justify-center gap-2 rounded-xl bg-primary py-3 text-sm font-medium text-primary-foreground shadow-sm transition-all duration-200 hover:bg-primary/90 hover:shadow"
            @click="startChat"
          >
            <MessageCircleIcon class="size-4" />
            开启对话
          </button>

          <button
            class="flex w-full items-center justify-center gap-2 rounded-xl border border-border bg-card py-3 text-sm font-medium text-foreground transition-colors hover:bg-muted"
            @click="emit('openWorkspace', agentId)"
          >
            <FolderIcon class="size-4" />
            打开工作区
          </button>

          <button
            class="flex w-full items-center justify-center gap-2 rounded-xl py-3 text-sm font-medium text-destructive transition-colors hover:bg-destructive/10"
            @click="handleDeleteAgent"
          >
            <Trash2Icon class="size-4" />
            删除 Agent
          </button>
        </div>
      </div>
    </div>
  </div>
</template>
