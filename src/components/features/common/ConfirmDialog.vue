<script setup lang="ts">
defineProps<{
  open: boolean;
  title?: string;
  message: string;
  confirmText?: string;
  cancelText?: string;
  destructive?: boolean;
}>();

const emit = defineEmits<{
  confirm: [];
  cancel: [];
}>();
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
        @click.self="emit('cancel')"
      >
        <div class="mx-4 w-80 rounded-xl border border-border bg-card p-4 shadow-lg">
          <h3 class="mb-2 text-sm font-medium text-foreground">{{ title || "确认" }}</h3>
          <p class="text-sm text-muted-foreground">{{ message }}</p>
          <div class="mt-4 flex justify-end gap-2">
            <button
              class="rounded-lg px-3 py-1.5 text-sm text-muted-foreground transition-colors hover:bg-muted"
              @click="emit('cancel')"
            >
              {{ cancelText || "取消" }}
            </button>
            <button
              :class="[
                'rounded-lg px-3 py-1.5 text-sm transition-colors',
                destructive
                  ? 'bg-destructive text-destructive-foreground hover:bg-destructive/90'
                  : 'bg-primary text-primary-foreground hover:bg-primary/90',
              ]"
              @click="emit('confirm')"
            >
              {{ confirmText || "确认" }}
            </button>
          </div>
        </div>
      </div>
    </Transition>
  </Teleport>
</template>
