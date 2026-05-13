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
  MoreVerticalIcon,
  PencilIcon,
  TrashIcon,
} from "lucide-vue-next";
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuSeparator,
  DropdownMenuTrigger,
} from "@/components/ui/dropdown-menu";
import type { FileEntry } from "@/types";

const props = defineProps<{
  entry: FileEntry;
  depth: number;
  selectedPath: string | null;
}>();

const emit = defineEmits<{
  select: [path: string];
  rename: [path: string];
  delete: [path: string];
}>();

const isExpanded = shallowRef(false);
const isHovered = shallowRef(false);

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
  }
  emit("select", props.entry.relative_path);
}
</script>

<template>
  <div
    @mouseenter="isHovered = true"
    @mouseleave="isHovered = false"
  >
    <div
      :class="[
        'group flex w-full items-center rounded-lg text-left text-sm transition-colors',
        isSelected
          ? 'bg-primary/10 text-primary'
          : 'text-foreground hover:bg-muted',
      ]"
      :style="{ paddingLeft: `${depth * 16 + 8}px` }"
    >
      <button
        class="flex flex-1 items-center gap-1.5 px-2 py-1"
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

      <DropdownMenu>
        <DropdownMenuTrigger as-child>
          <button
            class="mr-1 flex size-6 shrink-0 items-center justify-center rounded opacity-0 transition-opacity hover:bg-muted group-hover:opacity-100"
            :class="{ 'opacity-100': isHovered }"
            @click.stop
          >
            <MoreVerticalIcon class="size-3.5 text-muted-foreground" />
          </button>
        </DropdownMenuTrigger>
        <DropdownMenuContent align="end" :side-offset="4">
          <DropdownMenuItem @click="emit('rename', entry.relative_path)">
            <PencilIcon class="mr-2 size-4" />
            重命名
          </DropdownMenuItem>
          <DropdownMenuSeparator />
          <DropdownMenuItem
            class="text-destructive focus:text-destructive"
            @click="emit('delete', entry.relative_path)"
          >
            <TrashIcon class="mr-2 size-4" />
            删除
          </DropdownMenuItem>
        </DropdownMenuContent>
      </DropdownMenu>
    </div>

    <div v-if="entry.is_directory && isExpanded && entry.children">
      <FileTreeItem
        v-for="child in entry.children"
        :key="child.relative_path"
        :entry="child"
        :depth="depth + 1"
        :selected-path="selectedPath"
        @select="emit('select', $event)"
        @rename="emit('rename', $event)"
        @delete="emit('delete', $event)"
      />
    </div>
  </div>
</template>
