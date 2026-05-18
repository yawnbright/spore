<script setup lang="ts">
import { ChevronLeftIcon } from "lucide-vue-next";

const emit = defineEmits<{
  back: [];
}>();
</script>

<template>
  <div class="flex h-full flex-col bg-background">
    <header class="flex items-center gap-3 border-b border-border bg-card px-6 py-3.5">
      <button
        class="flex size-9 items-center justify-center rounded-xl text-muted-foreground transition-colors hover:bg-muted hover:text-foreground"
        @click="emit('back')"
      >
        <ChevronLeftIcon class="size-5" />
      </button>
      <h1 class="text-base font-semibold text-foreground">关于</h1>
    </header>
    <div class="flex-1 overflow-y-auto p-6">
      <div class="mx-auto max-w-md space-y-6">
        <div class="flex flex-col items-center text-center">
          <svg class="size-20" viewBox="0 0 400 400" fill="none" xmlns="http://www.w3.org/2000/svg">
            <line x1="200" y1="320" x2="200" y2="80" stroke="currentColor" stroke-width="8" stroke-linecap="round"/>
            <line x1="200" y1="320" x2="70" y2="200" stroke="currentColor" stroke-width="8" stroke-linecap="round"/>
            <line x1="200" y1="320" x2="330" y2="200" stroke="currentColor" stroke-width="8" stroke-linecap="round"/>
            <circle cx="200" cy="80" r="35" fill="currentColor"/>
            <circle cx="70" cy="200" r="35" fill="currentColor"/>
            <circle cx="330" cy="200" r="35" fill="currentColor"/>
          </svg>
          <h2 class="mt-4 text-2xl font-bold text-foreground">Spore</h2>
          <p class="mt-1 text-sm text-muted-foreground">v0.1.0</p>
        </div>

        <div class="rounded-2xl border border-border bg-card p-6">
          <p class="text-sm text-muted-foreground">
            Spore 是一个 AI Agent 平台，让 AI 不仅仅是聊天。每个 Agent 都有自己的工作空间，
            可以读写文件、存储信息，并通过个性化页面展示内容。
          </p>
        </div>

        <div class="rounded-2xl border border-border bg-card p-6">
          <h3 class="mb-3 text-sm font-medium text-foreground">技术栈</h3>
          <div class="space-y-2 text-sm text-muted-foreground">
            <p>Tauri V2 + Rust</p>
            <p>Vue 3 + TypeScript</p>
            <p>Pinia + Tailwind CSS</p>
          </div>
        </div>
      </div>
    </div>
  </div>
</template>
