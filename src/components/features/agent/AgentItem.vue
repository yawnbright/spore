<script setup lang="ts">
import { computed } from "vue";
import { cn } from "@/lib/utils";
import { getInitials } from "@/lib/formatters";
import type { Agent } from "@/types";

const props = defineProps<{
  agent: Agent;
  active?: boolean;
}>();

const emit = defineEmits<{
  select: [id: string];
}>();

const displayName = computed(() => props.agent.nickname || props.agent.name || "未命名");
const initials = computed(() => getInitials(displayName.value));
</script>

<template>
  <div
    :class="
      cn(
        'flex cursor-pointer items-center gap-3 rounded-xl px-3 py-2.5 transition-colors',
        active
          ? 'bg-primary/10 text-primary'
          : 'text-foreground hover:bg-muted'
      )
    "
    @click="emit('select', agent.id)"
  >
    <div
      :class="
        cn(
          'flex size-9 shrink-0 items-center justify-center overflow-hidden rounded-full text-xs font-medium',
          active ? 'bg-primary text-primary-foreground' : 'bg-muted text-muted-foreground'
        )
      "
    >
      <img v-if="agent.avatar" :src="agent.avatar" class="size-full object-cover" alt="" />
      <span v-else>{{ initials }}</span>
    </div>
    <div class="min-w-0 flex-1">
      <p class="truncate text-sm font-medium">{{ displayName }}</p>
    </div>
  </div>
</template>
