<script setup lang="ts">
import { FolderOpenIcon } from "lucide-vue-next";
import FileTreeItem from "./FileTreeItem.vue";
import type { FileEntry } from "@/types";

defineProps<{
  entries: readonly FileEntry[];
  selectedPath: string | null;
}>();

const emit = defineEmits<{
  select: [path: string];
  rename: [path: string];
  delete: [path: string];
}>();
</script>

<template>
  <div class="flex h-full flex-col">
    <div v-if="entries.length === 0" class="flex flex-1 flex-col items-center justify-center gap-3 text-muted-foreground">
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
        @rename="emit('rename', $event)"
        @delete="emit('delete', $event)"
      />
    </div>
  </div>
</template>
