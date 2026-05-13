<script setup lang="ts">
import type { ToolActivity } from "@/types";
import { Loader2Icon, CheckCircleIcon, XCircleIcon } from "lucide-vue-next";

defineProps<{
  activity: ToolActivity;
}>();
</script>

<template>
  <div class="flex items-start gap-3 rounded-xl border border-border bg-card px-4 py-3">
    <div class="mt-0.5">
      <Loader2Icon v-if="activity.status === 'running'" class="size-4 animate-spin text-primary" />
      <CheckCircleIcon v-else-if="!activity.isError" class="size-4 text-green-500" />
      <XCircleIcon v-else class="size-4 text-destructive" />
    </div>
    <div class="min-w-0 flex-1">
      <p class="text-sm font-medium text-foreground">{{ activity.toolName }}</p>
      <p v-if="activity.arguments" class="mt-1 truncate text-xs text-muted-foreground">
        {{ activity.arguments }}
      </p>
    </div>
  </div>
</template>
