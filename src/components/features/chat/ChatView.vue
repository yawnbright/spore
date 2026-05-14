<script setup lang="ts">
import { watch, onUnmounted, nextTick } from "vue";
import { useStickToBottom } from "vue-stick-to-bottom";
import { useChatStore, useSessionStore } from "@/stores";
import ChatHeader from "./ChatHeader.vue";
import MessageBubble from "./MessageBubble.vue";
import MessageInput from "./MessageInput.vue";
import ToolActivityItem from "./ToolActivityItem.vue";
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
const { scrollRef, contentRef, scrollToBottom } = useStickToBottom({ initial: "instant" });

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
  () => chatStore.streamingContent,
  () => {
    nextTick(() => scrollToBottom());
  }
);

onUnmounted(() => {
  chatStore.cleanupListeners();
});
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
        <ConversationEmptyState v-if="!chatStore.hasMessages && !chatStore.isStreaming" />

        <MessageBubble v-for="msg in chatStore.messages" :key="msg.id" :message="msg" />

        <template v-if="chatStore.isStreaming && chatStore.toolActivities.length > 0">
          <ToolActivityItem
            v-for="(activity, index) in chatStore.toolActivities"
            :key="index"
            :activity="activity"
          />
        </template>

        <MessageBubble
          v-if="chatStore.isStreaming && chatStore.streamingContent"
          :message="{
            id: 'streaming',
            session_id: sessionId,
            role: 'assistant',
            content: chatStore.streamingContent,
            attachments: [],
            created_at: new Date().toISOString(),
          }"
          :streaming="true"
        />

        <MessageBubble
          v-else-if="chatStore.isStreaming && !chatStore.streamingContent"
          :message="{
            id: 'streaming-placeholder',
            session_id: sessionId,
            role: 'assistant',
            content: '',
            attachments: [],
            created_at: new Date().toISOString(),
          }"
          :streaming="true"
        />
      </div>
    </div>

    <MessageInput :disabled="chatStore.isStreaming" @send="chatStore.sendMessage" />
  </div>
</template>
