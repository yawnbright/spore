<script setup lang="ts">
import { ref, computed } from "vue";
import { useRoute } from "vue-router";
import { provideMobileNavigation } from "@/composables/useMobileNavigation";
import { useScreenHeight } from "@/composables/useScreenHeight";
import DrawerMenu from "@/components/features/common/DrawerMenu.vue";
import ToastContainer from "@/components/features/common/ToastContainer.vue";

useScreenHeight();
const route = useRoute();
const { isDrawerOpen, openDrawer, closeDrawer, goBack } = provideMobileNavigation();

const isHomePage = computed(() => route.path === "/mobile");

const drawerWidth = 280;
const touchStartX = ref(0);
const touchStartY = ref(0);
const touchCurrentX = ref(0);
const isDragging = ref(false);
const dragStartOffset = ref(0);

const drawerOffset = computed(() => {
  // On sub pages, don't move the content when swiping back
  if (!isHomePage.value) return -drawerWidth;
  
  if (!isDrawerOpen.value && !isDragging.value) return -drawerWidth;
  if (isDragging.value) {
    const delta = touchCurrentX.value - touchStartX.value;
    return Math.min(0, Math.max(-drawerWidth, dragStartOffset.value + delta));
  }
  return 0;
});

const overlayOpacity = computed(() => {
  const progress = (drawerOffset.value + drawerWidth) / drawerWidth;
  return Math.max(0, Math.min(0.3, progress * 0.3));
});

const overlayBlur = computed(() => {
  const progress = (drawerOffset.value + drawerWidth) / drawerWidth;
  return Math.max(0, Math.min(8, progress * 8));
});

function onTouchStart(e: TouchEvent) {
  const touch = e.touches[0];
  touchStartX.value = touch.clientX;
  touchStartY.value = touch.clientY;
  touchCurrentX.value = touch.clientX;
  // Record current drawer position when touch starts
  dragStartOffset.value = isDrawerOpen.value ? 0 : -drawerWidth;
}

function onTouchMove(e: TouchEvent) {
  const touch = e.touches[0];
  const deltaX = touch.clientX - touchStartX.value;
  const deltaY = touch.clientY - touchStartY.value;

  // Determine drag direction on first significant move
  if (!isDragging.value && (Math.abs(deltaX) > 10 || Math.abs(deltaY) > 10)) {
    const isHorizontal = Math.abs(deltaX) > Math.abs(deltaY);
    
    if (isHorizontal) {
      if (isHomePage.value) {
        // On home page: right swipe to open drawer, left swipe to close
        if (!isDrawerOpen.value && deltaX > 0) {
          isDragging.value = true;
        } else if (isDrawerOpen.value && deltaX < 0) {
          isDragging.value = true;
        }
      } else {
        // On sub pages: right swipe to go back
        if (!isDrawerOpen.value && deltaX > 0) {
          isDragging.value = true;
        }
      }
    }
  }

  if (!isDragging.value) return;
  touchCurrentX.value = touch.clientX;
}

function onTouchEnd() {
  if (!isDragging.value) {
    resetTouch();
    return;
  }
  isDragging.value = false;
  
  const delta = touchCurrentX.value - touchStartX.value;
  if (isHomePage.value) {
    // Home page: open/close drawer
    if (isDrawerOpen.value) {
      if (delta < -100) {
        closeDrawer();
      }
    } else {
      if (delta > 100) {
        openDrawer();
      }
    }
  } else {
    // Sub pages: go back on right swipe
    if (delta > 100) {
      goBack();
    }
  }
  
  resetTouch();
}

function resetTouch() {
  touchStartX.value = 0;
  touchStartY.value = 0;
  touchCurrentX.value = 0;
  dragStartOffset.value = 0;
}

function handleOverlayClick() {
  closeDrawer();
}
</script>

<template>
  <div
    class="relative h-screen w-screen bg-background"
    @touchstart.passive="onTouchStart"
    @touchmove.passive="onTouchMove"
    @touchend="onTouchEnd"
  >
    <!-- Main content -->
    <div
      class="h-full w-full"
      :class="{ 'transition-transform duration-500 ease-[cubic-bezier(0.25,0.1,0.25,1)]': !isDragging }"
      :style="{ transform: `translateX(${drawerOffset + drawerWidth}px)` }"
    >
      <router-view v-slot="{ Component }">
        <transition name="fade" mode="out-in">
          <component :is="Component" />
        </transition>
      </router-view>
    </div>

    <!-- Overlay -->
    <div
      class="absolute inset-0 z-40"
      :class="{ 'transition-all duration-500 ease-[cubic-bezier(0.25,0.1,0.25,1)]': !isDragging }"
      :style="{
        backgroundColor: `rgba(0, 0, 0, ${overlayOpacity})`,
        backdropFilter: `blur(${overlayBlur}px)`,
        opacity: isDrawerOpen || isDragging ? 1 : 0,
        pointerEvents: isDrawerOpen ? 'auto' : 'none',
      }"
      @click="handleOverlayClick"
    />

    <!-- Drawer -->
    <DrawerMenu :offset="drawerOffset" :is-dragging="isDragging" />
    <ToastContainer />
  </div>
</template>

<style scoped>
.fade-enter-active,
.fade-leave-active {
  transition: opacity 0.2s ease;
}

.fade-enter-from,
.fade-leave-to {
  opacity: 0;
}
</style>
