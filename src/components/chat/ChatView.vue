<script setup lang="ts">
import { watch } from "vue";
import { StickToBottom } from "vue-stick-to-bottom";
import { useChat } from "@/composables/useChat";
import ChatHeader from "./ChatHeader.vue";
import MessageBubble from "./MessageBubble.vue";
import MessageInput from "./MessageInput.vue";
import ToolActivityItem from "./ToolActivityItem.vue";
import ConversationEmptyState from "./ConversationEmptyState.vue";
import ConversationScrollButton from "./ConversationScrollButton.vue";

const props = defineProps<{
  sessionId: string;
}>();

const emit = defineEmits<{
  openPersonalPage: [agentId: string | null];
}>();

const {
  messages,
  streamingContent,
  chatStatus,
  toolActivities,
  sendMessage,
  setSessionId,
} = useChat();

watch(
  () => props.sessionId,
  (id) => {
    if (id) setSessionId(id);
  },
  { immediate: true }
);
</script>

<template>
  <div class="flex h-full flex-col bg-background">
    <!-- Header -->
    <ChatHeader
      :session-id="sessionId"
      @open-personal-page="(id) => emit('openPersonalPage', id)"
    />

    <!-- Messages area -->
    <StickToBottom class="relative flex-1 overflow-y-hidden">
      <div class="flex flex-col gap-6 p-6">
        <!-- Empty state -->
        <ConversationEmptyState
          v-if="messages.length === 0 && chatStatus !== 'streaming'"
        />
        
        <!-- Message list -->
        <MessageBubble
          v-for="msg in messages"
          :key="msg.id"
          :message="msg"
        />
        
        <!-- Tool activities -->
        <template v-if="chatStatus === 'streaming' && toolActivities.length > 0">
          <ToolActivityItem
            v-for="(activity, index) in toolActivities"
            :key="index"
            :activity="activity"
          />
        </template>

        <!-- Streaming message -->
        <MessageBubble
          v-if="chatStatus === 'streaming' && streamingContent"
          :message="{
            id: 'streaming',
            session_id: sessionId,
            role: 'assistant',
            content: streamingContent,
            attachments: [],
            created_at: new Date().toISOString(),
          }"
          :streaming="true"
        />
        
        <!-- Streaming placeholder -->
        <MessageBubble
          v-else-if="chatStatus === 'streaming' && !streamingContent"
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
      
      <!-- Scroll to bottom button -->
      <ConversationScrollButton />
    </StickToBottom>

    <!-- Input area -->
    <MessageInput
      :disabled="chatStatus === 'streaming'"
      @send="sendMessage"
    />
  </div>
</template>
