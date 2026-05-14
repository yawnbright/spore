import type { InjectionKey, Ref } from "vue";

export interface ToolCallContext {
  isOpen: Ref<boolean>;
  setIsOpen: (value: boolean) => void;
  status: Ref<"running" | "done" | "error">;
}

export const ToolCallKey: InjectionKey<ToolCallContext> = Symbol("ToolCall");
