import { ref, readonly, provide, inject, type InjectionKey, type Ref } from "vue";

export type ToastType = "success" | "error" | "warning" | "info";

export interface Toast {
  id: number;
  type: ToastType;
  message: string;
}

interface ToastContext {
  toasts: Readonly<Ref<readonly Toast[]>>;
  addToast: (type: ToastType, message: string, duration?: number) => void;
  removeToast: (id: number) => void;
}

const TOAST_KEY: InjectionKey<ToastContext> = Symbol("Toast");

export function provideToast() {
  const toasts = ref<Toast[]>([]);
  let nextId = 0;

  function addToast(type: ToastType, message: string, duration = 4000) {
    const id = nextId++;
    toasts.value = [...toasts.value, { id, type, message }];
    if (duration > 0) {
      setTimeout(() => removeToast(id), duration);
    }
  }

  function removeToast(id: number) {
    toasts.value = toasts.value.filter((t) => t.id !== id);
  }

  const context: ToastContext = {
    toasts: readonly(toasts),
    addToast,
    removeToast,
  };

  provide(TOAST_KEY, context);
  return context;
}

export function useToast(): ToastContext {
  const ctx = inject(TOAST_KEY);
  if (!ctx) {
    throw new Error("useToast must be used within a component that calls provideToast");
  }
  return ctx;
}
