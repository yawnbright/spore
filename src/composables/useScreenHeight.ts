import { onMounted, onUnmounted } from "vue";

export function useScreenHeight() {
  function updateHeight() {
    const height = window.screen.height;
    document.documentElement.style.height = `${height}px`;
  }

  onMounted(() => {
    updateHeight();
    window.addEventListener("resize", updateHeight);
  });

  onUnmounted(() => {
    window.removeEventListener("resize", updateHeight);
  });
}
