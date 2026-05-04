<script setup lang="ts">
import { ref, onMounted } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { ChevronLeftIcon, FolderIcon } from "lucide-vue-next";
import { useWorkspace } from "@/composables/useWorkspace";
import FileTree from "./FileTree.vue";
import FileEditor from "./FileEditor.vue";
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
  loadTree,
  selectFile,
  updateContent,
  saveFile,
  createFile,
  createDirectory,
  deleteItem,
  renameItem,
} = useWorkspace();

async function loadAgent() {
  try {
    agent.value = await invoke("get_agent", { id: props.agentId });
  } catch (e) {
    console.error("Failed to load agent:", e);
  }
}

onMounted(() => {
  loadAgent();
  loadTree(props.agentId);
});
</script>

<template>
  <div class="flex h-full flex-col bg-background">
    <!-- Header -->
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
    </header>

    <!-- Content: file tree + editor -->
    <div class="flex flex-1 overflow-hidden">
      <!-- File tree sidebar -->
      <div class="w-60 shrink-0 border-r border-border bg-card">
        <FileTree
          :entries="fileTree"
          :selected-path="selectedPath"
          @select="selectFile"
          @create-file="createFile"
          @create-directory="createDirectory"
          @rename-item="renameItem"
          @delete-item="deleteItem"
        />
      </div>

      <!-- Editor -->
      <div class="flex-1 overflow-hidden">
        <FileEditor
          :content="fileContent"
          :file-path="selectedPath"
          :is-dirty="isDirty"
          @update:content="updateContent"
          @save="saveFile"
        />
      </div>
    </div>
  </div>
</template>
