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
    <aside class="relative flex h-full flex-col bg-card">
      <!-- Fixed logo area -->
      <div class="flex h-16 shrink-0 items-center">
        <div
          :class="cn(isCollapsed && 'cursor-pointer')"
          @click="isCollapsed && toggleCollapse()"
        >
          <Logo :collapsed="isCollapsed" />
        </div>
        <button
          v-if="!isCollapsed"
          class="ml-auto flex items-center justify-center rounded-lg p-1.5 text-muted-foreground transition-colors hover:bg-muted hover:text-foreground"
          @click="toggleCollapse"
          title="关闭边栏"
        >
          <PanelRight class="size-4" />
        </button>
      </div>

      <!-- Scrollable content area -->
      <div
        :class="
          cn(
            'flex flex-1 flex-col overflow-hidden transition-[width,opacity] duration-300 ease-in-out',
            isCollapsed ? 'w-0 opacity-0' : 'w-[280px] opacity-100'
          )
        "
      >
        <div class="w-[280px] shrink-0">
          <!-- Tab switcher -->
          <div class="mx-3 mb-3 flex rounded-lg bg-muted p-1">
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

          <!-- Content list -->
          <div class="h-full overflow-y-auto px-3">
            <slot name="sidebar-content" :active-tab="activeTab" />
          </div>
        </div>
      </div>

      <!-- Fixed user avatar area -->
      <div class="flex shrink-0 items-center px-1 py-2">
        <UserAvatar :collapsed="isCollapsed" />
      </div>
    </aside>

    <main class="flex h-full flex-1 flex-col">
      <slot />
    </main>

    <ToastContainer />
  </div>
</template>
