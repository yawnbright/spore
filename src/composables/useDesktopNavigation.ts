import { shallowRef, readonly, provide, inject, type Ref, type InjectionKey } from "vue";
import type { ViewMode } from "@/types";

interface DesktopNavigationContext {
  currentView: Readonly<Ref<ViewMode>>;
  currentSessionId: Readonly<Ref<string | null>>;
  currentAgentId: Readonly<Ref<string | null>>;
  navigateToChat: (sessionId: string) => void;
  navigateToAgentDetail: (agentId: string) => void;
  navigateToPersonalPage: (agentId: string) => void;
  navigateToWorkspace: (agentId: string) => void;
  navigateToModelSettings: () => void;
  navigateToUserSettings: () => void;
  navigateToAbout: () => void;
  navigateBack: () => void;
}

const NAVIGATION_KEY: InjectionKey<DesktopNavigationContext> = Symbol("DesktopNavigation");

export function provideDesktopNavigation() {
  const currentView = shallowRef<ViewMode>("chat");
  const currentSessionId = shallowRef<string | null>(null);
  const currentAgentId = shallowRef<string | null>(null);
  const previousSessionId = shallowRef<string | null>(null);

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
    previousSessionId.value = currentSessionId.value;
    currentAgentId.value = agentId;
    currentSessionId.value = null;
    currentView.value = "personalPage";
  }

  function navigateToWorkspace(agentId: string) {
    previousSessionId.value = currentSessionId.value;
    currentAgentId.value = agentId;
    currentSessionId.value = null;
    currentView.value = "workspace";
  }

  function navigateToModelSettings() {
    previousSessionId.value = currentSessionId.value;
    currentView.value = "modelSettings";
  }

  function navigateToUserSettings() {
    previousSessionId.value = currentSessionId.value;
    currentView.value = "userSettings";
  }

  function navigateToAbout() {
    previousSessionId.value = currentSessionId.value;
    currentView.value = "about";
  }

  function navigateBack() {
    if (previousSessionId.value) {
      currentSessionId.value = previousSessionId.value;
      currentAgentId.value = null;
      previousSessionId.value = null;
      currentView.value = "chat";
    } else {
      currentView.value = "chat";
    }
  }

  const context: DesktopNavigationContext = {
    currentView: readonly(currentView),
    currentSessionId: readonly(currentSessionId),
    currentAgentId: readonly(currentAgentId),
    navigateToChat,
    navigateToAgentDetail,
    navigateToPersonalPage,
    navigateToWorkspace,
    navigateToModelSettings,
    navigateToUserSettings,
    navigateToAbout,
    navigateBack,
  };

  provide(NAVIGATION_KEY, context);
  return context;
}

export function useDesktopNavigation(): DesktopNavigationContext {
  const ctx = inject(NAVIGATION_KEY);
  if (!ctx) {
    throw new Error("useDesktopNavigation must be used within a component that calls provideDesktopNavigation");
  }
  return ctx;
}
