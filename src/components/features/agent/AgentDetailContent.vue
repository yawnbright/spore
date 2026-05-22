<script setup lang="ts">
import { ref, onMounted } from "vue";
import {
  MessageCircleIcon,
  FolderIcon,
  Trash2Icon,
} from "lucide-vue-next";
import { useAgentStore, useSessionStore } from "@/stores";
import type { Agent } from "@/types";

const props = defineProps<{
  agentId: string;
}>();

const emit = defineEmits<{
  startChat: [sessionId: string];
  openWorkspace: [agentId: string];
  deleted: [];
}>();

const agentStore = useAgentStore();
const sessionStore = useSessionStore();

const agent = ref<Agent | null>(null);
const editNickname = ref("");

onMounted(async () => {
  agent.value = await agentStore.getAgent(props.agentId);
  if (agent.value) {
    editNickname.value = agent.value.nickname || "";
  }
});

async function saveNickname() {
  if (!agent.value) return;
  await agentStore.updateAgent({
    id: props.agentId,
    nickname: editNickname.value,
    avatar: agent.value.avatar,
    modelProvider: agent.value.model_provider,
    modelName: agent.value.model_name,
  });
}

async function startChat() {
  const existingSession = sessionStore.getSessionByAgentId(props.agentId);
  if (existingSession) {
    emit("startChat", existingSession.id);
    return;
  }

  const title = editNickname.value || agent.value?.name || "未命名";
  const session = await sessionStore.createSession(props.agentId, title);
  if (session) {
    emit("startChat", session.id);
  }
}

function openWorkspace() {
  emit("openWorkspace", props.agentId);
}

async function handleDeleteAgent() {
  if (!agent.value) return;
  const name = agent.value.nickname || agent.value.name || "未命名";
  if (!confirm(`确定删除 Agent「${name}」？关联的会话也会被删除。`)) return;
  await agentStore.deleteAgent(props.agentId);
  emit("deleted");
}
</script>

<template>
  <div v-if="agent" class="space-y-4">
    <div class="flex items-center gap-4 rounded-2xl bg-card p-4">
      <div class="flex size-14 shrink-0 items-center justify-center overflow-hidden rounded-full bg-primary text-lg font-semibold text-primary-foreground">
        <img v-if="agent.avatar" :src="agent.avatar" class="size-full object-cover" alt="" />
        <span v-else>{{ (agent.nickname || agent.name || "").charAt(0) || "?" }}</span>
      </div>
      <div class="flex-1">
        <input
          v-model="editNickname"
          type="text"
          class="w-full border-b border-transparent bg-transparent text-base font-medium text-foreground outline-none transition-colors placeholder:text-muted-foreground focus:border-muted-foreground/30"
          placeholder="输入昵称"
          @blur="saveNickname"
        />
        <p class="mt-0.5 text-xs text-muted-foreground">{{ agent.name }}</p>
      </div>
    </div>

    <div v-if="agent.description" class="rounded-2xl bg-card p-4">
      <h3 class="mb-2 text-sm font-medium text-muted-foreground">描述</h3>
      <p class="text-sm text-foreground">{{ agent.description }}</p>
    </div>

    <div class="space-y-2">
      <button
        class="flex w-full items-center gap-3 rounded-xl bg-primary p-4 text-primary-foreground transition-colors active:bg-primary/90"
        @click="startChat"
      >
        <MessageCircleIcon class="size-5" />
        <span class="font-medium">开始对话</span>
      </button>

      <button
        class="flex w-full items-center gap-3 rounded-xl bg-card p-4 text-foreground transition-colors active:bg-muted"
        @click="openWorkspace"
      >
        <FolderIcon class="size-5 text-muted-foreground" />
        <span class="font-medium">工作空间</span>
      </button>

      <button
        class="flex w-full items-center gap-3 rounded-xl bg-card p-4 text-destructive transition-colors active:bg-destructive/10"
        @click="handleDeleteAgent"
      >
        <Trash2Icon class="size-5" />
        <span class="font-medium">删除 Agent</span>
      </button>
    </div>
  </div>

  <div v-else class="flex flex-col items-center justify-center py-12">
    <div class="size-8 animate-spin rounded-full border-2 border-primary border-t-transparent" />
    <p class="mt-4 text-sm text-muted-foreground">加载中...</p>
  </div>
</template>
