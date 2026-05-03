<script setup lang="ts">
import Avatar from "../common/Avatar.vue";
import type { Agent } from "../../types";

const props = defineProps<{
  agent: Agent;
  active: boolean;
}>();

const emit = defineEmits<{
  select: [];
}>();

const displayName = props.agent.nickname || props.agent.name || "未命名";
</script>

<template>
  <div
    class="flex items-center gap-3 px-3 py-2.5 rounded-lg cursor-pointer transition-colors"
    :class="active ? 'bg-emerald-50' : 'hover:bg-gray-50'"
    @click="emit('select')"
  >
    <Avatar :name="displayName" :avatar="agent.avatar" size="sm" />
    <div class="flex-1 min-w-0">
      <span class="text-sm font-medium text-gray-900 truncate block">{{ displayName }}</span>
      <p v-if="agent.description" class="text-xs text-gray-500 truncate mt-0.5">
        {{ agent.description }}
      </p>
    </div>
  </div>
</template>
