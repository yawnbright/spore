<script setup lang="ts">
import { cn } from "@/lib/utils";

defineProps<{
  collapsed?: boolean;
}>();
</script>

<template>
  <div class="flex items-center p-2">
    <svg class="size-9 shrink-0" viewBox="0 0 400 400" fill="none" xmlns="http://www.w3.org/2000/svg">
      <!-- 中间竖线 -->
      <line x1="200" y1="320" x2="200" y2="80" 
            stroke="currentColor" stroke-width="8" stroke-linecap="round"/>
      
      <!-- 左斜线 -->
      <line x1="200" y1="320" x2="70" y2="200" 
            stroke="currentColor" stroke-width="8" stroke-linecap="round"/>
      
      <!-- 右斜线 -->
      <line x1="200" y1="320" x2="330" y2="200" 
            stroke="currentColor" stroke-width="8" stroke-linecap="round"/>
      
      <!-- 顶部中间圆点 -->
      <circle cx="200" cy="80" r="35" fill="currentColor"/>
      
      <!-- 左侧圆点 -->
      <circle cx="70" cy="200" r="35" fill="currentColor"/>
      
      <!-- 右侧圆点 -->
      <circle cx="330" cy="200" r="35" fill="currentColor"/>
    </svg>
    <span
      :class="
        cn(
          'text-lg font-semibold text-foreground overflow-hidden transition-[opacity,width,margin] duration-300 ease-in-out whitespace-nowrap',
          collapsed ? 'w-0 opacity-0 ml-0' : 'w-auto opacity-100 ml-2'
        )
      "
    >Spore</span>
  </div>
</template>
