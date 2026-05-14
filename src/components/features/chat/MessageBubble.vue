<script setup lang="ts">
import { computed, shallowRef } from "vue";
import { convertFileSrc } from "@tauri-apps/api/core";
import { Markdown } from "vue-stream-markdown";
import { PaperclipIcon, CopyIcon } from "lucide-vue-next";
import { cn } from "@/lib/utils";
import { formatDateTime, formatFileSize } from "@/lib/formatters";
import { useDevice } from "@/composables/useDevice";
import type { Message, Attachment } from "@/types";

const props = defineProps<{
  message: Message;
  streaming?: boolean;
}>();

const { isMobile } = useDevice();
const isUser = computed(() => props.message.role === "user");
const showMetadata = shallowRef(false);

const imageAttachments = computed(() =>
  (props.message.attachments || []).filter((a) => a.mime_type.startsWith("image/"))
);

const fileAttachments = computed(() =>
  (props.message.attachments || []).filter((a) => !a.mime_type.startsWith("image/"))
);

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
</script>

<template>
  <div
    :class="
      cn(
        'group flex gap-3',
        isUser ? 'ml-auto w-full max-w-[85%] justify-end' : 'w-[90%] justify-start'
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
          <img :src="imageUrl(att)" :alt="att.name" class="max-h-[200px] max-w-[200px] object-cover" />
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
            {{ formatFileSize(att.size) }}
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
              : 'px-4 py-3 text-foreground'
          )
        "
      >
        <div v-if="message.content && isUser" class="whitespace-pre-wrap break-words">
          {{ message.content }}
        </div>
        <div v-else-if="message.content" class="stream-markdown">
          <Markdown :content="message.content" class="size-full" />
        </div>
        <span
          v-if="streaming"
          class="streaming-cursor"
          :class="isUser ? 'bg-primary-foreground/70' : 'bg-muted-foreground'"
        />
      </div>

      <!-- Streaming placeholder -->
      <div
        v-if="streaming && !message.content"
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
              ? (showMetadata ? 'opacity-100' : 'opacity-0 h-0 overflow-hidden')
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
