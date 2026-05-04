import { shallowRef, watch } from "vue";

export type ThemeMode = "light" | "dark" | "system";

const STORAGE_KEY = "spore-theme";

const theme = shallowRef<ThemeMode>(
  (localStorage.getItem(STORAGE_KEY) as ThemeMode) || "system"
);

function getSystemDark(): boolean {
  return window.matchMedia("(prefers-color-scheme: dark)").matches;
}

function applyTheme(mode: ThemeMode) {
  const isDark = mode === "dark" || (mode === "system" && getSystemDark());
  document.documentElement.classList.toggle("dark", isDark);
}

// Apply on load
applyTheme(theme.value);

// Listen for system theme changes
window.matchMedia("(prefers-color-scheme: dark)").addEventListener("change", () => {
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
