<script setup lang="ts">
import { computed } from "vue";

const props = defineProps<{
  arguments?: string;
}>();

const formattedArgs = computed(() => {
  if (!props.arguments) return null;
  try {
    const parsed = JSON.parse(props.arguments);
    return JSON.stringify(parsed, null, 2);
  } catch {
    return props.arguments;
  }
});
</script>

<template>
  <div v-if="formattedArgs" class="p-3">
    <p class="mb-1 text-xs font-medium text-muted-foreground">参数</p>
    <pre class="overflow-x-auto rounded-md bg-muted p-2 text-xs">{{ formattedArgs }}</pre>
  </div>
</template>
