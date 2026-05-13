import { ref, shallowRef, readonly, computed, type Ref } from "vue";
import { invoke } from "@tauri-apps/api/core";
import type { FileEntry } from "@/types";

interface UseWorkspaceReturn {
  fileTree: Ref<readonly FileEntry[]>;
  selectedPath: Readonly<Ref<string | null>>;
  fileContent: Readonly<Ref<string>>;
  isDirty: Readonly<Ref<boolean>>;
  isLoading: Readonly<Ref<boolean>>;
  isSelectedDir: Readonly<Ref<boolean>>;
  loadTree: (agentId: string) => Promise<void>;
  selectFile: (path: string) => Promise<void>;
  selectPath: (path: string) => void;
  updateContent: (content: string) => void;
  saveFile: () => Promise<void>;
  createFile: (path: string) => Promise<void>;
  createDirectory: (path: string) => Promise<void>;
  deleteItem: (path: string) => Promise<void>;
  renameItem: (oldPath: string, newPath: string) => Promise<void>;
  isPathDirectory: (path: string) => boolean;
  getParentPath: (path: string | null) => string;
  getCreatePath: () => string;
}

export function useWorkspace(): UseWorkspaceReturn {
  const currentAgentId = shallowRef<string | null>(null);
  const fileTree = ref<FileEntry[]>([]);
  const selectedPath = shallowRef<string | null>(null);
  const fileContent = shallowRef("");
  const isDirty = shallowRef(false);
  const isLoading = shallowRef(false);

  function isPathDirectory(path: string): boolean {
    const check = (items: FileEntry[] | readonly FileEntry[]): boolean => {
      for (const item of items) {
        if (item.relative_path === path) return item.is_directory;
        if (item.children && check(item.children)) return true;
      }
      return false;
    };
    return check(fileTree.value);
  }

  const isSelectedDir = computed(() => {
    if (!selectedPath.value) return false;
    return isPathDirectory(selectedPath.value);
  });

  function getParentPath(path: string | null): string {
    if (!path) return "";
    const parts = path.split("/");
    parts.pop();
    return parts.join("/");
  }

  function getCreatePath(): string {
    if (!selectedPath.value) return "";
    if (isPathDirectory(selectedPath.value)) {
      return selectedPath.value;
    }
    return getParentPath(selectedPath.value);
  }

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

  function selectPath(path: string) {
    selectedPath.value = path;
    fileContent.value = "";
    isDirty.value = false;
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
    isSelectedDir: readonly(isSelectedDir),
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
  };
}
