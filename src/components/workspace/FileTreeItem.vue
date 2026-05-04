<script setup lang="ts">
import { shallowRef, computed, useTemplateRef, nextTick, watch } from "vue";
import {
  ChevronRightIcon,
  ChevronDownIcon,
  FolderIcon,
  FolderOpenIcon,
  FileIcon,
  FileCodeIcon,
  FileJsonIcon,
  FileTextIcon,
} from "lucide-vue-next";
import type { FileEntry } from "@/types";

const props = defineProps<{
  entry: FileEntry;
  depth: number;
  selectedPath: string | null;
  renamingPath: string | null;
}>();

const emit = defineEmits<{
  select: [path: string];
  contextmenu: [entry: FileEntry, x: number, y: number];
  "confirm-rename": [oldPath: string, newName: string];
  "cancel-rename": [];
}>();

const isExpanded = shallowRef(false);
const renameValue = shallowRef("");
const renameInputRef = useTemplateRef<HTMLInputElement>("renameInput");

const isRenaming = computed(() => props.renamingPath === props.entry.relative_path);
const isSelected = computed(() => props.selectedPath === props.entry.relative_path);

watch(isRenaming, (renaming) => {
  if (renaming) {
    renameValue.value = props.entry.name;
    nextTick(() => renameInputRef.value?.focus());
  }
});

const fileIcon = computed(() => {
  if (props.entry.is_directory) return null;
  const name = props.entry.name.toLowerCase();
  if (name.endsWith(".json")) return FileJsonIcon;
  if (
    name.endsWith(".ts") ||
    name.endsWith(".js") ||
    name.endsWith(".tsx") ||
    name.endsWith(".jsx") ||
    name.endsWith(".vue") ||
    name.endsWith(".html") ||
    name.endsWith(".css") ||
    name.endsWith(".rs") ||
    name.endsWith(".py")
  )
    return FileCodeIcon;
  if (
    name.endsWith(".md") ||
    name.endsWith(".txt") ||
    name.endsWith(".log")
  )
    return FileTextIcon;
  return FileIcon;
});

function handleClick() {
  if (props.entry.is_directory) {
    isExpanded.value = !isExpanded.value;
  } else {
    emit("select", props.entry.relative_path);
  }
}

function confirmRename() {
  const name = renameValue.value.trim();
  if (!name || name === props.entry.name) {
    emit("cancel-rename");
    return;
  }
  emit("confirm-rename", props.entry.relative_path, name);
}

function forwardContextmenu(entry: FileEntry, x: number, y: number) {
  emit("contextmenu", entry, x, y);
}

function forwardConfirmRename(oldPath: string, newName: string) {
  emit("confirm-rename", oldPath, newName);
}

function forwardCancelRename() {
  emit("cancel-rename");
}
</script>

<template>
  <div>
    <!-- Rename input replaces the item row -->
    <div
      v-if="isRenaming"
      class="px-2 py-0.5"
      :style="{ paddingLeft: `${depth * 16 + 8}px` }"
    >
      <input
        ref="renameInput"
        v-model="renameValue"
        class="w-full rounded-md border border-border bg-background px-2 py-1 text-sm outline-none focus:border-primary focus:ring-1 focus:ring-primary/20"
        @keydown.enter="confirmRename"
        @keydown.escape="emit('cancel-rename')"
        @blur="emit('cancel-rename')"
      />
    </div>

    <!-- Normal item row -->
    <button
      v-else
      :class="[
        'flex w-full items-center gap-1.5 rounded-lg px-2 py-1 text-left text-sm transition-colors',
        isSelected
          ? 'bg-primary/10 text-primary'
          : 'text-foreground hover:bg-muted',
      ]"
      :style="{ paddingLeft: `${depth * 16 + 8}px` }"
      @click="handleClick"
      @contextmenu.prevent="emit('contextmenu', entry, $event.clientX, $event.clientY)"
    >
      <template v-if="entry.is_directory">
        <ChevronDownIcon
          v-if="isExpanded"
          class="size-3.5 shrink-0 text-muted-foreground"
        />
        <ChevronRightIcon
          v-else
          class="size-3.5 shrink-0 text-muted-foreground"
        />
        <FolderOpenIcon
          v-if="isExpanded"
          class="size-4 shrink-0 text-muted-foreground"
        />
        <FolderIcon
          v-else
          class="size-4 shrink-0 text-muted-foreground"
        />
      </template>
      <template v-else>
        <span class="size-3.5 shrink-0" />
        <component
          :is="fileIcon"
          class="size-4 shrink-0 text-muted-foreground"
        />
      </template>
      <span class="truncate">{{ entry.name }}</span>
    </button>

    <div v-if="entry.is_directory && isExpanded && entry.children">
      <FileTreeItem
        v-for="child in entry.children"
        :key="child.relative_path"
        :entry="child"
        :depth="depth + 1"
        :selected-path="selectedPath"
        :renaming-path="renamingPath"
        @select="emit('select', $event)"
        @contextmenu="forwardContextmenu"
        @confirm-rename="forwardConfirmRename"
        @cancel-rename="forwardCancelRename"
      />
    </div>
  </div>
</template>
