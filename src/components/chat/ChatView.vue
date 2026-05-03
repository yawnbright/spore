<script setup lang="ts">
import { ref, onMounted, onUnmounted, nextTick, watch } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import ChatHeader from "./ChatHeader.vue";
import MessageBubble from "./MessageBubble.vue";
import MessageInput from "./MessageInput.vue";
import type { Message, ChatStreamPayload, ChatStreamEndPayload } from "../../types";

const props = defineProps<{
  sessionId: string;
}>();

const emit = defineEmits<{
  openPersonalPage: [agentId: string | null];
}>();

const messages = ref<Message[]>([]);
const streamingContent = ref("");
const isStreaming = ref(false);
const messagesContainer = ref<HTMLElement | null>(null);

let unlistenStream: (() => void) | null = null;
let unlistenStreamEnd: (() => void) | null = null;

async function loadMessages() {
  try {
    messages.value = await invoke("get_messages", { sessionId: props.sessionId });
    scrollToBottom();
  } catch (e) {
    console.error("Failed to load messages:", e);
  }
}

function scrollToBottom() {
  nextTick(() => {
    if (messagesContainer.value) {
      messagesContainer.value.scrollTop = messagesContainer.value.scrollHeight;
    }
  });
}

async function handleSend(content: string) {
  if (!content.trim() || isStreaming.value) return;

  try {
    // Save user message
    const userMsg: Message = await invoke("send_message", {
      sessionId: props.sessionId,
      role: "user",
      content,
    });
    messages.value.push(userMsg);
    scrollToBottom();

    // Start streaming
    isStreaming.value = true;
    streamingContent.value = "";

    await invoke("stream_chat", { sessionId: props.sessionId, content });
  } catch (e) {
    console.error("Failed to send message:", e);
    isStreaming.value = false;
  }
}

async function setupListeners() {
  unlistenStream = await listen<ChatStreamPayload>("chat-stream", (event) => {
    if (event.payload.session_id === props.sessionId) {
      streamingContent.value += event.payload.delta;
      scrollToBottom();
    }
  });

  unlistenStreamEnd = await listen<ChatStreamEndPayload>("chat-stream-end", (event) => {
    if (event.payload.session_id === props.sessionId) {
      const assistantMsg: Message = {
        id: event.payload.message_id,
        session_id: props.sessionId,
        role: "assistant",
        content: event.payload.content,
        created_at: new Date().toISOString(),
      };
      messages.value.push(assistantMsg);
      streamingContent.value = "";
      isStreaming.value = false;
      scrollToBottom();
    }
  });
}

watch(() => props.sessionId, () => {
  loadMessages();
});

onMounted(() => {
  loadMessages();
  setupListeners();
});

onUnmounted(() => {
  unlistenStream?.();
  unlistenStreamEnd?.();
});
</script>

<template>
  <div class="flex flex-col h-full bg-white">
    <ChatHeader :session-id="sessionId" @open-personal-page="(id) => emit('openPersonalPage', id)" />

    <div ref="messagesContainer" class="flex-1 overflow-y-auto px-4 py-4 space-y-4">
      <MessageBubble
        v-for="msg in messages"
        :key="msg.id"
        :message="msg"
      />
      <MessageBubble
        v-if="isStreaming && streamingContent"
        :message="{
          id: 'streaming',
          session_id: sessionId,
          role: 'assistant',
          content: streamingContent,
          created_at: new Date().toISOString(),
        }"
        :streaming="true"
      />
      <div v-if="messages.length === 0 && !isStreaming" class="flex items-center justify-center h-full text-gray-400">
        <p>发送消息开始对话</p>
      </div>
    </div>

    <MessageInput :disabled="isStreaming" @send="handleSend" />
  </div>
</template>
