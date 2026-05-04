<script setup lang="ts">
import { Trash2Icon } from "lucide-vue-next";
import { cn } from "@/lib/utils";
import type { Session } from "@/types";

defineProps<{
  session: Session;
  active: boolean;
}>();

const emit = defineEmits<{
  select: [];
  delete: [];
}>();

function formatTime(dateStr: string): string {
  const date = new Date(dateStr);
  const now = new Date();
  const diff = now.getTime() - date.getTime();
  if (diff < 60000) return "刚刚";
  if (diff < 3600000) return `${Math.floor(diff / 60000)}分钟前`;
  if (diff < 86400000) return `${Math.floor(diff / 3600000)}小时前`;
  if (diff < 604800000) return `${Math.floor(diff / 86400000)}天前`;
  return `${date.getMonth() + 1}/${date.getDate()}`;
}
</script>

<template>
  <div
    :class="
      cn(
        'group flex cursor-pointer items-center gap-3 rounded-lg px-3 py-2.5 transition-all duration-200',
        active 
          ? 'bg-primary/10' 
          : 'hover:bg-muted'
      )
    "
    @click="emit('select')"
  >
    <!-- Avatar -->
    <div
      :class="
        cn(
          'flex size-9 shrink-0 items-center justify-center rounded-full text-xs font-medium transition-colors',
          active 
            ? 'bg-primary text-primary-foreground' 
            : 'bg-muted text-muted-foreground group-hover:bg-primary/10 group-hover:text-primary'
        )
      "
    >
      {{ session.title?.charAt(0) || "?" }}
    </div>
    
    <!-- Content -->
    <div class="min-w-0 flex-1">
      <div class="flex items-center justify-between gap-2">
        <span 
          :class="
            cn(
              'truncate text-sm font-medium',
              active ? 'text-foreground' : 'text-foreground'
            )
          "
        >
          {{ session.title }}
        </span>
        <span class="shrink-0 text-[11px] text-muted-foreground">
          {{ formatTime(session.updated_at) }}
        </span>
      </div>
      <p
        v-if="session.last_message_preview"
        class="mt-0.5 truncate text-xs text-muted-foreground"
      >
        {{ session.last_message_preview }}
      </p>
    </div>
    
    <!-- Delete button -->
    <button
      :class="
        cn(
          'flex size-7 shrink-0 items-center justify-center rounded-lg text-muted-foreground opacity-0 transition-all duration-200',
          'hover:bg-destructive/10 hover:text-destructive',
          'group-hover:opacity-100'
        )
      "
      title="删除会话"
      @click.stop="emit('delete')"
    >
      <Trash2Icon class="size-3.5" />
    </button>
  </div>
</template>
