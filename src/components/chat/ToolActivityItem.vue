<script setup lang="ts">
import { ref } from "vue";
import {
  Loader2Icon,
  CheckCircle2Icon,
  XCircleIcon,
  ChevronRightIcon,
  WrenchIcon,
} from "lucide-vue-next";
import { cn } from "@/lib/utils";
import type { ToolActivity } from "@/types";

defineProps<{
  activity: ToolActivity;
}>();

const expanded = ref(false);

function formatToolName(name: string): string {
  return name.replace(/_/g, " ").replace(/\b\w/g, (c) => c.toUpperCase());
}

function tryFormatJson(str: string): string {
  try {
    return JSON.stringify(JSON.parse(str), null, 2);
  } catch {
    return str;
  }
}
</script>

<template>
  <div
    :class="
      cn(
        'w-full max-w-[85%] rounded-xl border px-3 py-2 text-sm shadow-sm',
        activity.status === 'running'
          ? 'border-primary/30 bg-primary/5'
          : activity.isError
            ? 'border-destructive/30 bg-destructive/5'
            : 'border-border bg-muted/50'
      )
    "
  >
    <!-- Header row -->
    <div
      class="flex cursor-pointer items-center gap-2 select-none"
      @click="expanded = !expanded"
    >
      <!-- Status icon -->
      <Loader2Icon
        v-if="activity.status === 'running'"
        class="size-4 shrink-0 animate-spin text-primary"
      />
      <CheckCircle2Icon
        v-else-if="!activity.isError"
        class="size-4 shrink-0 text-green-500"
      />
      <XCircleIcon v-else class="size-4 shrink-0 text-destructive" />

      <!-- Tool icon + name -->
      <WrenchIcon class="size-3.5 shrink-0 text-muted-foreground" />
      <span class="font-medium text-foreground">
        {{ formatToolName(activity.toolName) }}
      </span>

      <!-- Expand toggle -->
      <ChevronRightIcon
        :class="
          cn(
            'size-3.5 shrink-0 text-muted-foreground transition-transform',
            expanded && 'rotate-90'
          )
        "
      />

      <!-- Status label -->
      <span
        v-if="activity.status === 'running'"
        class="ml-auto text-xs text-primary"
      >
        执行中...
      </span>
      <span
        v-else-if="activity.isError"
        class="ml-auto text-xs text-destructive"
      >
        失败
      </span>
      <span v-else class="ml-auto text-xs text-muted-foreground">
        完成
      </span>
    </div>

    <!-- Expanded details -->
    <div v-if="expanded" class="mt-2 space-y-2 border-t border-border/50 pt-2">
      <!-- Arguments -->
      <div v-if="activity.arguments">
        <div class="mb-1 text-xs font-medium text-muted-foreground">
          参数
        </div>
        <pre
          class="max-h-40 overflow-auto rounded-md bg-background/80 p-2 text-xs text-foreground whitespace-pre-wrap break-all"
          >{{ tryFormatJson(activity.arguments) }}</pre
        >
      </div>

      <!-- Result -->
      <div v-if="activity.result !== undefined">
        <div class="mb-1 text-xs font-medium text-muted-foreground">
          {{ activity.isError ? "错误" : "结果" }}
        </div>
        <pre
          :class="
            cn(
              'max-h-40 overflow-auto rounded-md p-2 text-xs whitespace-pre-wrap break-all',
              activity.isError
                ? 'bg-destructive/10 text-destructive'
                : 'bg-background/80 text-foreground'
            )
          "
          >{{ tryFormatJson(activity.result) }}</pre
        >
      </div>
    </div>
  </div>
</template>
