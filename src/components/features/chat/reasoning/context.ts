import type { InjectionKey, Ref } from "vue";

export interface ReasoningContext {
  isStreaming: Ref<boolean>;
  isOpen: Ref<boolean>;
  setIsOpen: (value: boolean) => void;
  duration: Ref<number | undefined>;
}

export const ReasoningKey: InjectionKey<ReasoningContext> = Symbol("Reasoning");
