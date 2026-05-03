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

async function handleSend(content: string, files: File[]) {
  if ((!content.trim() && files.length === 0) || isStreaming.value) return;

  try {
    // Save user message
    const userMsg: Message = await invoke("send_message", {
      sessionId: props.sessionId,
      role: "user",
      content,
    });
    messages.value.push(userMsg);
    scrollToBottom();

    // Save attachments
    const attachmentIds: string[] = [];
    for (const file of files) {
      const arrayBuffer = await file.arrayBuffer();
      const data = Array.from(new Uint8Array(arrayBuffer));
      const att = await invoke<{ id: string }>("save_attachment", {
        messageId: userMsg.id,
        name: file.name,
        data,
        mimeType: file.type || "application/octet-stream",
      });
      attachmentIds.push(att.id);
    }

    // Reload user message to show attachments
    if (attachmentIds.length > 0) {
      await loadMessages();
    }

    // Start streaming
    isStreaming.value = true;
    streamingContent.value = "";

    await invoke("stream_chat", {
      sessionId: props.sessionId,
      content,
      attachmentIds,
    });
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
        attachments: [],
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
          attachments: [],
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
