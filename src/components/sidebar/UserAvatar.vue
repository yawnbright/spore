<script setup lang="ts">
import { onMounted } from "vue";
import { useUser } from "@/composables/useUser";
import { useTheme } from "@/composables/useTheme";
import UserSettings from "../settings/UserSettings.vue";
import AboutDialog from "../settings/AboutDialog.vue";
import ModelSettings from "../settings/ModelSettings.vue";
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuSeparator,
  DropdownMenuSub,
  DropdownMenuSubContent,
  DropdownMenuSubTrigger,
  DropdownMenuRadioGroup,
  DropdownMenuRadioItem,
  DropdownMenuTrigger,
} from "@/components/ui/dropdown-menu";
import {
  UserIcon,
  SettingsIcon,
  InfoIcon,
  SunIcon,
  MoonIcon,
  MonitorIcon,
  // ChevronUpIcon,
} from "lucide-vue-next";
import { ref } from "vue";

const { user, loadUser } = useUser();
const { theme, setTheme } = useTheme();

const showUserSettings = ref(false);
const showAbout = ref(false);
const showModelSettings = ref(false);

onMounted(loadUser);

async function onUserUpdated() {
  await loadUser();
}
</script>

<template>
  <DropdownMenu>
    <DropdownMenuTrigger as-child>
      <div
        class="group flex cursor-pointer items-center gap-3 rounded-xl px-3 py-2.5 transition-colors hover:bg-muted"
      >
        <!-- Avatar -->
        <div
          class="flex size-9 shrink-0 items-center justify-center overflow-hidden rounded-full bg-primary text-xs font-medium text-primary-foreground"
        >
          <img
            v-if="user?.avatar"
            :src="user.avatar"
            class="size-full object-cover"
            alt=""
          />
          <span v-else>{{ (user?.name || "用户").charAt(0) }}</span>
        </div>
        
        <!-- Name -->
        <div class="min-w-0 flex-1">
          <span class="block truncate text-sm font-medium text-foreground">
            {{ user?.name || "用户" }}
          </span>
        </div>
        
        <!-- Chevron -->
        <!-- <ChevronUpIcon class="size-4 shrink-0 text-muted-foreground transition-colors group-hover:text-foreground" /> -->
      </div>
    </DropdownMenuTrigger>

    <DropdownMenuContent align="start" class="w-52 border-border/50">
      <DropdownMenuItem @click="showUserSettings = true">
        <UserIcon class="size-4 mr-2" />
        用户信息
      </DropdownMenuItem>
      <DropdownMenuItem @click="showModelSettings = true">
        <SettingsIcon class="size-4 mr-2" />
        模型配置
      </DropdownMenuItem>
      <DropdownMenuSub>
        <DropdownMenuSubTrigger>
          <SunIcon class="size-4 mr-2" />
          外观
        </DropdownMenuSubTrigger>
        <DropdownMenuSubContent class="border-border/50">
          <DropdownMenuRadioGroup :model-value="theme" @update:model-value="(v: any) => setTheme(v)">
            <DropdownMenuRadioItem value="light">
              <SunIcon class="size-4 mr-2" />
              亮色
            </DropdownMenuRadioItem>
            <DropdownMenuRadioItem value="dark">
              <MoonIcon class="size-4 mr-2" />
              暗色
            </DropdownMenuRadioItem>
            <DropdownMenuRadioItem value="system">
              <MonitorIcon class="size-4 mr-2" />
              跟随系统
            </DropdownMenuRadioItem>
          </DropdownMenuRadioGroup>
        </DropdownMenuSubContent>
      </DropdownMenuSub>
      <DropdownMenuSeparator />
      <DropdownMenuItem @click="showAbout = true">
        <InfoIcon class="size-4 mr-2" />
        关于
      </DropdownMenuItem>
    </DropdownMenuContent>
  </DropdownMenu>

  <UserSettings
    :show="showUserSettings"
    :user="user"
    @close="showUserSettings = false"
    @updated="onUserUpdated"
  />
  <ModelSettings
    :show="showModelSettings"
    @close="showModelSettings = false"
  />
  <AboutDialog :show="showAbout" @close="showAbout = false" />
</template>
