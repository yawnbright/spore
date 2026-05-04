<script setup lang="ts">
import { useTemplateRef, watch } from "vue";

const props = defineProps<{
  visible: boolean;
  x: number;
  y: number;
}>();

const emit = defineEmits<{
  close: [];
}>();

const menuRef = useTemplateRef<HTMLDivElement>("menu");

watch(
  () => props.visible,
  async (visible) => {
    if (!visible) return;
    // Wait for DOM update, then adjust position if overflowing
    await new Promise((r) => requestAnimationFrame(r));
    const el = menuRef.value;
    if (!el) return;
    const rect = el.getBoundingClientRect();
    if (rect.right > window.innerWidth) {
      el.style.left = `${props.x - rect.width}px`;
    }
    if (rect.bottom > window.innerHeight) {
      el.style.top = `${props.y - rect.height}px`;
    }
  },
);

function handleClickOutside(e: MouseEvent) {
  if (menuRef.value && !menuRef.value.contains(e.target as Node)) {
    emit("close");
  }
}

function handleKeydown(e: KeyboardEvent) {
  if (e.key === "Escape") emit("close");
}
</script>

<template>
  <Teleport to="body">
    <div
      v-if="visible"
      class="fixed inset-0 z-50"
      @contextmenu.prevent="emit('close')"
      @mousedown="handleClickOutside"
      @keydown="handleKeydown"
    >
      <div
        ref="menu"
        class="min-w-36 rounded-xl border border-border bg-card py-1.5 shadow-lg"
        :style="{ position: 'fixed', left: `${x}px`, top: `${y}px` }"
      >
        <slot />
      </div>
    </div>
  </Teleport>
</template>
