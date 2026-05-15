import { defineStore } from "pinia";
import { ref, computed, shallowRef } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type {
  Message,
  ChatStatus,
  ChatStreamPartPayload,
  ChatStreamEndPayload,
  StreamingPart,
} from "@/types";

export const useChatStore = defineStore("chat", () => {
  // State
  const messages = ref<Message[]>([]);
  const streamingParts = ref<StreamingPart[]>([]);
  const chatStatus = shallowRef<ChatStatus>("ready");
  const currentSessionId = shallowRef("");

  // Event listeners
  let unlistenStreamPart: UnlistenFn | null = null;
  let unlistenStreamEnd: UnlistenFn | null = null;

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

    unlistenStreamPart = await listen<ChatStreamPartPayload>(
      "chat-stream-part",
      (event) => {
        if (event.payload.session_id !== currentSessionId.value) return;

        const { part_type, delta, tool_call_id, tool_name, tool_arguments, tool_result, tool_is_error } = event.payload;

        if (part_type === "text" || part_type === "reasoning") {
          // Find existing part of same type or create new
          const existing = streamingParts.value.find(
            (p) => p.type === part_type
          );
          if (existing) {
            existing.content += delta || "";
          } else {
            streamingParts.value.push({
              type: part_type,
              content: delta || "",
            });
          }
        } else if (part_type === "tool_call") {
          streamingParts.value.push({
            type: "tool_call",
            content: "",
            tool_call_id,
            tool_name,
            tool_arguments,
          });
        } else if (part_type === "tool_result") {
          // Find the matching tool_call and update it
          const toolCall = streamingParts.value.find(
            (p) => p.type === "tool_call" && p.tool_call_id === tool_call_id
          );
          if (toolCall) {
            // Add tool_result after the tool_call
            const index = streamingParts.value.indexOf(toolCall);
            streamingParts.value.splice(index + 1, 0, {
              type: "tool_result",
              content: tool_result || "",
              tool_call_id,
              tool_name,
              tool_is_error,
            });
          }
        }
      }
    );

    unlistenStreamEnd = await listen<ChatStreamEndPayload>(
      "chat-stream-end",
      (event) => {
        if (event.payload.session_id !== currentSessionId.value) return;

        // Reload messages to get the saved parts
        loadMessages(currentSessionId.value);

        // Reset streaming state
        streamingParts.value = [];
        chatStatus.value = "ready";
      }
    );
  }

  function cleanupListeners() {
    unlistenStreamPart?.();
    unlistenStreamEnd?.();
    unlistenStreamPart = null;
    unlistenStreamEnd = null;
  }

  async function sendMessage(content: string, files: File[]) {
    if ((!content.trim() && files.length === 0) || chatStatus.value === "streaming")
      return;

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
      streamingParts.value = [];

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
    streamingParts.value = [];
    chatStatus.value = "ready";
    currentSessionId.value = "";
    cleanupListeners();
  }

  async function rollbackToMessage(messageId: string): Promise<string> {
    // Find the message to get its content before deleting
    const message = messages.value.find((m) => m.id === messageId);
    if (!message) {
      throw new Error("Message not found");
    }

    // Extract text content from parts
    const content = message.parts
      .filter((p) => p.type === "text")
      .map((p) => p.content)
      .join("");

    // Delete messages from this point onwards
    await invoke("delete_messages_from", {
      sessionId: currentSessionId.value,
      messageId,
    });

    // Reload messages
    await loadMessages(currentSessionId.value);

    return content;
  }

  return {
    // State
    messages,
    streamingParts,
    chatStatus,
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
    rollbackToMessage,
  };
});
