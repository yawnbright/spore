<script setup lang="ts">
import { ref, watch } from "vue";
import { invoke } from "@tauri-apps/api/core";
import Modal from "../common/Modal.vue";
import Avatar from "../common/Avatar.vue";
import type { User } from "../../types";

const props = defineProps<{
  show: boolean;
  user: User | null;
}>();

const emit = defineEmits<{
  close: [];
  updated: [];
}>();

const editName = ref("");
const editAvatar = ref<string | null>(null);

watch(() => props.show, (val) => {
  if (val && props.user) {
    editName.value = props.user.name;
    editAvatar.value = props.user.avatar;
  }
});

async function handleAvatarUpload(e: Event) {
  const input = e.target as HTMLInputElement;
  const file = input.files?.[0];
  if (!file) return;

  const reader = new FileReader();
  reader.onload = () => {
    editAvatar.value = reader.result as string;
  };
  reader.readAsDataURL(file);
}

async function save() {
  try {
    await invoke("update_user", {
      name: editName.value,
      avatar: editAvatar.value,
    });
    emit("updated");
    emit("close");
  } catch (e) {
    console.error("Failed to update user:", e);
  }
}
</script>

<template>
  <Modal :show="show" title="用户信息" @close="emit('close')">
    <div class="space-y-4">
      <div class="flex flex-col items-center gap-3">
        <Avatar :name="editName || '用户'" :avatar="editAvatar" size="lg" />
        <label class="text-sm text-emerald-600 cursor-pointer hover:underline">
          更换头像
          <input type="file" accept="image/*" class="hidden" @change="handleAvatarUpload" />
        </label>
      </div>
      <div class="space-y-1.5">
        <label class="text-sm font-medium text-gray-700">名称</label>
        <input
          v-model="editName"
          class="w-full px-3 py-2 text-sm border border-gray-200 rounded-lg focus:outline-none focus:border-emerald-400"
          placeholder="用户"
        />
      </div>
      <button
        class="w-full py-2.5 bg-emerald-500 text-white text-sm font-medium rounded-lg hover:bg-emerald-600 transition-colors"
        @click="save"
      >
        保存
      </button>
    </div>
  </Modal>
</template>
