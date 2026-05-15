<script setup lang="ts">
import { watch, onUnmounted, nextTick, useTemplateRef } from "vue";
import { useStickToBottom } from "vue-stick-to-bottom";
import { useChatStore, useSessionStore } from "@/stores";
import ChatHeader from "./ChatHeader.vue";
import MessageBubble from "./MessageBubble.vue";
import MessageInput from "./MessageInput.vue";
import ConversationEmptyState from "./ConversationEmptyState.vue";

const props = defineProps<{
  sessionId: string;
}>();

const emit = defineEmits<{
  openPersonalPage: [agentId: string | null];
  openWorkspace: [agentId: string];
}>();

const chatStore = useChatStore();
const sessionStore = useSessionStore();
const messageInputRef = useTemplateRef<InstanceType<typeof MessageInput>>("messageInput");
const { scrollRef, contentRef, scrollToBottom } = useStickToBottom({
  initial: "instant",
});

watch(
  () => props.sessionId,
  (id) => {
    if (id) {
      chatStore.setSessionId(id);
      sessionStore.getSession(id).then((session) => {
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

onUnmounted(() => {
  chatStore.cleanupListeners();
});

async function handleRollback(messageId: string) {
  try {
    const content = await chatStore.rollbackToMessage(messageId);
    if (messageInputRef.value) {
      messageInputRef.value.setContent(content);
    }
  } catch (e) {
    console.error("Failed to rollback:", e);
  }
}
</script>

<template>
  <div class="flex h-full flex-col bg-background">
    <ChatHeader
      :session-id="sessionId"
      @open-personal-page="(id) => emit('openPersonalPage', id)"
      @open-workspace="(agentId) => emit('openWorkspace', agentId)"
    />

    <div ref="scrollRef" class="flex-1 overflow-y-auto">
      <div ref="contentRef" class="flex flex-col gap-6 p-6">
        <ConversationEmptyState
          v-if="!chatStore.hasMessages && !chatStore.isStreaming"
        />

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
            content: '',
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
      @send="chatStore.sendMessage"
    />
  </div>
</template>
