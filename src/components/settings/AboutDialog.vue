<script setup lang="ts">
import {
  Dialog,
  DialogContent,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";

defineProps<{
  show: boolean;
}>();

const emit = defineEmits<{
  close: [];
}>();
</script>

<template>
  <Dialog :open="show" @update:open="(v: boolean) => { if (!v) emit('close') }">
    <DialogContent>
      <DialogHeader>
        <DialogTitle>关于 Spore</DialogTitle>
      </DialogHeader>
      <div class="space-y-3 text-center">
        <div
          class="mx-auto flex size-16 items-center justify-center rounded-2xl bg-primary text-2xl font-bold text-primary-foreground"
        >
          S
        </div>
        <div>
          <h3 class="text-lg font-semibold text-foreground">Spore</h3>
          <p class="text-sm text-muted-foreground">v0.1.0</p>
        </div>
        <p class="text-sm text-muted-foreground">
          一个 Agent 平台，让 AI 不只是聊天。
        </p>
      </div>
    </DialogContent>
  </Dialog>
</template>
