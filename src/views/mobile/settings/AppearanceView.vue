<script setup lang="ts">
import { useMobileNavigation } from "@/composables/useMobileNavigation";
import { useTheme } from "@/composables/useTheme";
import { ArrowLeftIcon, SunIcon, MoonIcon, MonitorIcon } from "lucide-vue-next";
import { cn } from "@/lib/utils";

const { goBack } = useMobileNavigation();
const { theme, setTheme } = useTheme();

const options = [
  { value: "light" as const, label: "亮色", icon: SunIcon, description: "始终使用亮色主题" },
  { value: "dark" as const, label: "暗色", icon: MoonIcon, description: "始终使用暗色主题" },
  { value: "system" as const, label: "跟随系统", icon: MonitorIcon, description: "根据系统设置自动切换" },
];
</script>

<template>
  <div class="flex h-full flex-col bg-background">
    <header class="flex items-center border-b border-border bg-card px-4 py-3 pt-safe">
      <button
        class="flex size-10 items-center justify-center rounded-xl text-muted-foreground transition-colors hover:bg-muted"
        @click="goBack"
      >
        <ArrowLeftIcon class="size-5" />
      </button>
      <h1 class="ml-3 text-base font-semibold text-foreground">外观</h1>
    </header>
    <div class="flex-1 p-4">
      <div class="space-y-2">
        <button
          v-for="option in options"
          :key="option.value"
          :class="
            cn(
              'flex w-full items-center gap-4 rounded-xl p-4 transition-colors',
              theme === option.value
                ? 'bg-primary text-primary-foreground'
                : 'bg-card text-foreground hover:bg-muted'
            )
          "
          @click="setTheme(option.value)"
        >
          <component :is="option.icon" class="size-6" />
          <div class="flex-1 text-left">
            <p class="font-medium">{{ option.label }}</p>
            <p
              :class="
                cn(
                  'text-sm',
                  theme === option.value ? 'text-primary-foreground/80' : 'text-muted-foreground'
                )
              "
            >
              {{ option.description }}
            </p>
          </div>
          <div
            v-if="theme === option.value"
            class="flex size-5 items-center justify-center rounded-full bg-primary-foreground text-primary"
          >
            <svg class="size-3" fill="none" viewBox="0 0 24 24" stroke="currentColor">
              <path stroke-linecap="round" stroke-linejoin="round" stroke-width="3" d="M5 13l4 4L19 7" />
            </svg>
          </div>
        </button>
      </div>
    </div>
  </div>
</template>
