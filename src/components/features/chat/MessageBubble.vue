<script setup lang="ts">
import { computed, shallowRef } from "vue";
import { convertFileSrc } from "@tauri-apps/api/core";
import { Markdown } from "vue-stream-markdown";
import { PaperclipIcon, CopyIcon } from "lucide-vue-next";
import { cn } from "@/lib/utils";
import { formatDateTime, formatFileSize } from "@/lib/formatters";
import { useDevice } from "@/composables/useDevice";
import { Reasoning, ReasoningTrigger, ReasoningContent } from "./reasoning";
import {
  ToolCall,
  ToolCallHeader,
  ToolCallContent,
  ToolCallInput,
  ToolCallOutput,
} from "./tool-call";
import type { Message, Attachment, MessagePart, StreamingPart } from "@/types";

const props = defineProps<{
  message: Message;
  streamingParts?: StreamingPart[];
  streaming?: boolean;
}>();

const { isMobile } = useDevice();
const isUser = computed(() => props.message.role === "user");
const showMetadata = shallowRef(false);

const imageAttachments = computed(() =>
  (props.message.attachments || []).filter((a) =>
    a.mime_type.startsWith("image/")
  )
);

const fileAttachments = computed(() =>
  (props.message.attachments || []).filter(
    (a) => !a.mime_type.startsWith("image/")
  )
);

// Get parts to display (from message.parts or streamingParts)
const displayParts = computed(() => {
  if (props.streaming && props.streamingParts) {
    return props.streamingParts;
  }
  return props.message.parts || [];
});

// Check if has reasoning content
const hasReasoning = computed(() =>
  displayParts.value.some((p) => p.type === "reasoning")
);

// Get reasoning content
const reasoningContent = computed(() =>
  displayParts.value
    .filter((p) => p.type === "reasoning")
    .map((p) => p.content)
    .join("")
);

// Get text content
const textContent = computed(() => {
  if (props.streaming && props.streamingParts) {
    return props.streamingParts
      .filter((p) => p.type === "text")
      .map((p) => p.content)
      .join("");
  }
  // For non-streaming, use message.content for compatibility
  return props.message.content;
});

// Get tool call groups (call + result)
const toolCallGroups = computed(() => {
  const groups: Array<{
    call: MessagePart | StreamingPart;
    result?: MessagePart | StreamingPart;
  }> = [];

  const parts = displayParts.value;
  for (let i = 0; i < parts.length; i++) {
    if (parts[i].type === "tool_call") {
      const call = parts[i];
      const result = parts.find(
        (p) =>
          p.type === "tool_result" &&
          p.tool_call_id === call.tool_call_id
      );
      groups.push({ call, result });
    }
  }

  return groups;
});

function imageUrl(att: Attachment): string {
  return convertFileSrc(att.file_path, "asset");
}

function copyContent() {
  navigator.clipboard.writeText(props.message.content);
}

function toggleMetadata() {
  if (isMobile.value) {
    showMetadata.value = !showMetadata.value;
  }
}

function getToolStatus(
  _call: MessagePart | StreamingPart,
  result?: MessagePart | StreamingPart
): "running" | "done" | "error" {
  if (!result) return "running";
  if (result.tool_is_error) return "error";
  return "done";
}
</script>

<template>
  <div
    :class="
      cn(
        'group flex gap-3',
        isUser
          ? 'ml-auto w-full max-w-[85%] justify-end'
          : 'w-[90%] justify-start'
      )
    "
    @click="toggleMetadata"
  >
    <div
      :class="cn('flex min-w-0 flex-col gap-2', isUser ? 'items-end' : 'items-start')"
    >
      <!-- Image attachments -->
      <div
        v-if="imageAttachments.length > 0"
        :class="cn('flex flex-wrap gap-2', isUser ? 'justify-end' : 'justify-start')"
      >
        <div
          v-for="att in imageAttachments"
          :key="att.id"
          class="overflow-hidden rounded-lg border border-border shadow-sm"
        >
          <img
            :src="imageUrl(att)"
            :alt="att.name"
            class="max-h-[200px] max-w-[200px] object-cover"
          />
        </div>
      </div>

      <!-- File attachments -->
      <div
        v-if="fileAttachments.length > 0"
        :class="cn('flex flex-col gap-1.5', isUser ? 'items-end' : 'items-start')"
      >
        <div
          v-for="att in fileAttachments"
          :key="att.id"
          :class="
            cn(
              'flex items-center gap-2 rounded-lg border px-3 py-2 shadow-sm',
              isUser
                ? 'border-primary/20 bg-primary text-primary-foreground'
                : 'border-border bg-muted text-foreground'
            )
          "
        >
          <PaperclipIcon
            :class="
              cn(
                'size-4 shrink-0',
                isUser
                  ? 'text-primary-foreground/70'
                  : 'text-muted-foreground'
              )
            "
          />
          <span
            :class="
              cn(
                'max-w-[150px] truncate text-xs',
                isUser ? 'text-primary-foreground' : 'text-foreground'
              )
            "
          >
            {{ att.name }}
          </span>
          <span
            :class="
              cn(
                'shrink-0 text-[10px]',
                isUser
                  ? 'text-primary-foreground/60'
                  : 'text-muted-foreground'
              )
            "
          >
            {{ formatFileSize(att.size) }}
          </span>
        </div>
      </div>

      <!-- Reasoning (only for assistant) -->
      <Reasoning
        v-if="!isUser && (hasReasoning || streamingParts?.some((p) => p.type === 'reasoning'))"
        :is-streaming="streaming && !textContent"
        :default-open="false"
      >
        <ReasoningTrigger />
        <ReasoningContent :content="reasoningContent" />
      </Reasoning>

      <!-- Tool calls (only for assistant) -->
      <template v-if="!isUser && toolCallGroups.length > 0">
        <ToolCall
          v-for="(group, index) in toolCallGroups"
          :key="group.call.tool_call_id || index"
          :status="getToolStatus(group.call, group.result)"
        >
          <ToolCallHeader :name="group.call.tool_name" />
          <ToolCallContent>
            <ToolCallInput :arguments="group.call.tool_arguments" />
            <ToolCallOutput
              v-if="group.result"
              :content="group.result.content"
              :is-error="group.result.tool_is_error"
            />
          </ToolCallContent>
        </ToolCall>
      </template>

      <!-- Message bubble -->
      <div
        v-if="textContent || (isUser && message.content)"
        :class="
          cn(
            'relative max-w-full overflow-hidden text-sm',
            isUser
              ? 'rounded-2xl rounded-tr-sm bg-primary px-4 py-2.5 text-primary-foreground'
              : 'px-4 py-3 text-foreground'
          )
        "
      >
        <!-- User message: plain text -->
        <div v-if="isUser" class="whitespace-pre-wrap break-words">
          {{ message.content }}
        </div>
        <!-- Assistant message: markdown -->
        <div v-else class="stream-markdown">
          <Markdown :content="textContent" class="size-full" />
        </div>
        <span
          v-if="streaming"
          class="streaming-cursor"
          :class="isUser ? 'bg-primary-foreground/70' : 'bg-muted-foreground'"
        />
      </div>

      <!-- Streaming placeholder -->
      <div
        v-if="streaming && !textContent && !hasReasoning && toolCallGroups.length === 0"
        :class="
          cn(
            'px-4 py-3',
            isUser
              ? 'rounded-2xl border border-primary/20 bg-primary text-primary-foreground'
              : 'text-foreground'
          )
        "
      >
        <span
          class="streaming-cursor"
          :class="isUser ? 'bg-primary-foreground/70' : 'bg-muted-foreground'"
        />
      </div>

      <!-- Message metadata -->
      <div
        :class="
          cn(
            'flex items-center gap-2 transition-opacity duration-200',
            isUser ? 'justify-end' : 'justify-start',
            isMobile
              ? showMetadata
                ? 'opacity-100'
                : 'opacity-0 h-0 overflow-hidden'
              : 'opacity-0 group-hover:opacity-100'
          )
        "
      >
        <span class="text-xs text-muted-foreground">
          {{ formatDateTime(message.created_at) }}
        </span>
        <button
          class="flex items-center justify-center rounded p-1 text-muted-foreground transition-colors hover:bg-muted hover:text-foreground"
          title="复制"
          @click.stop="copyContent()"
        >
          <CopyIcon class="size-3.5" />
        </button>
      </div>
    </div>
  </div>
</template>
