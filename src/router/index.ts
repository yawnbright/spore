import { createRouter, createWebHistory } from "vue-router";

const router = createRouter({
  history: createWebHistory(),
  routes: [
    {
      path: "/",
      component: () => import("@/views/DesktopApp.vue"),
    },
    {
      path: "/mobile",
      component: () => import("@/views/MobileApp.vue"),
      children: [
        { path: "", component: () => import("@/views/mobile/HomeView.vue") },
        { path: "chat/:sessionId", component: () => import("@/views/mobile/ChatView.vue") },
        { path: "agent/:agentId", component: () => import("@/views/mobile/AgentDetailView.vue") },
        { path: "workspace/:agentId", component: () => import("@/views/mobile/WorkspaceView.vue") },
        { path: "personal/:agentId", component: () => import("@/views/mobile/PersonalPageView.vue") },
        { path: "settings/user", component: () => import("@/views/mobile/settings/UserSettingsView.vue") },
        { path: "settings/models", component: () => import("@/views/mobile/settings/ModelSettingsView.vue") },
        { path: "settings/about", component: () => import("@/views/mobile/settings/AboutView.vue") },
        { path: "settings/appearance", component: () => import("@/views/mobile/settings/AppearanceView.vue") },
      ],
    },
  ],
});

export default router;
