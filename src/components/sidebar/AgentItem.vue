<script setup lang="ts">
import { computed } from "vue";
import { cn } from "@/lib/utils";
import type { Agent } from "@/types";

const props = defineProps<{
  agent: Agent;
  active: boolean;
}>();

const emit = defineEmits<{
  select: [];
}>();

const displayName = computed(
  () => props.agent.nickname || props.agent.name || "未命名"
);

const initials = computed(() => {
  const name = displayName.value;
  return name.charAt(0).toUpperCase();
});
</script>

<template>
  <div
    :class="
      cn(
        'group flex cursor-pointer items-center gap-3 rounded-lg px-3 py-2.5 transition-all duration-200',
        active 
          ? 'bg-primary/10 text-foreground' 
          : 'text-foreground hover:bg-muted'
      )
    "
    @click="emit('select')"
  >
    <!-- Avatar -->
    <div
      :class="
        cn(
          'flex size-9 shrink-0 items-center justify-center rounded-full text-xs font-medium transition-colors',
          active 
            ? 'bg-primary text-primary-foreground' 
            : 'bg-muted text-muted-foreground group-hover:bg-primary/10 group-hover:text-primary'
        )
      "
    >
      {{ initials }}
    </div>
    
    <!-- Content -->
    <div class="min-w-0 flex-1">
      <span 
        :class="
          cn(
            'block truncate text-sm font-medium',
            active ? 'text-foreground' : 'text-foreground'
          )
        "
      >
        {{ displayName }}
      </span>
      <p
        v-if="agent.description"
        class="mt-0.5 truncate text-xs text-muted-foreground"
      >
        {{ agent.description }}
      </p>
    </div>
  </div>
</template>
