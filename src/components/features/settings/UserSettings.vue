<script setup lang="ts">
import { ref, onMounted } from "vue";
import { useUserStore } from "@/stores";
import { getInitials } from "@/lib/formatters";
import { CameraIcon } from "lucide-vue-next";

const emit = defineEmits<{
  saved: [];
}>();

const userStore = useUserStore();

const name = ref("");
const avatar = ref<string | null>(null);
const isSaving = ref(false);

onMounted(async () => {
  await userStore.loadUser();
  name.value = userStore.user?.name || "";
  avatar.value = userStore.user?.avatar || null;
});

async function saveUser() {
  if (!name.value.trim()) return;

  isSaving.value = true;
  try {
    await userStore.updateUser(name.value.trim(), avatar.value);
    emit("saved");
  } finally {
    isSaving.value = false;
  }
}

function handleAvatarClick() {
  // TODO: Implement avatar upload
  console.log("Avatar upload not yet implemented");
}
</script>

<template>
  <div class="space-y-6">
    <div class="flex flex-col items-center">
      <div
        class="relative flex size-24 items-center justify-center overflow-hidden rounded-full bg-primary text-3xl font-bold text-primary-foreground"
      >
        <img v-if="avatar" :src="avatar" class="size-full object-cover" alt="" />
        <span v-else>{{ getInitials(name || userStore.user?.name) }}</span>
        <button
          class="absolute inset-0 flex items-center justify-center bg-black/40 opacity-0 transition-opacity hover:opacity-100"
          @click="handleAvatarClick"
        >
          <CameraIcon class="size-6 text-white" />
        </button>
      </div>
      <p class="mt-3 text-sm text-muted-foreground">点击头像更换</p>
    </div>

    <div class="space-y-2">
      <label class="text-sm font-medium text-foreground">昵称</label>
      <input
        v-model="name"
        type="text"
        placeholder="输入昵称"
        class="w-full rounded-xl border border-border bg-card px-4 py-3 text-foreground outline-none transition-colors focus:border-primary"
      />
    </div>

    <button
      class="w-full rounded-xl bg-primary py-3 text-sm font-medium text-primary-foreground disabled:opacity-50"
      :disabled="!name.trim() || isSaving"
      @click="saveUser"
    >
      {{ isSaving ? "保存中..." : "保存" }}
    </button>
  </div>
</template>
