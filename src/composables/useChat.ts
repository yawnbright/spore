import { ref, shallowRef, readonly, onUnmounted, type Ref } from "vue";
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

interface UseChatReturn {
  messages: Readonly<Ref<readonly Message[]>>;
  streamingContent: Readonly<Ref<string>>;
  chatStatus: Readonly<Ref<ChatStatus>>;
  toolActivities: Readonly<Ref<readonly ToolActivity[]>>;
  sendMessage: (content: string, files: File[]) => Promise<void>;
  loadMessages: (sessionId: string) => Promise<void>;
  setSessionId: (id: string) => void;
}

export function useChat(): UseChatReturn {
  const messages = ref<Message[]>([]);
  const streamingContent = shallowRef("");
  const chatStatus = shallowRef<ChatStatus>("ready");
  const toolActivities = ref<ToolActivity[]>([]);
  let currentSessionId = "";
  let unlistenStream: UnlistenFn | null = null;
  let unlistenStreamEnd: UnlistenFn | null = null;
  let unlistenToolStart: UnlistenFn | null = null;
  let unlistenToolResult: UnlistenFn | null = null;

  async function loadMessages(sessionId: string) {
    try {
      messages.value = await invoke("get_messages", { sessionId });
    } catch (e) {
      console.error("Failed to load messages:", e);
    }
  }

  function setSessionId(id: string) {
    currentSessionId = id;
    setupListeners();
    loadMessages(id);
  }

  async function setupListeners() {
    unlistenStream?.();
    unlistenStreamEnd?.();
    unlistenToolStart?.();
    unlistenToolResult?.();

    unlistenStream = await listen<ChatStreamPayload>("chat-stream", (event) => {
      if (event.payload.session_id === currentSessionId) {
        streamingContent.value += event.payload.delta;
      }
    });

    unlistenStreamEnd = await listen<ChatStreamEndPayload>(
      "chat-stream-end",
      (event) => {
        if (event.payload.session_id === currentSessionId) {
          const assistantMsg: Message = {
            id: event.payload.message_id,
            session_id: currentSessionId,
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
      }
    );

    unlistenToolStart = await listen<ToolStartPayload>(
      "tool-start",
      (event) => {
        if (event.payload.session_id === currentSessionId) {
          toolActivities.value = [
            ...toolActivities.value,
            {
              toolName: event.payload.tool_name,
              arguments: event.payload.arguments,
              status: "running",
            },
          ];
        }
      }
    );

    unlistenToolResult = await listen<ToolResultPayload>(
      "tool-result",
      (event) => {
        if (event.payload.session_id === currentSessionId) {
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
      }
    );
  }

  async function sendMessage(content: string, files: File[]) {
    if ((!content.trim() && files.length === 0) || chatStatus.value === "streaming")
      return;

    try {
      const userMsg: Message = await invoke("send_message", {
        sessionId: currentSessionId,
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
        await loadMessages(currentSessionId);
      }

      chatStatus.value = "streaming";
      streamingContent.value = "";
      toolActivities.value = [];

      await invoke("stream_chat", {
        sessionId: currentSessionId,
        content,
        attachmentIds,
      });
    } catch (e) {
      console.error("Failed to send message:", e);
      chatStatus.value = "ready";
    }
  }

  onUnmounted(() => {
    unlistenStream?.();
    unlistenStreamEnd?.();
    unlistenToolStart?.();
    unlistenToolResult?.();
  });

  return {
    messages: readonly(messages),
    streamingContent: readonly(streamingContent),
    chatStatus: readonly(chatStatus),
    toolActivities: readonly(toolActivities),
    sendMessage,
    loadMessages,
    setSessionId,
  };
}
