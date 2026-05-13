<script setup lang="ts">
import { computed, shallowRef } from "vue";
import { cn } from "@/lib/utils";
import { getInitials, formatRelativeTime } from "@/lib/formatters";
import { Trash2Icon } from "lucide-vue-next";
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuTrigger,
} from "@/components/ui/dropdown-menu";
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

const isOpen = shallowRef(false);

let longPressTimer: ReturnType<typeof setTimeout> | null = null;
const LONG_PRESS_DURATION = 300;

function handleContextMenu(e: MouseEvent) {
  e.preventDefault();
  isOpen.value = true;
}

function handleTouchStart() {
  longPressTimer = setTimeout(() => {
    isOpen.value = true;
  }, LONG_PRESS_DURATION);
}

function handleTouchEnd() {
  if (longPressTimer) {
    clearTimeout(longPressTimer);
    longPressTimer = null;
  }
}

function handleDelete() {
  emit("delete", props.session.id);
  isOpen.value = false;
}
</script>

<template>
  <DropdownMenu v-model:open="isOpen">
    <DropdownMenuTrigger as-child>
      <div
        :class="
          cn(
            'group flex cursor-pointer items-center gap-3 rounded-xl px-3 py-2.5 transition-colors',
            active ? 'bg-primary/10 text-primary' : 'text-foreground hover:bg-muted'
          )
        "
        @click="emit('select', session.id)"
        @contextmenu="handleContextMenu"
        @touchstart.passive="handleTouchStart"
        @touchend="handleTouchEnd"
        @touchcancel="handleTouchEnd"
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
    </DropdownMenuTrigger>

    <DropdownMenuContent :side-offset="4">
      <DropdownMenuItem variant="destructive" @click="handleDelete">
        <Trash2Icon class="size-4" />
        <span>删除会话</span>
      </DropdownMenuItem>
    </DropdownMenuContent>
  </DropdownMenu>
</template>
