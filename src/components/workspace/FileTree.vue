<script setup lang="ts">
import { shallowRef, useTemplateRef, nextTick } from "vue";
import { FolderOpenIcon, FilePlusIcon, FolderPlusIcon } from "lucide-vue-next";
import FileTreeItem from "./FileTreeItem.vue";
import type { FileEntry } from "@/types";

defineProps<{
  entries: readonly FileEntry[];
  selectedPath: string | null;
}>();

const emit = defineEmits<{
  select: [path: string];
  "create-file": [name: string];
  "create-directory": [name: string];
}>();

const creating = shallowRef<"file" | "directory" | null>(null);
const newName = shallowRef("");
const inputRef = useTemplateRef<HTMLInputElement>("newItemInput");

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
        @select="emit('select', $event)"
      />
    </div>
  </div>
</template>
