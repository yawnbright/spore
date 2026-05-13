<script setup lang="ts">
import { onMounted } from "vue";
import { useUserStore } from "@/stores";
import { useTheme } from "@/composables/useTheme";
import { getInitials } from "@/lib/formatters";
import {
  ChevronRightIcon,
  SettingsIcon,
  InfoIcon,
  SunIcon,
  MoonIcon,
  MonitorIcon,
  PaletteIcon,
  UserIcon,
} from "lucide-vue-next";
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuSeparator,
  DropdownMenuTrigger,
  DropdownMenuSub,
  DropdownMenuSubContent,
  DropdownMenuSubTrigger,
} from "@/components/ui/dropdown-menu";

const userStore = useUserStore();
const { theme, setTheme } = useTheme();

onMounted(() => userStore.loadUser());
</script>

<template>
  <DropdownMenu>
    <DropdownMenuTrigger as-child>
      <div
        class="flex cursor-pointer items-center gap-3 rounded-xl p-2 transition-colors hover:bg-muted"
      >
        <div
          class="flex size-9 shrink-0 items-center justify-center overflow-hidden rounded-full bg-primary text-xs font-medium text-primary-foreground"
        >
          <img v-if="userStore.user?.avatar" :src="userStore.user.avatar" class="size-full object-cover" alt="" />
          <span v-else>{{ getInitials(userStore.user?.name) }}</span>
        </div>
        <div class="min-w-0 flex-1">
          <p class="truncate text-sm font-medium text-foreground">
            {{ userStore.user?.name || "用户" }}
          </p>
        </div>
        <ChevronRightIcon class="size-4 shrink-0 text-muted-foreground" />
      </div>
    </DropdownMenuTrigger>
    <DropdownMenuContent align="start" :side-offset="8" class="w-56">
      <DropdownMenuItem disabled>
        <UserIcon class="mr-2 size-4" />
        <span>用户设置</span>
      </DropdownMenuItem>
      <DropdownMenuItem disabled>
        <SettingsIcon class="mr-2 size-4" />
        <span>模型配置</span>
      </DropdownMenuItem>
      <DropdownMenuSub>
        <DropdownMenuSubTrigger>
          <PaletteIcon class="mr-2 size-4" />
          <span>外观</span>
        </DropdownMenuSubTrigger>
        <DropdownMenuSubContent>
          <DropdownMenuItem @click="setTheme('light')">
            <SunIcon class="mr-2 size-4" />
            <span>亮色</span>
            <span v-if="theme === 'light'" class="ml-auto text-xs">✓</span>
          </DropdownMenuItem>
          <DropdownMenuItem @click="setTheme('dark')">
            <MoonIcon class="mr-2 size-4" />
            <span>暗色</span>
            <span v-if="theme === 'dark'" class="ml-auto text-xs">✓</span>
          </DropdownMenuItem>
          <DropdownMenuItem @click="setTheme('system')">
            <MonitorIcon class="mr-2 size-4" />
            <span>跟随系统</span>
            <span v-if="theme === 'system'" class="ml-auto text-xs">✓</span>
          </DropdownMenuItem>
        </DropdownMenuSubContent>
      </DropdownMenuSub>
      <DropdownMenuSeparator />
      <DropdownMenuItem disabled>
        <InfoIcon class="mr-2 size-4" />
        <span>关于</span>
      </DropdownMenuItem>
    </DropdownMenuContent>
  </DropdownMenu>
</template>
