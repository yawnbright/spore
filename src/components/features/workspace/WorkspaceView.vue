<script setup lang="ts">
import { ref, onMounted, computed } from "vue";
import { invoke } from "@tauri-apps/api/core";
import {
  ChevronLeftIcon,
  FolderIcon,
  FilePlusIcon,
  FolderPlusIcon,
} from "lucide-vue-next";
import { useWorkspace } from "@/composables/useWorkspace";
import FileTree from "./FileTree.vue";
import FileEditor from "./FileEditor.vue";
import CreateItemDialog from "./CreateItemDialog.vue";
import ConfirmDialog from "@/components/features/common/ConfirmDialog.vue";
import type { Agent } from "@/types";

const props = defineProps<{
  agentId: string;
}>();

const emit = defineEmits<{
  back: [];
}>();

const agent = ref<Agent | null>(null);

const {
  fileTree,
  selectedPath,
  fileContent,
  isDirty,
  isSelectedDir,
  loadTree,
  selectFile,
  selectPath,
  updateContent,
  saveFile,
  createFile,
  createDirectory,
  deleteItem,
  renameItem,
  isPathDirectory,
  getParentPath,
  getCreatePath,
} = useWorkspace();

// Create dialog state
const createDialogOpen = ref(false);
const createDialogType = ref<"file" | "directory">("file");
const createDialogTitle = computed(() =>
  createDialogType.value === "file" ? "新建文件" : "新建文件夹"
);
const createDialogPlaceholder = computed(() =>
  createDialogType.value === "file" ? "请输入文件名" : "请输入文件夹名"
);

// Rename dialog state
const renameDialogOpen = ref(false);
const renameTargetPath = ref<string | null>(null);
const renameDefaultValue = computed(() => {
  if (!renameTargetPath.value) return "";
  return renameTargetPath.value.split("/").pop() || "";
});

// Delete dialog state
const deleteDialogOpen = ref(false);
const deleteTargetPath = ref<string | null>(null);
const deleteTargetName = computed(() => {
  if (!deleteTargetPath.value) return "";
  return deleteTargetPath.value.split("/").pop() || "";
});

async function loadAgent() {
  try {
    agent.value = await invoke("get_agent", { id: props.agentId });
  } catch (e) {
    console.error("Failed to load agent:", e);
  }
}

function handleSelect(path: string) {
  if (isPathDirectory(path)) {
    selectPath(path);
  } else {
    selectFile(path);
  }
}

function openCreateDialog(type: "file" | "directory") {
  createDialogType.value = type;
  createDialogOpen.value = true;
}

async function handleCreate(name: string) {
  const basePath = getCreatePath();
  const fullPath = basePath ? `${basePath}/${name}` : name;

  try {
    if (createDialogType.value === "file") {
      await createFile(fullPath);
    } else {
      await createDirectory(fullPath);
    }
  } catch (e) {
    console.error("Failed to create item:", e);
  }

  createDialogOpen.value = false;
}

function handleRename(path: string) {
  renameTargetPath.value = path;
  renameDialogOpen.value = true;
}

async function handleRenameConfirm(newName: string) {
  if (!renameTargetPath.value) return;

  const parentPath = getParentPath(renameTargetPath.value);
  const newPath = parentPath ? `${parentPath}/${newName}` : newName;

  try {
    await renameItem(renameTargetPath.value, newPath);
  } catch (e) {
    console.error("Failed to rename item:", e);
  }

  renameDialogOpen.value = false;
  renameTargetPath.value = null;
}

function handleDelete(path: string) {
  deleteTargetPath.value = path;
  deleteDialogOpen.value = true;
}

async function handleDeleteConfirm() {
  if (!deleteTargetPath.value) return;

  try {
    await deleteItem(deleteTargetPath.value);
  } catch (e) {
    console.error("Failed to delete item:", e);
  }

  deleteDialogOpen.value = false;
  deleteTargetPath.value = null;
}

onMounted(() => {
  loadAgent();
  loadTree(props.agentId);
});
</script>

<template>
  <div class="flex h-full flex-col bg-background">
    <header class="flex items-center gap-3 border-b border-border bg-card px-6 py-3.5">
      <button
        class="flex size-9 items-center justify-center rounded-xl text-muted-foreground transition-colors hover:bg-muted hover:text-foreground"
        @click="emit('back')"
      >
        <ChevronLeftIcon class="size-5" />
      </button>
      <div class="flex min-w-0 flex-1 items-center gap-3">
        <div class="flex size-8 items-center justify-center rounded-lg bg-primary/10 text-primary">
          <FolderIcon class="size-4" />
        </div>
        <div class="min-w-0">
          <h1 class="truncate text-base font-semibold text-foreground">
            {{ agent?.nickname || agent?.name || "工作区" }}
          </h1>
          <p class="truncate text-xs text-muted-foreground">工作区文件</p>
        </div>
      </div>
      <div class="flex items-center gap-1">
        <button
          class="flex size-8 items-center justify-center rounded-lg text-muted-foreground transition-colors hover:bg-muted hover:text-foreground"
          title="新建文件"
          @click="openCreateDialog('file')"
        >
          <FilePlusIcon class="size-4" />
        </button>
        <button
          class="flex size-8 items-center justify-center rounded-lg text-muted-foreground transition-colors hover:bg-muted hover:text-foreground"
          title="新建文件夹"
          @click="openCreateDialog('directory')"
        >
          <FolderPlusIcon class="size-4" />
        </button>
      </div>
    </header>

    <div class="flex flex-1 overflow-hidden">
      <div class="w-60 shrink-0 border-r border-border bg-card">
        <FileTree
          :entries="fileTree"
          :selected-path="selectedPath"
          @select="handleSelect"
          @rename="handleRename"
          @delete="handleDelete"
        />
      </div>

      <div class="flex-1 overflow-hidden">
        <template v-if="isSelectedDir">
          <div class="flex h-full flex-col items-center justify-center gap-3 text-muted-foreground">
            <FolderIcon class="size-10 text-muted-foreground/50" />
            <div class="text-center">
              <p class="text-sm font-medium text-foreground">{{ selectedPath?.split('/').pop() }}</p>
              <p class="mt-1 text-xs">文件夹已选中，可在其中创建新文件</p>
            </div>
          </div>
        </template>
        <FileEditor
          v-else
          :content="fileContent"
          :file-path="selectedPath"
          :is-dirty="isDirty"
          :agent-dir="agent?.agent_dir ?? null"
          @update:content="updateContent"
          @save="saveFile"
        />
      </div>
    </div>

    <CreateItemDialog
      :open="createDialogOpen"
      :title="createDialogTitle"
      :placeholder="createDialogPlaceholder"
      @confirm="handleCreate"
      @cancel="createDialogOpen = false"
    />

    <CreateItemDialog
      :open="renameDialogOpen"
      title="重命名"
      placeholder="请输入新名称"
      :default-value="renameDefaultValue"
      @confirm="handleRenameConfirm"
      @cancel="renameDialogOpen = false"
    />

    <ConfirmDialog
      :open="deleteDialogOpen"
      title="确认删除"
      :message="`确定要删除「${deleteTargetName}」吗？此操作不可撤销。`"
      confirm-text="删除"
      :destructive="true"
      @confirm="handleDeleteConfirm"
      @cancel="deleteDialogOpen = false"
    />
  </div>
</template>
