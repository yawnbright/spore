<script setup lang="ts">
import { onMounted } from "vue";
import { useUserStore } from "@/stores";
import { useTheme } from "@/composables/useTheme";
import { useDesktopNavigation } from "@/composables/useDesktopNavigation";
import { getInitials } from "@/lib/formatters";
import { cn } from "@/lib/utils";
import {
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

const props = defineProps<{
  collapsed?: boolean;
}>();

const userStore = useUserStore();
const { theme, setTheme } = useTheme();
const { navigateToModelSettings, navigateToUserSettings, navigateToAbout } = useDesktopNavigation();

onMounted(() => userStore.loadUser());
</script>

<template>
  <DropdownMenu>
    <DropdownMenuTrigger as-child>
      <div
        class="flex w-full cursor-pointer items-center rounded-xl p-1 transition-colors hover:bg-muted"
      >
        <div
          class="flex size-9 shrink-0 items-center justify-center overflow-hidden rounded-full bg-primary text-xs font-medium text-primary-foreground"
        >
          <img v-if="userStore.user?.avatar" :src="userStore.user.avatar" class="size-full object-cover" alt="" />
          <span v-else>{{ getInitials(userStore.user?.name) }}</span>
        </div>
        <div
          :class="
            cn(
              'overflow-hidden transition-[opacity,width,margin] duration-300 ease-in-out',
              props.collapsed ? 'w-0 opacity-0 ml-0' : 'w-auto opacity-100 ml-3'
            )
          "
        >
          <p class="truncate text-sm font-medium text-foreground">
            {{ userStore.user?.name || "用户" }}
          </p>
        </div>
      </div>
    </DropdownMenuTrigger>
    <DropdownMenuContent align="start" :side-offset="8" class="w-56">
      <DropdownMenuItem @click="navigateToUserSettings">
        <UserIcon class="mr-2 size-4" />
        <span>用户设置</span>
      </DropdownMenuItem>
      <DropdownMenuItem @click="navigateToModelSettings">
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
      <DropdownMenuItem @click="navigateToAbout">
        <InfoIcon class="mr-2 size-4" />
        <span>关于</span>
      </DropdownMenuItem>
    </DropdownMenuContent>
  </DropdownMenu>
</template>
