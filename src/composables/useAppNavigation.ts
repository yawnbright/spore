import { shallowRef, readonly, provide, inject, type Ref, type InjectionKey } from "vue";
import type { ViewMode } from "@/types";

interface AppNavigationContext {
  currentView: Readonly<Ref<ViewMode>>;
  currentSessionId: Readonly<Ref<string | null>>;
  currentAgentId: Readonly<Ref<string | null>>;
  navigateToChat: (sessionId: string) => void;
  navigateToAgentDetail: (agentId: string) => void;
  navigateToPersonalPage: (agentId: string) => void;
  navigateToWorkspace: (agentId: string) => void;
  navigateBack: () => void;
}

const NAVIGATION_KEY: InjectionKey<AppNavigationContext> = Symbol("AppNavigation");

export function provideAppNavigation() {
  const currentView = shallowRef<ViewMode>("chat");
  const currentSessionId = shallowRef<string | null>(null);
  const currentAgentId = shallowRef<string | null>(null);
  const personalPageAgentId = shallowRef<string | null>(null);

  function navigateToChat(sessionId: string) {
    currentSessionId.value = sessionId;
    currentAgentId.value = null;
    currentView.value = "chat";
  }

  function navigateToAgentDetail(agentId: string) {
    currentAgentId.value = agentId;
    currentSessionId.value = null;
    currentView.value = "agentDetail";
  }

  function navigateToPersonalPage(agentId: string) {
    personalPageAgentId.value = agentId;
    currentView.value = "personalPage";
  }

  function navigateToWorkspace(agentId: string) {
    currentAgentId.value = agentId;
    currentSessionId.value = null;
    currentView.value = "workspace";
  }

  function navigateBack() {
    currentView.value = "chat";
  }

  const context: AppNavigationContext = {
    currentView: readonly(currentView),
    currentSessionId: readonly(currentSessionId),
    currentAgentId: readonly(currentAgentId),
    navigateToChat,
    navigateToAgentDetail,
    navigateToPersonalPage,
    navigateToWorkspace,
    navigateBack,
  };

  provide(NAVIGATION_KEY, context);
  return context;
}

export function useAppNavigation(): AppNavigationContext {
  const ctx = inject(NAVIGATION_KEY);
  if (!ctx) {
    throw new Error("useAppNavigation must be used within a component that calls provideAppNavigation");
  }
  return ctx;
}
