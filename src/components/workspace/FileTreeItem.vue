<script setup lang="ts">
import { shallowRef, computed } from "vue";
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
}>();

const emit = defineEmits<{
  select: [path: string];
}>();

const isExpanded = shallowRef(false);

const isSelected = computed(() => props.selectedPath === props.entry.relative_path);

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
</script>

<template>
  <div>
    <button
      :class="[
        'flex w-full items-center gap-1.5 rounded-lg px-2 py-1 text-left text-sm transition-colors',
        isSelected
          ? 'bg-primary/10 text-primary'
          : 'text-foreground hover:bg-muted',
      ]"
      :style="{ paddingLeft: `${depth * 16 + 8}px` }"
      @click="handleClick"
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
        @select="emit('select', $event)"
      />
    </div>
  </div>
</template>
