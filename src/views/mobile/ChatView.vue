<script setup lang="ts">
import { watch, onUnmounted, nextTick, computed, useTemplateRef } from "vue";
import { useRoute } from "vue-router";
import { useStickToBottom } from "vue-stick-to-bottom";
import { useChatStore, useSessionStore } from "@/stores";
import { useMobileNavigation } from "@/composables/useMobileNavigation";
import { useToast } from "@/composables/useToast";
import { ArrowLeftIcon, SparklesIcon, FolderIcon } from "lucide-vue-next";
import MessageBubble from "@/components/features/chat/MessageBubble.vue";
import MessageInput from "@/components/features/chat/MessageInput.vue";

const route = useRoute();
const chatStore = useChatStore();
const sessionStore = useSessionStore();
const { goBack, navigateToWorkspace, navigateToPersonalPage, navigateToSettings } = useMobileNavigation();
const { addToast } = useToast();
const messageInputRef = useTemplateRef<InstanceType<typeof MessageInput>>("messageInput");
const { scrollRef, contentRef, scrollToBottom } = useStickToBottom({ initial: "instant" });

const sessionId = route.params.sessionId as string;

const currentAgentId = computed(() => sessionStore.currentSession?.agent_id ?? null);

watch(
  () => route.params.sessionId,
  (id) => {
    if (id) {
      chatStore.setSessionId(id as string);
      sessionStore.getSession(id as string).then((session) => {
        if (session) sessionStore.setCurrentSession(session.id);
      });
    }
  },
  { immediate: true }
);

watch(
  () => chatStore.messages.length,
  () => {
    nextTick(() => scrollToBottom());
  }
);

watch(
  () => chatStore.streamingParts,
  () => {
    nextTick(() => scrollToBottom());
  },
  { deep: true }
);

onUnmounted(() => chatStore.cleanupListeners());

function openPersonalPage() {
  if (currentAgentId.value) {
    navigateToPersonalPage(currentAgentId.value);
  }
}

function openWorkspace() {
  if (currentAgentId.value) {
    navigateToWorkspace(currentAgentId.value);
  }
}

function openModelSettings() {
  navigateToSettings("models");
}

async function handleSend(content: string, files: File[]) {
  try {
    await chatStore.sendMessage(content, files);
  } catch (e) {
    addToast({ type: "error", message: `发送失败: ${e}` });
  }
}

async function handleRollback(messageId: string) {
  try {
    const content = await chatStore.rollbackToMessage(messageId);
    if (messageInputRef.value) {
      messageInputRef.value.setContent(content);
    }
  } catch (e) {
    console.error("Failed to rollback:", e);
    addToast({ type: "error", message: `回退失败: ${e}` });
  }
}
</script>

<template>
  <div class="flex h-full flex-col bg-background">
    <header class="flex items-center justify-between border-b border-border bg-card px-4 py-3 pt-safe">
      <div class="flex items-center gap-2">
        <button
          class="flex size-10 items-center justify-center rounded-xl text-muted-foreground transition-colors hover:bg-muted"
          @click="goBack"
        >
          <ArrowLeftIcon class="size-5" />
        </button>
        <h1 class="max-w-[160px] truncate text-base font-semibold text-foreground">
          {{ sessionStore.currentSession?.title || "聊天" }}
        </h1>
      </div>
      <div class="flex items-center gap-1">
        <button
          v-if="currentAgentId"
          class="flex size-10 items-center justify-center rounded-xl text-muted-foreground transition-colors hover:bg-muted"
          @click="openWorkspace"
        >
          <FolderIcon class="size-5" />
        </button>
        <button
          class="flex size-10 items-center justify-center rounded-xl text-muted-foreground transition-colors hover:bg-muted"
          @click="openPersonalPage"
        >
          <SparklesIcon class="size-5" />
        </button>
      </div>
    </header>

    <div ref="scrollRef" class="flex-1 overflow-y-auto">
      <div ref="contentRef" class="flex flex-col gap-4 p-4">
        <div
          v-if="!chatStore.hasMessages && !chatStore.isStreaming"
          class="flex flex-col items-center justify-center py-12 text-center"
        >
          <div class="flex size-16 items-center justify-center rounded-2xl bg-muted">
            <svg class="size-8 text-muted-foreground/50" fill="none" viewBox="0 0 24 24" stroke="currentColor">
              <path stroke-linecap="round" stroke-linejoin="round" stroke-width="1.5"
                d="M8 12h.01M12 12h.01M16 12h.01M21 12c0 4.418-4.03 8-9 8a9.863 9.863 0 01-4.255-.949L3 20l1.395-3.72C3.512 15.042 3 13.574 3 12c0-4.418 4.03-8 9-8s9 3.582 9 8z" />
            </svg>
          </div>
          <p class="mt-4 text-sm text-muted-foreground">开始发送消息</p>
        </div>

        <MessageBubble
          v-for="msg in chatStore.messages"
          :key="msg.id"
          :message="msg"
          @rollback="handleRollback"
        />

        <!-- Streaming message -->
        <MessageBubble
          v-if="chatStore.isStreaming"
          :message="{
            id: 'streaming',
            session_id: sessionId,
            role: 'assistant',
            parts: [],
            attachments: [],
            created_at: new Date().toISOString(),
          }"
          :streaming-parts="chatStore.streamingParts"
          :streaming="true"
        />
      </div>
    </div>

    <MessageInput
      ref="messageInput"
      :disabled="chatStore.isStreaming"
      @send="handleSend"
      @open-settings="openModelSettings"
    />
  </div>
</template>
