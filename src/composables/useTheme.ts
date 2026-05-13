import { shallowRef, watch } from "vue";
import { useMediaQuery } from "@vueuse/core";

export type ThemeMode = "light" | "dark" | "system";

const STORAGE_KEY = "spore-theme";

// Module-level singleton state
const theme = shallowRef<ThemeMode>(
  (localStorage.getItem(STORAGE_KEY) as ThemeMode) || "system"
);

const prefersDark = useMediaQuery("(prefers-color-scheme: dark)");

function applyTheme(mode: ThemeMode) {
  const isDark = mode === "dark" || (mode === "system" && prefersDark.value);
  document.documentElement.classList.toggle("dark", isDark);
}

// Apply on load
applyTheme(theme.value);

// Watch for system theme changes
watch(prefersDark, () => {
  if (theme.value === "system") {
    applyTheme("system");
  }
});

// Watch for manual changes
watch(theme, (mode) => {
  localStorage.setItem(STORAGE_KEY, mode);
  applyTheme(mode);
});

export function useTheme() {
  function setTheme(mode: ThemeMode) {
    theme.value = mode;
  }

  return { theme, setTheme };
}
