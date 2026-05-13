<script setup lang="ts">
import { ref, watch, nextTick } from "vue";

const props = defineProps<{
  open: boolean;
  title: string;
  placeholder?: string;
  defaultValue?: string;
}>();

const emit = defineEmits<{
  confirm: [value: string];
  cancel: [];
}>();

const inputValue = ref("");
const inputRef = ref<HTMLInputElement | null>(null);

watch(
  () => props.open,
  (isOpen) => {
    if (isOpen) {
      inputValue.value = props.defaultValue || "";
      nextTick(() => inputRef.value?.focus());
    }
  }
);

function handleConfirm() {
  const value = inputValue.value.trim();
  if (value) {
    emit("confirm", value);
  }
}

function handleCancel() {
  emit("cancel");
}

function handleKeydown(event: KeyboardEvent) {
  if (event.key === "Enter") {
    handleConfirm();
  } else if (event.key === "Escape") {
    handleCancel();
  }
}
</script>

<template>
  <Teleport to="body">
    <Transition
      enter-active-class="transition ease-out duration-150"
      enter-from-class="opacity-0"
      enter-to-class="opacity-100"
      leave-active-class="transition ease-in duration-100"
      leave-from-class="opacity-100"
      leave-to-class="opacity-0"
    >
      <div
        v-if="open"
        class="fixed inset-0 z-50 flex items-center justify-center bg-black/50"
        @click.self="handleCancel"
      >
        <div class="w-80 rounded-xl border border-border bg-card p-4 shadow-lg">
          <h3 class="mb-3 text-sm font-medium text-foreground">{{ title }}</h3>
          <input
            ref="inputRef"
            v-model="inputValue"
            type="text"
            class="w-full rounded-lg border border-border bg-background px-3 py-2 text-sm text-foreground outline-none focus:border-primary focus:ring-2 focus:ring-primary/10"
            :placeholder="placeholder"
            @keydown="handleKeydown"
          />
          <div class="mt-4 flex justify-end gap-2">
            <button
              class="rounded-lg px-3 py-1.5 text-sm text-muted-foreground transition-colors hover:bg-muted"
              @click="handleCancel"
            >
              取消
            </button>
            <button
              class="rounded-lg bg-primary px-3 py-1.5 text-sm text-primary-foreground transition-colors hover:bg-primary/90"
              :disabled="!inputValue.trim()"
              @click="handleConfirm"
            >
              确认
            </button>
          </div>
        </div>
      </div>
    </Transition>
  </Teleport>
</template>
