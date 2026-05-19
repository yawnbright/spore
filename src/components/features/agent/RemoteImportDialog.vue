<script setup lang="ts">
import { ref } from "vue";
import { XIcon, GithubIcon, Loader2Icon } from "lucide-vue-next";

defineProps<{
  open: boolean;
}>();

const emit = defineEmits<{
  close: [];
  import: [url: string];
}>();

const url = ref("");
const isImporting = ref(false);
const error = ref("");

async function handleImport() {
  const trimmedUrl = url.value.trim();
  if (!trimmedUrl) {
    error.value = "请输入仓库地址";
    return;
  }

  // Basic validation
  if (!trimmedUrl.includes("github.com")) {
    error.value = "目前仅支持 GitHub 仓库";
    return;
  }

  error.value = "";
  isImporting.value = true;
  
  try {
    emit("import", trimmedUrl);
  } finally {
    isImporting.value = false;
  }
}

function handleClose() {
  url.value = "";
  error.value = "";
  emit("close");
}
</script>

<template>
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
        v-if="open"
        class="fixed inset-0 z-50 flex items-center justify-center bg-black/50"
        @click.self="handleClose"
      >
        <div class="mx-4 w-full max-w-md rounded-2xl bg-card p-6 shadow-lg">
          <div class="flex items-center justify-between">
            <h3 class="text-lg font-semibold text-foreground">从远程仓库导入</h3>
            <button
              class="flex size-8 items-center justify-center rounded-lg text-muted-foreground transition-colors hover:bg-muted"
              @click="handleClose"
            >
              <XIcon class="size-4" />
            </button>
          </div>

          <div class="mt-4 space-y-4">
            <div class="space-y-2">
              <label class="text-sm font-medium text-foreground">仓库地址</label>
              <div class="relative">
                <GithubIcon class="absolute left-3 top-1/2 size-4 -translate-y-1/2 text-muted-foreground" />
                <input
                  v-model="url"
                  type="text"
                  placeholder="https://github.com/owner/repo"
                  class="w-full rounded-xl border border-border bg-background py-2.5 pl-10 pr-4 text-sm text-foreground outline-none transition-colors focus:border-primary"
                  @keydown.enter="handleImport"
                />
              </div>
              <p v-if="error" class="text-xs text-destructive">{{ error }}</p>
            </div>

            <div class="rounded-lg bg-muted p-3">
              <p class="text-xs text-muted-foreground">
                输入 GitHub 仓库地址，将下载默认分支的最新代码并导入为 Agent。
              </p>
            </div>
          </div>

          <div class="mt-6 flex gap-3">
            <button
              class="flex-1 rounded-xl border border-border py-2.5 text-sm font-medium text-foreground transition-colors hover:bg-muted"
              @click="handleClose"
            >
              取消
            </button>
            <button
              class="flex flex-1 items-center justify-center gap-2 rounded-xl bg-primary py-2.5 text-sm font-medium text-primary-foreground transition-colors hover:bg-primary/90 disabled:opacity-50"
              :disabled="isImporting || !url.trim()"
              @click="handleImport"
            >
              <Loader2Icon v-if="isImporting" class="size-4 animate-spin" />
              <span>{{ isImporting ? "导入中..." : "导入" }}</span>
            </button>
          </div>
        </div>
      </div>
    </Transition>
  </Teleport>
</template>
