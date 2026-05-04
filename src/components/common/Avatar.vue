<script setup lang="ts">
import { computed } from "vue";
import { cn } from "@/lib/utils";

const props = defineProps<{
  name: string;
  avatar?: string | null;
  size?: "sm" | "md" | "lg";
}>();

const sizeClasses = {
  sm: "size-8 text-xs",
  md: "size-10 text-sm",
  lg: "size-16 text-xl",
};

const firstChar = computed(() => props.name?.charAt(0) || "?");
</script>

<template>
  <div
    :class="
      cn(
        'flex shrink-0 items-center justify-center rounded-full font-medium text-primary-foreground',
        sizeClasses[size || 'md'],
        avatar ? 'bg-transparent' : 'bg-primary'
      )
    "
  >
    <img
      v-if="avatar"
      :src="avatar"
      class="size-full rounded-full object-cover"
      alt=""
    />
    <span v-else>{{ firstChar }}</span>
  </div>
</template>
