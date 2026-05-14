<script setup lang="ts">
import { computed } from "vue";
import { cn } from "@/lib/utils";
import { getInitials, formatRelativeTime } from "@/lib/formatters";
import { Trash2Icon } from "lucide-vue-next";
import {
  ContextMenu,
  ContextMenuContent,
  ContextMenuItem,
  ContextMenuTrigger,
} from "@/components/ui/context-menu";
import type { Session } from "@/types";

const props = defineProps<{
  session: Session;
  active?: boolean;
}>();

const emit = defineEmits<{
  select: [id: string];
  delete: [id: string];
}>();

const initials = computed(() => getInitials(props.session.title));
const timeLabel = computed(() => formatRelativeTime(props.session.updated_at));
</script>

<template>
  <ContextMenu>
    <ContextMenuTrigger as-child>
      <div
        :class="
          cn(
            'group flex cursor-pointer items-center gap-3 rounded-xl px-3 py-2.5 transition-colors',
            active ? 'bg-primary/10 text-primary' : 'text-foreground hover:bg-muted'
          )
        "
        @click="emit('select', session.id)"
      >
        <div
          :class="
            cn(
              'flex size-9 shrink-0 items-center justify-center rounded-full text-xs font-medium',
              active ? 'bg-primary text-primary-foreground' : 'bg-muted text-muted-foreground'
            )
          "
        >
          {{ initials }}
        </div>
        <div class="min-w-0 flex-1">
          <div class="flex items-center justify-between">
            <p class="truncate text-sm font-medium">{{ session.title || "未命名的会话" }}</p>
            <span class="text-xs text-muted-foreground">{{ timeLabel }}</span>
          </div>
          <p class="truncate text-xs text-muted-foreground">
            {{ session.last_message_preview || "暂无消息" }}
          </p>
        </div>
      </div>
    </ContextMenuTrigger>

    <ContextMenuContent :side-offset="4">
      <ContextMenuItem variant="destructive" @click="emit('delete', session.id)">
        <Trash2Icon class="size-4" />
        <span>删除会话</span>
      </ContextMenuItem>
    </ContextMenuContent>
  </ContextMenu>
</template>
