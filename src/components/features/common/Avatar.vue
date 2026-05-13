<script setup lang="ts">
import { computed } from "vue";
import { getInitials } from "@/lib/formatters";

const props = defineProps<{
  name?: string | null;
  avatar?: string | null;
  size?: "sm" | "md" | "lg";
}>();

const initials = computed(() => getInitials(props.name));

const sizeClasses = computed(() => {
  switch (props.size) {
    case "sm": return "size-8 text-xs";
    case "lg": return "size-16 text-2xl";
    default: return "size-12 text-sm";
  }
});
</script>

<template>
  <div
    :class="[
      'flex shrink-0 items-center justify-center overflow-hidden rounded-full bg-primary font-medium text-primary-foreground',
      sizeClasses,
    ]"
  >
    <img v-if="avatar" :src="avatar" class="size-full object-cover" alt="" />
    <span v-else>{{ initials }}</span>
  </div>
</template>
