import { ref, shallowRef, readonly, type Ref } from "vue";
import { invoke } from "@tauri-apps/api/core";
import type { FileEntry } from "@/types";

interface UseWorkspaceReturn {
  fileTree: Ref<readonly FileEntry[]>;
  selectedPath: Readonly<Ref<string | null>>;
  fileContent: Readonly<Ref<string>>;
  isDirty: Readonly<Ref<boolean>>;
  isLoading: Readonly<Ref<boolean>>;
  loadTree: (agentId: string) => Promise<void>;
  selectFile: (path: string) => Promise<void>;
  updateContent: (content: string) => void;
  saveFile: () => Promise<void>;
  createFile: (path: string) => Promise<void>;
  createDirectory: (path: string) => Promise<void>;
  deleteItem: (path: string) => Promise<void>;
  renameItem: (oldPath: string, newPath: string) => Promise<void>;
}

export function useWorkspace(): UseWorkspaceReturn {
  const currentAgentId = shallowRef<string | null>(null);
  const fileTree = ref<FileEntry[]>([]);
  const selectedPath = shallowRef<string | null>(null);
  const fileContent = shallowRef("");
  const isDirty = shallowRef(false);
  const isLoading = shallowRef(false);

  async function loadTree(agentId: string) {
    currentAgentId.value = agentId;
    isLoading.value = true;
    try {
      fileTree.value = await invoke("list_workspace_files", { agentId });
    } catch (e) {
      console.error("Failed to load workspace files:", e);
      fileTree.value = [];
    } finally {
      isLoading.value = false;
    }
  }

  async function selectFile(path: string) {
    if (isDirty.value && selectedPath.value) {
      // Auto-save before switching
      await saveFile();
    }

    selectedPath.value = path;
    isLoading.value = true;
    try {
      fileContent.value = await invoke("read_workspace_file", {
        agentId: currentAgentId.value,
        relativePath: path,
      });
      isDirty.value = false;
    } catch (e) {
      console.error("Failed to read file:", e);
      fileContent.value = "";
    } finally {
      isLoading.value = false;
    }
  }

  function updateContent(content: string) {
    fileContent.value = content;
    isDirty.value = true;
  }

  async function saveFile() {
    if (!selectedPath.value || !currentAgentId.value) return;
    try {
      await invoke("write_workspace_file", {
        agentId: currentAgentId.value,
        relativePath: selectedPath.value,
        content: fileContent.value,
      });
      isDirty.value = false;
    } catch (e) {
      console.error("Failed to save file:", e);
      throw e;
    }
  }

  async function createFile(path: string) {
    if (!currentAgentId.value) return;
    try {
      await invoke("create_workspace_item", {
        agentId: currentAgentId.value,
        relativePath: path,
        isDirectory: false,
      });
      await loadTree(currentAgentId.value);
      await selectFile(path);
    } catch (e) {
      console.error("Failed to create file:", e);
      throw e;
    }
  }

  async function createDirectory(path: string) {
    if (!currentAgentId.value) return;
    try {
      await invoke("create_workspace_item", {
        agentId: currentAgentId.value,
        relativePath: path,
        isDirectory: true,
      });
      await loadTree(currentAgentId.value);
    } catch (e) {
      console.error("Failed to create directory:", e);
      throw e;
    }
  }

  async function deleteItem(path: string) {
    if (!currentAgentId.value) return;
    try {
      await invoke("delete_workspace_item", {
        agentId: currentAgentId.value,
        relativePath: path,
      });
      if (selectedPath.value === path) {
        selectedPath.value = null;
        fileContent.value = "";
        isDirty.value = false;
      }
      await loadTree(currentAgentId.value);
    } catch (e) {
      console.error("Failed to delete item:", e);
      throw e;
    }
  }

  async function renameItem(oldPath: string, newPath: string) {
    if (!currentAgentId.value) return;
    try {
      await invoke("rename_workspace_item", {
        agentId: currentAgentId.value,
        oldPath,
        newPath,
      });
      if (selectedPath.value === oldPath) {
        selectedPath.value = newPath;
      }
      await loadTree(currentAgentId.value);
    } catch (e) {
      console.error("Failed to rename item:", e);
      throw e;
    }
  }

  return {
    fileTree: fileTree as Ref<readonly FileEntry[]>,
    selectedPath: readonly(selectedPath),
    fileContent: readonly(fileContent),
    isDirty: readonly(isDirty),
    isLoading: readonly(isLoading),
    loadTree,
    selectFile,
    updateContent,
    saveFile,
    createFile,
    createDirectory,
    deleteItem,
    renameItem,
  };
}
