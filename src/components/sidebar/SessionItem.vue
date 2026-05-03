<script setup lang="ts">
import { ref, onMounted, onUnmounted } from "vue";
import Avatar from "../common/Avatar.vue";
import type { Session } from "../../types";

defineProps<{
  session: Session;
  active: boolean;
}>();

const emit = defineEmits<{
  select: [];
  delete: [];
}>();

const menuX = ref(0);
const menuY = ref(0);
const showMenu = ref(false);

function onContextMenu(e: MouseEvent) {
  e.preventDefault();
  menuX.value = e.clientX;
  menuY.value = e.clientY;
  showMenu.value = true;
}

function closeMenu() {
  showMenu.value = false;
}

function handleDelete() {
  closeMenu();
  emit("delete");
}

function formatTime(dateStr: string): string {
  const date = new Date(dateStr);
  const now = new Date();
  const diff = now.getTime() - date.getTime();
  if (diff < 60000) return "刚刚";
  if (diff < 3600000) return `${Math.floor(diff / 60000)}分钟前`;
  if (diff < 86400000) return `${Math.floor(diff / 3600000)}小时前`;
  return `${date.getMonth() + 1}/${date.getDate()}`;
}

onMounted(() => {
  document.addEventListener("click", closeMenu);
});
onUnmounted(() => {
  document.removeEventListener("click", closeMenu);
});
</script>

<template>
  <div
    class="flex items-center gap-3 px-3 py-2.5 rounded-lg cursor-pointer transition-colors"
    :class="active ? 'bg-emerald-50' : 'hover:bg-gray-50'"
    @click="emit('select')"
    @contextmenu="onContextMenu"
  >
    <Avatar :name="session.title" size="sm" />
    <div class="flex-1 min-w-0">
      <div class="flex items-center justify-between">
        <span class="text-sm font-medium text-gray-900 truncate">{{ session.title }}</span>
        <span class="text-xs text-gray-400 shrink-0 ml-2">{{ formatTime(session.updated_at) }}</span>
      </div>
      <p v-if="session.last_message_preview" class="text-xs text-gray-500 truncate mt-0.5">
        {{ session.last_message_preview }}
      </p>
    </div>

    <!-- Context menu -->
    <Teleport to="body">
      <div
        v-if="showMenu"
        class="fixed z-[100] bg-white rounded-lg shadow-lg border border-gray-200 py-1 min-w-[120px]"
        :style="{ left: menuX + 'px', top: menuY + 'px' }"
      >
        <button
          class="w-full text-left px-3 py-1.5 text-sm text-red-600 hover:bg-red-50 transition-colors"
          @click.stop="handleDelete"
        >
          删除会话
        </button>
      </div>
    </Teleport>
  </div>
</template>
