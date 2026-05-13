<script setup lang="ts">
import { ref } from "vue";
import { cn } from "@/lib/utils";
import { PanelRight } from "lucide-vue-next";
import Logo from "./sidebar/Logo.vue";
import UserAvatar from "./sidebar/UserAvatar.vue";
import ToastContainer from "@/components/features/common/ToastContainer.vue";

type SidebarTab = "sessions" | "agents";
const activeTab = ref<SidebarTab>("sessions");
const isCollapsed = ref(false);

function toggleCollapse() {
  isCollapsed.value = !isCollapsed.value;
}
</script>

<template>
  <div class="flex h-screen w-screen bg-background">
    <aside
      :class="
        cn(
          'flex h-full flex-col bg-card transition-all duration-300 ease-in-out',
          isCollapsed ? 'w-[60px]' : 'w-[280px]'
        )
      "
    >
      <div
        :class="
          cn(
            'flex items-center py-4',
            isCollapsed ? 'justify-center px-2' : 'justify-between px-5'
          )
        "
      >
        <button
          v-if="isCollapsed"
          class="flex size-8 items-center justify-center rounded-xl bg-primary text-sm font-bold text-primary-foreground shadow-sm transition-transform hover:scale-105"
          @click="toggleCollapse"
        >
          S
        </button>
        <template v-else>
          <Logo />
          <button
            class="flex items-center justify-center rounded-lg p-1.5 text-muted-foreground transition-colors hover:bg-muted hover:text-foreground"
            @click="toggleCollapse"
            title="关闭边栏"
          >
            <PanelRight class="size-4" />
          </button>
        </template>
      </div>

      <div v-if="!isCollapsed" class="mx-3 mb-3 flex rounded-lg bg-muted p-1">
        <button
          :class="
            cn(
              'flex-1 rounded-md py-1.5 text-sm font-medium transition-all duration-200',
              activeTab === 'sessions'
                ? 'bg-background text-foreground shadow-sm'
                : 'text-muted-foreground hover:text-foreground'
            )
          "
          @click="activeTab = 'sessions'"
        >
          会话
        </button>
        <button
          :class="
            cn(
              'flex-1 rounded-md py-1.5 text-sm font-medium transition-all duration-200',
              activeTab === 'agents'
                ? 'bg-background text-foreground shadow-sm'
                : 'text-muted-foreground hover:text-foreground'
            )
          "
          @click="activeTab = 'agents'"
        >
          Agent
        </button>
      </div>

      <div v-if="!isCollapsed" class="flex-1 overflow-y-auto px-3">
        <slot name="sidebar-content" :active-tab="activeTab" />
      </div>

      <div v-if="isCollapsed" class="flex-1"></div>

      <div :class="cn('py-2', isCollapsed ? 'px-2' : 'px-4')">
        <div v-if="isCollapsed" class="flex cursor-pointer items-center justify-center">
          <div
            class="flex size-9 items-center justify-center overflow-hidden rounded-full bg-primary text-xs font-medium text-primary-foreground"
          >
            <span>U</span>
          </div>
        </div>
        <UserAvatar v-else />
      </div>
    </aside>

    <main class="flex h-full flex-1 flex-col">
      <slot />
    </main>

    <ToastContainer />
  </div>
</template>
