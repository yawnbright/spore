<script setup lang="ts">
import { computed, ref } from "vue";
import { convertFileSrc } from "@tauri-apps/api/core";
import { Markdown } from "vue-stream-markdown";
import { PaperclipIcon, CopyIcon } from "lucide-vue-next";
import { cn } from "@/lib/utils";
import type { Message, Attachment } from "@/types";

const props = defineProps<{
  message: Message;
  streaming?: boolean;
}>();

const isUser = computed(() => props.message.role === "user");
const isHovered = ref(false);
const isActive = ref(false);

function formatTime(isoString: string): string {
  const date = new Date(isoString);
  return date.toLocaleString('zh-CN', {
    month: 'numeric',
    day: 'numeric',
    hour: '2-digit',
    minute: '2-digit'
  });
}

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

function imageUrl(att: Attachment): string {
  return convertFileSrc(att.file_path, "asset");
}

function formatSize(bytes: number): string {
  if (bytes < 1024) return bytes + " B";
  if (bytes < 1048576) return (bytes / 1024).toFixed(1) + " KB";
  return (bytes / 1048576).toFixed(1) + " MB";
}

function copyContent() {
  navigator.clipboard.writeText(props.message.content);
}
</script>

<template>
  <div
    :class="
      cn(
        'group flex w-full max-w-[85%] gap-3',
        isUser ? 'ml-auto justify-end' : 'justify-start'
      )
    "
    @mouseenter="isHovered = true"
    @mouseleave="isHovered = false"
    @click="isActive = !isActive"
  >
    <!-- Message content container -->
    <div
      :class="
        cn(
          'flex min-w-0 flex-col gap-2',
          isUser ? 'items-end' : 'items-start'
        )
      "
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
            :class="cn('size-4 shrink-0', isUser ? 'text-primary-foreground/70' : 'text-muted-foreground')"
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
                isUser ? 'text-primary-foreground/60' : 'text-muted-foreground'
              )
            "
          >
            {{ formatSize(att.size) }}
          </span>
        </div>
      </div>

      <!-- Message bubble -->
      <div
        :class="
          cn(
            'relative max-w-full overflow-hidden text-sm',
            isUser
              ? 'rounded-2xl rounded-tr-sm bg-primary px-4 py-2.5 text-primary-foreground'
              : 'rounded-2xl rounded-tl-sm border border-border bg-card px-4 py-3 text-foreground shadow-sm'
          )
        "
      >
        <!-- Markdown content -->
        <div v-if="message.content" class="markdown-content">
          <Markdown
            :content="message.content"
            class="size-full"
          />
        </div>

        <!-- Streaming cursor -->
        <span
          v-if="streaming"
          class="streaming-cursor"
          :class="isUser ? 'bg-primary-foreground/70' : 'bg-muted-foreground'"
        />
      </div>

      <!-- Streaming indicator when no content yet -->
      <div
        v-if="streaming && !message.content"
        :class="
          cn(
            'rounded-2xl border px-4 py-3 shadow-sm',
            isUser
              ? 'border-primary/20 bg-primary text-primary-foreground'
              : 'border-border bg-card text-foreground'
          )
        "
      >
        <span
          class="streaming-cursor"
          :class="isUser ? 'bg-primary-foreground/70' : 'bg-muted-foreground'"
        />
      </div>

      <!-- Message metadata row (time + actions) - always reserve space -->
      <div
        :class="
          cn(
            'flex items-center gap-2 h-6 transition-opacity duration-200',
            isUser ? 'justify-end' : 'justify-start',
            (isHovered || isActive) ? 'opacity-100' : 'opacity-0'
          )
        "
      >
        <!-- Send time -->
        <span class="text-xs text-muted-foreground">
          {{ formatTime(message.created_at) }}
        </span>
        
        <!-- Copy button -->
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
