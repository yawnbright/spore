import { computed } from "vue";
import { useMediaQuery } from "@vueuse/core";

export type DeviceType = "desktop" | "mobile";

export function useDevice() {
  const isMobile = useMediaQuery("(max-width: 768px)");
  const isDesktop = computed(() => !isMobile.value);
  const deviceType = computed<DeviceType>(() => (isMobile.value ? "mobile" : "desktop"));

  return {
    isMobile,
    isDesktop,
    deviceType,
  };
}
