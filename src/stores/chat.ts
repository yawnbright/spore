import { defineStore } from "pinia";
import { ref, computed, shallowRef } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type {
  Message,
  ChatStatus,
  ChatStreamPayload,
  ChatStreamEndPayload,
  ToolStartPayload,
  ToolResultPayload,
  ToolActivity,
} from "@/types";

export const useChatStore = defineStore("chat", () => {
  // State
  const messages = ref<Message[]>([]);
  const streamingContent = shallowRef("");
  const chatStatus = shallowRef<ChatStatus>("ready");
  const toolActivities = ref<ToolActivity[]>([]);
  const currentSessionId = shallowRef("");

  // Event listeners
  let unlistenStream: UnlistenFn | null = null;
  let unlistenStreamEnd: UnlistenFn | null = null;
  let unlistenToolStart: UnlistenFn | null = null;
  let unlistenToolResult: UnlistenFn | null = null;

  // Getters
  const isStreaming = computed(() => chatStatus.value === "streaming");
  const hasMessages = computed(() => messages.value.length > 0);

  // Actions
  async function loadMessages(sessionId: string) {
    try {
      messages.value = await invoke("get_messages", { sessionId });
    } catch (e) {
      console.error("Failed to load messages:", e);
    }
  }

  async function setSessionId(id: string) {
    currentSessionId.value = id;
    await setupListeners();
    await loadMessages(id);
  }

  async function setupListeners() {
    cleanupListeners();

    unlistenStream = await listen<ChatStreamPayload>("chat-stream", (event) => {
      if (event.payload.session_id === currentSessionId.value) {
        streamingContent.value += event.payload.delta;
      }
    });

    unlistenStreamEnd = await listen<ChatStreamEndPayload>("chat-stream-end", (event) => {
      if (event.payload.session_id === currentSessionId.value) {
        const assistantMsg: Message = {
          id: event.payload.message_id,
          session_id: currentSessionId.value,
          role: "assistant",
          content: event.payload.content,
          attachments: [],
          created_at: new Date().toISOString(),
        };
        messages.value.push(assistantMsg);
        streamingContent.value = "";
        toolActivities.value = [];
        chatStatus.value = "ready";
      }
    });

    unlistenToolStart = await listen<ToolStartPayload>("tool-start", (event) => {
      if (event.payload.session_id === currentSessionId.value) {
        toolActivities.value = [
          ...toolActivities.value,
          {
            toolName: event.payload.tool_name,
            arguments: event.payload.arguments,
            status: "running",
          },
        ];
      }
    });

    unlistenToolResult = await listen<ToolResultPayload>("tool-result", (event) => {
      if (event.payload.session_id === currentSessionId.value) {
        toolActivities.value = toolActivities.value.map((t) =>
          t.toolName === event.payload.tool_name && t.status === "running"
            ? {
                ...t,
                result: event.payload.result,
                isError: event.payload.is_error,
                status: "done" as const,
              }
            : t
        );
      }
    });
  }

  function cleanupListeners() {
    unlistenStream?.();
    unlistenStreamEnd?.();
    unlistenToolStart?.();
    unlistenToolResult?.();
    unlistenStream = null;
    unlistenStreamEnd = null;
    unlistenToolStart = null;
    unlistenToolResult = null;
  }

  async function sendMessage(content: string, files: File[]) {
    if ((!content.trim() && files.length === 0) || chatStatus.value === "streaming") return;

    try {
      const userMsg: Message = await invoke("send_message", {
        sessionId: currentSessionId.value,
        role: "user",
        content,
      });
      messages.value.push(userMsg);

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

      if (attachmentIds.length > 0) {
        await loadMessages(currentSessionId.value);
      }

      chatStatus.value = "streaming";
      streamingContent.value = "";
      toolActivities.value = [];

      await invoke("stream_chat", {
        sessionId: currentSessionId.value,
        content,
        attachmentIds,
      });
    } catch (e) {
      console.error("Failed to send message:", e);
      chatStatus.value = "ready";
      throw e;
    }
  }

  function reset() {
    messages.value = [];
    streamingContent.value = "";
    chatStatus.value = "ready";
    toolActivities.value = [];
    currentSessionId.value = "";
    cleanupListeners();
  }

  return {
    // State
    messages,
    streamingContent,
    chatStatus,
    toolActivities,
    currentSessionId,
    // Getters
    isStreaming,
    hasMessages,
    // Actions
    setSessionId,
    sendMessage,
    loadMessages,
    reset,
    cleanupListeners,
  };
});
