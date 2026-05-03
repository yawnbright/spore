<script setup lang="ts">
import { computed } from "vue";
import { convertFileSrc } from "@tauri-apps/api/core";
import type { Message, Attachment } from "../../types";

const props = defineProps<{
  message: Message;
  streaming?: boolean;
}>();

const isUser = props.message.role === "user";

const imageAttachments = computed(() =>
  (props.message.attachments || []).filter(a => a.mime_type.startsWith("image/"))
);
const fileAttachments = computed(() =>
  (props.message.attachments || []).filter(a => !a.mime_type.startsWith("image/"))
);

function imageUrl(att: Attachment): string {
  return convertFileSrc(att.file_path, "asset");
}

function formatSize(bytes: number): string {
  if (bytes < 1024) return bytes + " B";
  if (bytes < 1048576) return (bytes / 1024).toFixed(1) + " KB";
  return (bytes / 1048576).toFixed(1) + " MB";
}
</script>

<template>
  <div class="flex gap-3" :class="isUser ? 'justify-end' : 'justify-start'">
    <div
      class="max-w-[70%] rounded-2xl overflow-hidden"
      :class="isUser
        ? 'bg-emerald-500 text-white rounded-br-md'
        : 'bg-gray-100 text-gray-900 rounded-bl-md'"
    >
      <!-- Image attachments -->
      <div v-if="imageAttachments.length > 0" class="flex flex-wrap gap-1 p-2 pb-0">
        <div
          v-for="att in imageAttachments"
          :key="att.id"
          class="rounded-lg overflow-hidden"
        >
          <img
            :src="imageUrl(att)"
            :alt="att.name"
            class="max-w-[200px] max-h-[200px] object-cover"
          />
        </div>
      </div>

      <!-- File attachments -->
      <div v-if="fileAttachments.length > 0" class="px-3 pt-2 space-y-1">
        <div
          v-for="att in fileAttachments"
          :key="att.id"
          class="flex items-center gap-2 px-2 py-1.5 rounded-lg"
          :class="isUser ? 'bg-emerald-600' : 'bg-gray-200'"
        >
          <svg class="w-4 h-4 shrink-0" :class="isUser ? 'text-white/70' : 'text-gray-500'" fill="none" stroke="currentColor" viewBox="0 0 24 24">
            <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M15.172 7l-6.586 6.586a2 2 0 102.828 2.828l6.414-6.586a4 4 0 00-5.656-5.656l-6.415 6.585a6 6 0 108.486 8.486L20.5 13" />
          </svg>
          <span class="text-xs truncate flex-1" :class="isUser ? 'text-white' : 'text-gray-700'">{{ att.name }}</span>
          <span class="text-[10px] shrink-0" :class="isUser ? 'text-white/60' : 'text-gray-400'">{{ formatSize(att.size) }}</span>
        </div>
      </div>

      <!-- Text content -->
      <div v-if="message.content" class="px-4 py-2.5">
        <p class="text-sm whitespace-pre-wrap break-words">{{ message.content }}</p>
        <span
          v-if="streaming"
          class="inline-block w-1.5 h-4 ml-0.5 -mb-0.5 animate-pulse"
          :class="isUser ? 'bg-white/70' : 'bg-gray-400'"
        />
      </div>

      <!-- Streaming indicator when no content yet -->
      <div v-if="streaming && !message.content" class="px-4 py-2.5">
        <span
          class="inline-block w-1.5 h-4 animate-pulse"
          :class="isUser ? 'bg-white/70' : 'bg-gray-400'"
        />
      </div>
    </div>
  </div>
</template>
