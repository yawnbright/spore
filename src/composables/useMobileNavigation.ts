import { ref, readonly, provide, inject, type Ref, type InjectionKey } from "vue";
import { useRouter } from "vue-router";

interface MobileNavigationContext {
  isDrawerOpen: Readonly<Ref<boolean>>;
  openDrawer: () => void;
  closeDrawer: () => void;
  toggleDrawer: () => void;
  navigateToChat: (sessionId: string, replace?: boolean) => void;
  navigateToAgent: (agentId: string) => void;
  navigateToWorkspace: (agentId: string) => void;
  navigateToPersonalPage: (agentId: string) => void;
  navigateToHome: () => void;
  navigateToSettings: (path: string) => void;
  goBack: () => void;
}

const MOBILE_NAV_KEY: InjectionKey<MobileNavigationContext> = Symbol("MobileNavigation");

export function provideMobileNavigation() {
  const router = useRouter();

  const isDrawerOpen = ref(false);

  function openDrawer() {
    isDrawerOpen.value = true;
  }

  function closeDrawer() {
    isDrawerOpen.value = false;
  }

  function toggleDrawer() {
    isDrawerOpen.value = !isDrawerOpen.value;
  }

  function navigateToChat(sessionId: string, replace: boolean = false) {
    closeDrawer();
    if (replace) {
      router.replace(`/mobile/chat/${sessionId}`);
    } else {
      router.push(`/mobile/chat/${sessionId}`);
    }
  }

  function navigateToAgent(agentId: string) {
    closeDrawer();
    router.push(`/mobile/agent/${agentId}`);
  }

  function navigateToWorkspace(agentId: string) {
    closeDrawer();
    router.push(`/mobile/workspace/${agentId}`);
  }

  function navigateToPersonalPage(agentId: string) {
    closeDrawer();
    router.push(`/mobile/personal/${agentId}`);
  }

  function navigateToHome() {
    closeDrawer();
    router.push("/mobile");
  }

  function navigateToSettings(path: string) {
    closeDrawer();
    router.push(`/mobile/settings/${path}`);
  }

  function goBack() {
    router.back();
  }

  // Close drawer when route changes
  router.afterEach(() => {
    isDrawerOpen.value = false;
  });

  const context: MobileNavigationContext = {
    isDrawerOpen: readonly(isDrawerOpen),
    openDrawer,
    closeDrawer,
    toggleDrawer,
    navigateToChat,
    navigateToAgent,
    navigateToWorkspace,
    navigateToPersonalPage,
    navigateToHome,
    navigateToSettings,
    goBack,
  };

  provide(MOBILE_NAV_KEY, context);
  return context;
}

export function useMobileNavigation(): MobileNavigationContext {
  const ctx = inject(MOBILE_NAV_KEY);
  if (!ctx) {
    throw new Error("useMobileNavigation must be used within a component that calls provideMobileNavigation");
  }
  return ctx;
}
