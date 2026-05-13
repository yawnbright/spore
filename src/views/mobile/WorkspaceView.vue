<script setup lang="ts">
import { ref, computed, onMounted, shallowRef, defineComponent, h, type PropType } from "vue";
import { useRoute } from "vue-router";
import { invoke } from "@tauri-apps/api/core";
import { useMobileNavigation } from "@/composables/useMobileNavigation";
import { useWorkspace } from "@/composables/useWorkspace";
import CreateItemDialog from "@/components/features/workspace/CreateItemDialog.vue";
import FileEditor from "@/components/features/workspace/FileEditor.vue";
import ConfirmDialog from "@/components/features/common/ConfirmDialog.vue";
import {
  ArrowLeftIcon,
  FolderIcon,
  FolderOpenIcon,
  FileIcon,
  FileCodeIcon,
  FileJsonIcon,
  FileTextIcon,
  ChevronRightIcon,
  ChevronDownIcon,
  SaveIcon,
  FilePlusIcon,
  FolderPlusIcon,
  PencilIcon,
  TrashIcon,
} from "lucide-vue-next";
import type { FileEntry } from "@/types";

const route = useRoute();
const { goBack } = useMobileNavigation();

const agentId = route.params.agentId as string;
const agent = ref<{ name: string; nickname?: string } | null>(null);
const showFileTree = shallowRef(true);

const {
  fileTree,
  selectedPath,
  fileContent,
  isDirty,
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

// Action sheet state
const actionSheetOpen = ref(false);
const actionSheetTarget = ref<string | null>(null);
const actionSheetTargetName = computed(() => {
  if (!actionSheetTarget.value) return "";
  return actionSheetTarget.value.split("/").pop() || "";
});

// Rename dialog state
const renameDialogOpen = ref(false);
const renameDefaultValue = computed(() => actionSheetTargetName.value);

// Delete dialog state
const deleteDialogOpen = ref(false);

async function loadAgent() {
  try {
    agent.value = await invoke("get_agent", { id: agentId });
  } catch (e) {
    console.error("Failed to load agent:", e);
  }
}

function handleSelectFile(path: string) {
  if (isPathDirectory(path)) {
    selectPath(path);
  } else {
    selectFile(path);
    showFileTree.value = false;
  }
}

function handleBack() {
  if (!showFileTree.value && selectedPath.value) {
    showFileTree.value = true;
  } else {
    goBack();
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

function handleLongPress(path: string) {
  actionSheetTarget.value = path;
  actionSheetOpen.value = true;
}

function handleRename() {
  actionSheetOpen.value = false;
  renameDialogOpen.value = true;
}

async function handleRenameConfirm(newName: string) {
  if (!actionSheetTarget.value) return;

  const parentPath = getParentPath(actionSheetTarget.value);
  const newPath = parentPath ? `${parentPath}/${newName}` : newName;

  try {
    await renameItem(actionSheetTarget.value, newPath);
  } catch (e) {
    console.error("Failed to rename item:", e);
  }

  renameDialogOpen.value = false;
  actionSheetTarget.value = null;
}

function handleDelete() {
  actionSheetOpen.value = false;
  deleteDialogOpen.value = true;
}

async function handleDeleteConfirm() {
  if (!actionSheetTarget.value) return;

  try {
    await deleteItem(actionSheetTarget.value);
  } catch (e) {
    console.error("Failed to delete item:", e);
  }

  deleteDialogOpen.value = false;
  actionSheetTarget.value = null;
}

// Mobile FileTreeNode component with long press support
const FileTreeNode = defineComponent({
  name: "FileTreeNode",
  props: {
    entry: {
      type: Object as PropType<FileEntry>,
      required: true,
    },
    depth: {
      type: Number,
      required: true,
    },
    selectedPath: {
      type: String as PropType<string | null>,
      default: null,
    },
  },
  emits: ["select", "longpress"],
  setup(props, { emit }) {
    const isExpanded = ref(false);
    let longPressTimer: ReturnType<typeof setTimeout> | null = null;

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

    function handleTouchStart() {
      longPressTimer = setTimeout(() => {
        emit("longpress", props.entry.relative_path);
        longPressTimer = null;
      }, 500);
    }

    function handleTouchEnd() {
      if (longPressTimer) {
        clearTimeout(longPressTimer);
        longPressTimer = null;
      }
    }

    return (): ReturnType<typeof h> => {
      const children = [];

      children.push(
        h(
          "button",
          {
            class: [
              "flex w-full items-center gap-2 rounded-lg px-4 py-2.5 text-left text-sm transition-colors",
              isSelected.value
                ? "bg-primary/10 text-primary"
                : "text-foreground active:bg-muted",
            ],
            style: { paddingLeft: `${props.depth * 16 + 16}px` },
            onClick: handleClick,
            onTouchstart: handleTouchStart,
            onTouchend: handleTouchEnd,
            onTouchcancel: handleTouchEnd,
          },
          [
            props.entry.is_directory
              ? isExpanded.value
                ? h(ChevronDownIcon, { class: "size-4 shrink-0 text-muted-foreground" })
                : h(ChevronRightIcon, { class: "size-4 shrink-0 text-muted-foreground" })
              : h("span", { class: "size-4 shrink-0" }),
            props.entry.is_directory
              ? isExpanded.value
                ? h(FolderOpenIcon, { class: "size-4 shrink-0 text-muted-foreground" })
                : h(FolderIcon, { class: "size-4 shrink-0 text-muted-foreground" })
              : h(fileIcon.value || FileIcon, { class: "size-4 shrink-0 text-muted-foreground" }),
            h("span", { class: "truncate" }, props.entry.name),
          ]
        )
      );

      if (props.entry.is_directory && isExpanded.value && props.entry.children) {
        for (const child of props.entry.children) {
          children.push(
            h(FileTreeNode, {
              key: child.relative_path,
              entry: child,
              depth: props.depth + 1,
              selectedPath: props.selectedPath,
              onSelect: (path: string) => emit("select", path),
              onLongpress: (path: string) => emit("longpress", path),
            })
          );
        }
      }

      return h("div", null, children);
    };
  },
});

onMounted(() => {
  loadAgent();
  loadTree(agentId);
});
</script>

<template>
  <div class="flex h-full flex-col bg-background">
    <header class="flex items-center gap-3 border-b border-border bg-card px-4 py-3 pt-safe">
      <button
        class="flex size-10 items-center justify-center rounded-xl text-muted-foreground transition-colors hover:bg-muted"
        @click="handleBack"
      >
        <ArrowLeftIcon class="size-5" />
      </button>
      <div class="flex min-w-0 flex-1 items-center gap-3">
        <div class="flex size-8 items-center justify-center rounded-lg bg-primary/10 text-primary">
          <FolderIcon class="size-4" />
        </div>
        <div class="min-w-0">
          <h1 class="truncate text-base font-semibold text-foreground">
            {{ agent?.nickname || agent?.name || "工作区" }}
          </h1>
          <p class="truncate text-xs text-muted-foreground">
            {{ showFileTree ? "工作区文件" : selectedPath?.split('/').pop() }}
          </p>
        </div>
      </div>
      <div class="flex items-center gap-1">
        <button
          v-if="showFileTree"
          class="flex size-9 items-center justify-center rounded-lg text-muted-foreground transition-colors hover:bg-muted"
          @click="openCreateDialog('file')"
        >
          <FilePlusIcon class="size-4" />
        </button>
        <button
          v-if="showFileTree"
          class="flex size-9 items-center justify-center rounded-lg text-muted-foreground transition-colors hover:bg-muted"
          @click="openCreateDialog('directory')"
        >
          <FolderPlusIcon class="size-4" />
        </button>
        <button
          v-if="!showFileTree && isDirty"
          class="flex items-center gap-1.5 rounded-lg bg-primary px-3 py-2 text-xs font-medium text-primary-foreground"
          @click="saveFile"
        >
          <SaveIcon class="size-3.5" />
          保存
        </button>
      </div>
    </header>

    <div class="flex-1 overflow-hidden">
      <!-- File Tree View -->
      <div v-if="showFileTree" class="h-full overflow-y-auto">
        <div v-if="fileTree.length === 0" class="flex flex-col items-center justify-center py-12 text-muted-foreground">
          <FolderIcon class="size-10 text-muted-foreground/50" />
          <p class="mt-3 text-sm">工作区为空</p>
        </div>
        <FileTreeNode
          v-else
          v-for="entry in fileTree"
          :key="entry.relative_path"
          :entry="entry"
          :depth="0"
          :selected-path="selectedPath"
          @select="handleSelectFile"
          @longpress="handleLongPress"
        />
      </div>

      <!-- File Editor View -->
      <div v-else class="flex h-full flex-col">
        <FileEditor
          :content="fileContent"
          :file-path="selectedPath"
          :is-dirty="isDirty"
          @update:content="updateContent"
          @save="saveFile"
        />
      </div>
    </div>

    <!-- Action Sheet -->
    <Teleport to="body">
      <Transition
        enter-active-class="transition ease-out duration-200"
        enter-from-class="opacity-0"
        enter-to-class="opacity-100"
        leave-active-class="transition ease-in duration-150"
        leave-from-class="opacity-100"
        leave-to-class="opacity-0"
      >
        <div
          v-if="actionSheetOpen"
          class="fixed inset-0 z-50 flex items-end bg-black/50"
          @click.self="actionSheetOpen = false"
        >
          <div class="w-full rounded-t-2xl bg-card p-4 pb-8">
            <div class="mb-4 text-center text-sm text-muted-foreground">
              {{ actionSheetTargetName }}
            </div>
            <div class="space-y-2">
              <button
                class="flex w-full items-center gap-3 rounded-xl p-3 text-left text-foreground transition-colors active:bg-muted"
                @click="handleRename"
              >
                <PencilIcon class="size-5 text-muted-foreground" />
                <span class="font-medium">重命名</span>
              </button>
              <button
                class="flex w-full items-center gap-3 rounded-xl p-3 text-left text-destructive transition-colors active:bg-destructive/10"
                @click="handleDelete"
              >
                <TrashIcon class="size-5" />
                <span class="font-medium">删除</span>
              </button>
            </div>
            <button
              class="mt-4 flex w-full items-center justify-center rounded-xl bg-muted p-3 font-medium text-foreground transition-colors active:bg-muted/80"
              @click="actionSheetOpen = false"
            >
              取消
            </button>
          </div>
        </div>
      </Transition>
    </Teleport>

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
      :message="`确定要删除「${actionSheetTargetName}」吗？此操作不可撤销。`"
      confirm-text="删除"
      :destructive="true"
      @confirm="handleDeleteConfirm"
      @cancel="deleteDialogOpen = false"
    />
  </div>
</template>
