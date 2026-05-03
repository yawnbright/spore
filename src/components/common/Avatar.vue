<script setup lang="ts">
const props = defineProps<{
  name: string;
  avatar?: string | null;
  size?: "sm" | "md" | "lg";
}>();

const sizeClasses = {
  sm: "w-8 h-8 text-xs",
  md: "w-10 h-10 text-sm",
  lg: "w-16 h-16 text-xl",
};

const firstChar = props.name?.charAt(0) || "?";
</script>

<template>
  <div
    class="rounded-full flex items-center justify-center font-medium text-white shrink-0"
    :class="sizeClasses[size || 'md']"
    :style="{ backgroundColor: avatar ? 'transparent' : '#10b981' }"
  >
    <img
      v-if="avatar"
      :src="avatar"
      class="w-full h-full rounded-full object-cover"
      alt=""
    />
    <span v-else>{{ firstChar }}</span>
  </div>
</template>
