<script setup lang="ts">
import { ref, onMounted } from "vue";
import { useUserStore } from "@/stores";
import { useTheme } from "@/composables/useTheme";
import { useMobileNavigation } from "@/composables/useMobileNavigation";
import { getInitials } from "@/lib/formatters";
import {
  SettingsIcon,
  InfoIcon,
  SunIcon,
  MoonIcon,
  MonitorIcon,
  ChevronRightIcon,
  PaletteIcon,
} from "lucide-vue-next";

defineProps<{
  offset: number;
  isDragging: boolean;
}>();

const userStore = useUserStore();
const { theme, setTheme } = useTheme();
const { navigateToSettings } = useMobileNavigation();

const showThemeMenu = ref(false);

onMounted(() => userStore.loadUser());

function handleUserClick() {
  navigateToSettings("user");
}
</script>

<template>
  <div
    class="fixed left-0 top-0 z-50 h-full w-[280px] bg-card shadow-2xl pt-safe"
    :class="{ 'transition-transform duration-500 ease-[cubic-bezier(0.25,0.1,0.25,1)]': !isDragging }"
    :style="{ transform: `translateX(${offset}px)` }"
  >
    <div class="border-b border-border p-4">
      <div
        class="flex cursor-pointer items-center gap-3 rounded-xl p-3 transition-colors hover:bg-muted"
        @click="handleUserClick"
      >
        <div
          class="flex size-12 shrink-0 items-center justify-center overflow-hidden rounded-full bg-primary text-sm font-medium text-primary-foreground"
        >
          <img v-if="userStore.user?.avatar" :src="userStore.user.avatar" class="size-full object-cover" alt="" />
          <span v-else>{{ getInitials(userStore.user?.name || "用户") }}</span>
        </div>
        <div class="min-w-0 flex-1">
          <span class="block truncate text-base font-medium text-foreground">
            {{ userStore.user?.name || "用户" }}
          </span>
          <span class="text-xs text-muted-foreground">点击编辑资料</span>
        </div>
        <ChevronRightIcon class="size-5 shrink-0 text-muted-foreground" />
      </div>
    </div>

    <div class="p-2">
      <div v-if="showThemeMenu" class="mb-2 space-y-1 rounded-xl bg-muted p-2">
        <button
          v-for="option in [
            { value: 'light' as const, label: '亮色', icon: SunIcon },
            { value: 'dark' as const, label: '暗色', icon: MoonIcon },
            { value: 'system' as const, label: '跟随系统', icon: MonitorIcon },
          ]"
          :key="option.value"
          class="flex w-full items-center gap-3 rounded-lg px-3 py-2.5 text-sm transition-colors"
          :class="theme === option.value ? 'bg-primary text-primary-foreground' : 'text-foreground hover:bg-background'"
          @click="setTheme(option.value)"
        >
          <component :is="option.icon" class="size-4" />
          <span>{{ option.label }}</span>
        </button>
      </div>

      <div class="space-y-1">
        <button
          v-for="item in [
            { icon: SettingsIcon, label: '模型配置', path: 'models' },
            { icon: showThemeMenu ? SunIcon : PaletteIcon, label: '外观', isTheme: true },
            { icon: InfoIcon, label: '关于', path: 'about' },
          ]"
          :key="item.label"
          class="flex w-full items-center gap-3 rounded-xl px-3 py-3 text-sm font-medium text-foreground transition-colors hover:bg-muted"
          @click="item.isTheme ? (showThemeMenu = !showThemeMenu) : navigateToSettings(item.path!)"
        >
          <component :is="item.icon" class="size-5 text-muted-foreground" />
          <span class="flex-1 text-left">{{ item.label }}</span>
          <ChevronRightIcon
            v-if="!item.isTheme"
            class="size-4 text-muted-foreground"
          />
          <component
            :is="ChevronRightIcon"
            v-else
            class="size-4 rotate-90 text-muted-foreground transition-transform"
            :class="showThemeMenu ? 'rotate-180' : ''"
          />
        </button>
      </div>
    </div>
  </div>
</template>
