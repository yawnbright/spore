<script setup lang="ts">
import { shallowRef, useTemplateRef, nextTick } from "vue";
import { FolderOpenIcon, FilePlusIcon, FolderPlusIcon, PencilIcon, Trash2Icon } from "lucide-vue-next";
import FileTreeItem from "./FileTreeItem.vue";
import ContextMenu from "./ContextMenu.vue";
import type { FileEntry } from "@/types";

defineProps<{
  entries: readonly FileEntry[];
  selectedPath: string | null;
}>();

const emit = defineEmits<{
  select: [path: string];
  "create-file": [name: string];
  "create-directory": [name: string];
  "rename-item": [oldPath: string, newName: string];
  "delete-item": [path: string];
}>();

const creating = shallowRef<"file" | "directory" | null>(null);
const newName = shallowRef("");
const inputRef = useTemplateRef<HTMLInputElement>("newItemInput");

// Context menu state
const menuVisible = shallowRef(false);
const menuX = shallowRef(0);
const menuY = shallowRef(0);

// Rename state
const renamingPath = shallowRef<string | null>(null);

function startCreate(type: "file" | "directory") {
  creating.value = type;
  newName.value = "";
  nextTick(() => inputRef.value?.focus());
}

function confirmCreate() {
  const name = newName.value.trim();
  if (!name) {
    cancelCreate();
    return;
  }
  if (creating.value === "file") {
    emit("create-file", name);
  } else {
    emit("create-directory", name);
  }
  creating.value = null;
}

function cancelCreate() {
  creating.value = null;
  newName.value = "";
}

function handleContextmenu(entry: FileEntry, x: number, y: number) {
  renamingPath.value = null;
  menuX.value = x;
  menuY.value = y;
  menuVisible.value = true;
  // Store target on the element dataset so menu actions know what to act on
  menuTargetEntry = entry;
}

let menuTargetEntry: FileEntry | null = null;

function closeMenu() {
  menuVisible.value = false;
}

function handleRename() {
  if (!menuTargetEntry) return;
  renamingPath.value = menuTargetEntry.relative_path;
  closeMenu();
}

function handleConfirmRename(_oldPath: string, newName: string) {
  if (!renamingPath.value) return;
  const oldPath = renamingPath.value;
  const parentDir = oldPath.includes("/") ? oldPath.substring(0, oldPath.lastIndexOf("/")) : "";
  const newPath = parentDir ? `${parentDir}/${newName}` : newName;
  emit("rename-item", oldPath, newPath);
  renamingPath.value = null;
}

function handleCancelRename() {
  renamingPath.value = null;
}

function handleDelete() {
  if (!menuTargetEntry) return;
  emit("delete-item", menuTargetEntry.relative_path);
  closeMenu();
}
</script>

<template>
  <div class="flex h-full flex-col">
    <!-- Action bar -->
    <div class="flex items-center gap-1 border-b border-border px-2 py-1.5">
      <button
        class="flex size-7 items-center justify-center rounded-md text-muted-foreground transition-colors hover:bg-muted hover:text-foreground"
        title="新建文件"
        @click="startCreate('file')"
      >
        <FilePlusIcon class="size-4" />
      </button>
      <button
        class="flex size-7 items-center justify-center rounded-md text-muted-foreground transition-colors hover:bg-muted hover:text-foreground"
        title="新建文件夹"
        @click="startCreate('directory')"
      >
        <FolderPlusIcon class="size-4" />
      </button>
    </div>

    <!-- Inline create input -->
    <div v-if="creating" class="border-b border-border px-2 py-1.5">
      <input
        ref="newItemInput"
        v-model="newName"
        class="w-full rounded-md border border-border bg-background px-2 py-1 text-sm outline-none focus:border-primary focus:ring-1 focus:ring-primary/20"
        :placeholder="creating === 'file' ? '文件名' : '文件夹名'"
        @keydown.enter="confirmCreate"
        @keydown.escape="cancelCreate"
        @blur="cancelCreate"
      />
    </div>

    <!-- File tree -->
    <div v-if="entries.length === 0 && !creating" class="flex flex-1 flex-col items-center justify-center gap-3 text-muted-foreground">
      <FolderOpenIcon class="size-8 text-muted-foreground/50" />
      <p class="text-sm">工作区为空</p>
    </div>
    <div v-else class="flex-1 overflow-y-auto py-1">
      <FileTreeItem
        v-for="entry in entries"
        :key="entry.relative_path"
        :entry="entry"
        :depth="0"
        :selected-path="selectedPath"
        :renaming-path="renamingPath"
        @select="emit('select', $event)"
        @contextmenu="handleContextmenu"
        @confirm-rename="handleConfirmRename"
        @cancel-rename="handleCancelRename"
      />
    </div>

    <!-- Context menu -->
    <ContextMenu
      :visible="menuVisible"
      :x="menuX"
      :y="menuY"
      @close="closeMenu"
    >
      <button
        class="flex w-full items-center gap-2 px-3 py-1.5 text-sm text-foreground transition-colors hover:bg-muted"
        @click="handleRename"
      >
        <PencilIcon class="size-3.5" />
        重命名
      </button>
      <button
        class="flex w-full items-center gap-2 px-3 py-1.5 text-sm text-destructive transition-colors hover:bg-destructive/10"
        @click="handleDelete"
      >
        <Trash2Icon class="size-3.5" />
        删除
      </button>
    </ContextMenu>
  </div>
</template>
