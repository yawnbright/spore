<script setup lang="ts">
import { computed } from "vue";
import { Codemirror } from "vue-codemirror";
import { EditorView, keymap } from "@codemirror/view";
import { indentWithTab } from "@codemirror/commands";
import { javascript } from "@codemirror/lang-javascript";
import { json } from "@codemirror/lang-json";
import { html } from "@codemirror/lang-html";
import { css } from "@codemirror/lang-css";
import { markdown } from "@codemirror/lang-markdown";
import { python } from "@codemirror/lang-python";
import { rust } from "@codemirror/lang-rust";
import { xml } from "@codemirror/lang-xml";
import { oneDark } from "@codemirror/theme-one-dark";
import { SaveIcon, FileIcon, CircleIcon } from "lucide-vue-next";
import { useTheme } from "@/composables/useTheme";
import { convertFileSrc } from "@tauri-apps/api/core";

const props = defineProps<{
  content: string;
  filePath: string | null;
  isDirty: boolean;
  agentDir: string | null;
}>();

const emit = defineEmits<{
  "update:content": [content: string];
  save: [];
}>();

const { theme } = useTheme();

const IMAGE_EXTENSIONS = new Set([
  "png", "jpg", "jpeg", "gif", "bmp", "ico", "webp",
]);

const BINARY_EXTENSIONS = new Set([
  "png", "jpg", "jpeg", "gif", "bmp", "ico", "webp", "svg",
  "mp3", "mp4", "webm", "ogg", "wav",
  "woff", "woff2", "ttf", "otf", "eot",
  "zip", "tar", "gz", "rar", "7z",
  "exe", "dll", "so", "dylib",
  "pdf", "doc", "docx", "xls", "xlsx",
  "wasm", "bin", "dat",
]);

const fileExtension = computed(() => {
  if (!props.filePath) return "";
  const parts = props.filePath.split(".");
  return parts.length > 1 ? parts.pop()!.toLowerCase() : "";
});

const isBinary = computed(() => BINARY_EXTENSIONS.has(fileExtension.value));
const isImage = computed(() => IMAGE_EXTENSIONS.has(fileExtension.value));

const imageUrl = computed(() => {
  if (!props.agentDir || !props.filePath) return null;
  const fullPath = `${props.agentDir}/${props.filePath}`;
  return convertFileSrc(fullPath, "asset");
});

const fileName = computed(() => {
  if (!props.filePath) return "";
  return props.filePath.split("/").pop() || props.filePath;
});

const languageExtension = computed(() => {
  const ext = fileExtension.value;
  switch (ext) {
    case "js":
    case "mjs":
    case "cjs":
    case "jsx":
      return javascript({ jsx: true });
    case "ts":
    case "mts":
    case "cts":
    case "tsx":
      return javascript({ jsx: true, typescript: true });
    case "vue":
      return javascript({ jsx: true, typescript: true });
    case "json":
      return json();
    case "html":
    case "htm":
      return html();
    case "css":
      return css();
    case "md":
    case "markdown":
      return markdown();
    case "py":
    case "pyw":
      return python();
    case "rs":
      return rust();
    case "xml":
    case "svg":
      return xml();
    default:
      return [];
  }
});

const isDark = computed(() => theme.value === "dark" || (theme.value === "system" && typeof window !== "undefined" && window.matchMedia("(prefers-color-scheme: dark)").matches));

const baseTheme = EditorView.theme({
  "&": {
    height: "100%",
    fontSize: "13px",
  },
  ".cm-scroller": {
    overflow: "auto",
    fontFamily: "'JetBrains Mono', 'Fira Code', 'Cascadia Code', Consolas, monospace",
  },
  ".cm-content": {
    padding: "12px 0",
  },
});

const extensions = computed(() => {
  const exts = [
    baseTheme,
    languageExtension.value,
    EditorView.lineWrapping,
    keymap.of([indentWithTab]),
  ];
  if (isDark.value) {
    exts.push(oneDark);
  }
  return exts;
});

function handleUpdate(value: string) {
  emit("update:content", value);
}

function handleKeydown(event: KeyboardEvent) {
  if ((event.metaKey || event.ctrlKey) && event.key === "s") {
    event.preventDefault();
    emit("save");
  }
}

function handleImageError(event: Event) {
  const img = event.target as HTMLImageElement;
  img.style.display = "none";
}
</script>

<template>
  <div class="flex h-full flex-col" @keydown="handleKeydown">
    <div
      v-if="filePath"
      class="flex items-center gap-2 border-b border-border bg-card px-4 py-2"
    >
      <FileIcon class="size-4 shrink-0 text-muted-foreground" />
      <span class="flex-1 truncate text-sm text-foreground">{{ fileName }}</span>
      <CircleIcon
        v-if="isDirty"
        class="size-2.5 shrink-0 fill-primary text-primary"
      />
      <button
        class="flex items-center gap-1.5 rounded-lg px-2.5 py-1.5 text-xs font-medium transition-colors"
        :class="
          isDirty
            ? 'bg-primary text-primary-foreground hover:bg-primary/90'
            : 'bg-muted text-muted-foreground'
        "
        :disabled="!isDirty"
        @click="emit('save')"
      >
        <SaveIcon class="size-3.5" />
        保存
      </button>
    </div>

    <div class="flex-1 overflow-hidden">
      <template v-if="filePath">
        <div
          v-if="isImage && imageUrl"
          class="flex h-full flex-col items-center justify-center bg-muted/30 p-4"
        >
          <div class="relative max-h-full max-w-full overflow-hidden rounded-lg border border-border shadow-sm">
            <img
              :src="imageUrl"
              :alt="fileName"
              class="max-h-[calc(100vh-200px)] max-w-full object-contain"
              @error="handleImageError"
            />
          </div>
          <p class="mt-3 text-xs text-muted-foreground">{{ fileName }}</p>
        </div>
        <div
          v-else-if="isBinary"
          class="flex h-full flex-col items-center justify-center gap-3 text-muted-foreground"
        >
          <FileIcon class="size-10 text-muted-foreground/50" />
          <p class="text-sm">无法预览二进制文件</p>
          <p class="text-xs text-muted-foreground/70">{{ fileName }}</p>
        </div>
        <Codemirror
          v-else
          :model-value="content"
          :extensions="extensions"
          :tab-size="2"
          @update:model-value="handleUpdate"
        />
      </template>
      <div
        v-else
        class="flex h-full flex-col items-center justify-center gap-3 text-muted-foreground"
      >
        <FileIcon class="size-10 text-muted-foreground/50" />
        <div class="text-center">
          <p class="text-sm font-medium text-foreground">选择文件以开始编辑</p>
          <p class="mt-1 text-xs">从左侧文件树中选择一个文件</p>
        </div>
      </div>
    </div>
  </div>
</template>
