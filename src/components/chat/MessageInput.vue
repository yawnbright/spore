<script setup lang="ts">
import { ref } from "vue";

export interface PendingFile {
  file: File;
  previewUrl: string | null;
}

const props = defineProps<{
  disabled?: boolean;
}>();

const emit = defineEmits<{
  send: [content: string, files: File[]];
}>();

const input = ref("");
const fileInput = ref<HTMLInputElement | null>(null);
const pendingFiles = ref<PendingFile[]>([]);
const isDragOver = ref(false);

function handleSend() {
  const hasText = input.value.trim().length > 0;
  const hasFiles = pendingFiles.value.length > 0;
  if ((!hasText && !hasFiles) || props.disabled) return;

  const files = pendingFiles.value.map(p => p.file);
  emit("send", input.value.trim(), files);
  input.value = "";
  clearFiles();
}

function handleKeydown(e: KeyboardEvent) {
  if (e.key === "Enter" && !e.shiftKey) {
    e.preventDefault();
    handleSend();
  }
}

function triggerFileInput() {
  fileInput.value?.click();
}

function onFileChange(e: Event) {
  const target = e.target as HTMLInputElement;
  if (target.files) {
    addFiles(Array.from(target.files));
    target.value = "";
  }
}

function addFiles(files: File[]) {
  for (const file of files) {
    const previewUrl = file.type.startsWith("image/")
      ? URL.createObjectURL(file)
      : null;
    pendingFiles.value.push({ file, previewUrl });
  }
}

function removeFile(index: number) {
  const pf = pendingFiles.value[index];
  if (pf.previewUrl) URL.revokeObjectURL(pf.previewUrl);
  pendingFiles.value.splice(index, 1);
}

function clearFiles() {
  for (const pf of pendingFiles.value) {
    if (pf.previewUrl) URL.revokeObjectURL(pf.previewUrl);
  }
  pendingFiles.value = [];
}

function onDragOver(e: DragEvent) {
  e.preventDefault();
  isDragOver.value = true;
}

function onDragLeave() {
  isDragOver.value = false;
}

function onDrop(e: DragEvent) {
  e.preventDefault();
  isDragOver.value = false;
  if (e.dataTransfer?.files) {
    addFiles(Array.from(e.dataTransfer.files));
  }
}

function formatSize(bytes: number): string {
  if (bytes < 1024) return bytes + " B";
  if (bytes < 1048576) return (bytes / 1024).toFixed(1) + " KB";
  return (bytes / 1048576).toFixed(1) + " MB";
}
</script>

<template>
  <div
    class="border-t border-gray-200 px-4 py-3"
    @dragover="onDragOver"
    @dragleave="onDragLeave"
    @drop="onDrop"
  >
    <!-- Pending files preview -->
    <div v-if="pendingFiles.length > 0" class="flex flex-wrap gap-2 mb-2">
      <div
        v-for="(pf, i) in pendingFiles"
        :key="i"
        class="relative group"
      >
        <div v-if="pf.previewUrl" class="w-16 h-16 rounded-lg overflow-hidden border border-gray-200">
          <img :src="pf.previewUrl" class="w-full h-full object-cover" />
        </div>
        <div v-else class="flex items-center gap-1 px-2 py-1.5 bg-gray-100 rounded-lg border border-gray-200">
          <svg class="w-4 h-4 text-gray-500 shrink-0" fill="none" stroke="currentColor" viewBox="0 0 24 24">
            <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M15.172 7l-6.586 6.586a2 2 0 102.828 2.828l6.414-6.586a4 4 0 00-5.656-5.656l-6.415 6.585a6 6 0 108.486 8.486L20.5 13" />
          </svg>
          <span class="text-xs text-gray-600 max-w-[80px] truncate">{{ pf.file.name }}</span>
        </div>
        <button
          class="absolute -top-1.5 -right-1.5 w-5 h-5 bg-red-500 text-white rounded-full text-xs flex items-center justify-center opacity-0 group-hover:opacity-100 transition-opacity"
          @click="removeFile(i)"
        >
          x
        </button>
        <p class="text-[10px] text-gray-400 text-center mt-0.5">{{ formatSize(pf.file.size) }}</p>
      </div>
    </div>

    <!-- Input area -->
    <div
      class="flex items-end gap-2"
      :class="{ 'ring-2 ring-emerald-400 rounded-xl': isDragOver }"
    >
      <!-- File attach button -->
      <button
        class="shrink-0 w-9 h-9 rounded-xl flex items-center justify-center text-gray-400 hover:text-gray-600 hover:bg-gray-100 transition-colors"
        :disabled="disabled"
        @click="triggerFileInput"
      >
        <svg class="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
          <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M15.172 7l-6.586 6.586a2 2 0 102.828 2.828l6.414-6.586a4 4 0 00-5.656-5.656l-6.415 6.585a6 6 0 108.486 8.486L20.5 13" />
        </svg>
      </button>
      <input
        ref="fileInput"
        type="file"
        class="hidden"
        multiple
        @change="onFileChange"
      />

      <textarea
        v-model="input"
        class="flex-1 resize-none rounded-xl border border-gray-200 px-4 py-2.5 text-sm focus:outline-none focus:border-emerald-400 transition-colors max-h-32"
        rows="1"
        placeholder="输入消息..."
        :disabled="disabled"
        @keydown="handleKeydown"
      />
      <button
        class="shrink-0 w-9 h-9 rounded-xl flex items-center justify-center transition-colors"
        :class="(input.trim() || pendingFiles.length > 0) && !disabled
          ? 'bg-emerald-500 text-white hover:bg-emerald-600'
          : 'bg-gray-100 text-gray-400'"
        :disabled="(!input.trim() && pendingFiles.length === 0) || disabled"
        @click="handleSend"
      >
        <svg class="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
          <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M5 12h14M12 5l7 7-7 7" />
        </svg>
      </button>
    </div>
  </div>
</template>
