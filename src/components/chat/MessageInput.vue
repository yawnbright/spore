<script setup lang="ts">
import { ref, shallowRef, useTemplateRef } from "vue";
import { PaperclipIcon, SendIcon, XIcon } from "lucide-vue-next";
import { cn } from "@/lib/utils";
import type { PendingAttachment } from "@/types";

const props = defineProps<{
  disabled?: boolean;
}>();

const emit = defineEmits<{
  send: [content: string, files: File[]];
}>();

const input = shallowRef("");
const fileInput = useTemplateRef<HTMLInputElement>("fileInput");
const pendingFiles = ref<PendingAttachment[]>([]);
const isComposing = shallowRef(false);
const textareaRef = useTemplateRef<HTMLTextAreaElement>("textareaRef");

function handleSend() {
  const hasText = input.value.trim().length > 0;
  const hasFiles = pendingFiles.value.length > 0;
  if ((!hasText && !hasFiles) || props.disabled) return;

  const files = pendingFiles.value.map((p) => p.file);
  emit("send", input.value.trim(), files);
  input.value = "";
  clearFiles();

  // Reset textarea height
  if (textareaRef.value) {
    textareaRef.value.style.height = "auto";
  }
}

function handleKeydown(e: KeyboardEvent) {
  if (e.key === "Enter" && !e.shiftKey && !isComposing.value) {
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
    pendingFiles.value.push({
      id: crypto.randomUUID(),
      file,
      previewUrl,
      mediaType: file.type || "application/octet-stream",
      filename: file.name,
    });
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

function formatSize(bytes: number): string {
  if (bytes < 1024) return bytes + " B";
  if (bytes < 1048576) return (bytes / 1024).toFixed(1) + " KB";
  return (bytes / 1048576).toFixed(1) + " MB";
}

function autoResize() {
  const target = textareaRef.value;
  if (!target) return;
  target.style.height = "auto";
  target.style.height = Math.min(target.scrollHeight, 200) + "px";
}
</script>

<template>
  <div class="bg-background px-4 py-3">
    <!-- Main input card -->
    <div
      class="rounded-3xl border border-border bg-card shadow-sm transition-all duration-200 focus-within:border-primary/50 focus-within:shadow-md"
    >
      <!-- Pending files preview (inside card, above textarea) -->
      <div v-if="pendingFiles.length > 0" class="flex flex-wrap gap-2 px-4 pt-3">
        <div v-for="(pf, i) in pendingFiles" :key="pf.id" class="group relative">
          <!-- Image preview -->
          <div
            v-if="pf.previewUrl"
            class="size-14 overflow-hidden rounded-xl border border-border"
          >
            <img :src="pf.previewUrl" class="size-full object-cover" />
          </div>
          <!-- File preview -->
          <div
            v-else
            class="flex h-14 items-center gap-2 rounded-xl border border-border bg-muted px-3"
          >
            <div class="flex size-8 items-center justify-center rounded-lg bg-background">
              <span class="text-xs font-medium text-muted-foreground">{{ pf.filename.slice(-3) }}</span>
            </div>
            <div class="flex flex-col">
              <span class="max-w-[80px] truncate text-xs text-foreground">{{ pf.filename }}</span>
              <span class="text-[10px] text-muted-foreground">{{ formatSize(pf.file.size) }}</span>
            </div>
          </div>
          <!-- Remove button -->
          <button
            class="absolute -right-1 -top-1 flex size-5 items-center justify-center rounded-full bg-muted text-muted-foreground opacity-0 shadow-sm transition-opacity group-hover:opacity-100 hover:bg-destructive hover:text-destructive-foreground"
            @click="removeFile(i)"
          >
            <XIcon class="size-3" />
          </button>
        </div>
      </div>

      <!-- Text input area -->
      <div class="px-4 py-3">
        <textarea
          ref="textareaRef"
          v-model="input"
          class="w-full resize-none bg-transparent text-base leading-relaxed text-foreground placeholder:text-muted-foreground focus:outline-none"
          :style="{ minHeight: '24px', maxHeight: '200px' }"
          rows="1"
          placeholder="输入消息..."
          :disabled="disabled"
          @keydown="handleKeydown"
          @compositionstart="isComposing = true"
          @compositionend="isComposing = false"
          @input="autoResize"
        />
      </div>

      <!-- Bottom toolbar -->
      <div class="flex items-center justify-between px-3 pb-3">
        <!-- Left: Attach button -->
        <button
          class="flex size-9 items-center justify-center rounded-full text-muted-foreground transition-colors hover:bg-muted hover:text-foreground"
          :disabled="disabled"
          @click="triggerFileInput"
        >
          <PaperclipIcon class="size-5" />
        </button>
        <input
          ref="fileInput"
          type="file"
          class="hidden"
          multiple
          @change="onFileChange"
        />

        <!-- Right: Send button -->
        <button
          :class="
            cn(
              'flex size-9 items-center justify-center rounded-full transition-all duration-200',
              (input.trim() || pendingFiles.length > 0) && !disabled
                ? 'bg-primary text-primary-foreground shadow-sm hover:bg-primary/90'
                : 'bg-muted text-muted-foreground'
            )
          "
          :disabled="(!input.trim() && pendingFiles.length === 0) || disabled"
          @click="handleSend"
        >
          <SendIcon class="size-4" />
        </button>
      </div>
    </div>
  </div>
</template>
