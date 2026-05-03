<script setup lang="ts">
import type { Message } from "../../types";

const props = defineProps<{
  message: Message;
  streaming?: boolean;
}>();

const isUser = props.message.role === "user";
</script>

<template>
  <div class="flex gap-3" :class="isUser ? 'justify-end' : 'justify-start'">
    <div
      class="max-w-[70%] rounded-2xl px-4 py-2.5"
      :class="isUser
        ? 'bg-emerald-500 text-white rounded-br-md'
        : 'bg-gray-100 text-gray-900 rounded-bl-md'"
    >
      <p class="text-sm whitespace-pre-wrap break-words">{{ message.content }}</p>
      <span
        v-if="streaming"
        class="inline-block w-1.5 h-4 ml-0.5 -mb-0.5 animate-pulse"
        :class="isUser ? 'bg-white/70' : 'bg-gray-400'"
      />
    </div>
  </div>
</template>
