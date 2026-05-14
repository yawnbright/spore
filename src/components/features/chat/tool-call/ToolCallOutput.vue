<script setup lang="ts">
import { computed } from "vue";

const props = defineProps<{
  content?: string;
  isError?: boolean;
}>();

const formattedContent = computed(() => {
  if (!props.content) return null;
  try {
    const parsed = JSON.parse(props.content);
    return JSON.stringify(parsed, null, 2);
  } catch {
    return props.content;
  }
});
</script>

<template>
  <div v-if="formattedContent" class="border-t p-3">
    <p class="mb-1 text-xs font-medium text-muted-foreground">结果</p>
    <pre
      :class="[
        'overflow-x-auto rounded-md p-2 text-xs',
        isError ? 'bg-destructive/10 text-destructive' : 'bg-muted',
      ]"
    >{{ formattedContent }}</pre>
  </div>
</template>
