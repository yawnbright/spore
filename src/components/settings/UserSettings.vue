<script setup lang="ts">
import { ref, watch } from "vue";
import { useUser } from "@/composables/useUser";
import {
  Dialog,
  DialogContent,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";

const props = defineProps<{
  show: boolean;
  user: { id: string; name: string; avatar: string | null } | null;
}>();

const emit = defineEmits<{
  close: [];
  updated: [];
}>();

const { updateUser } = useUser();
const editName = ref("");
const editAvatar = ref<string | null>(null);

watch(
  () => props.show,
  (val) => {
    if (val && props.user) {
      editName.value = props.user.name;
      editAvatar.value = props.user.avatar;
    }
  }
);

function handleAvatarUpload(e: Event) {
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
  await updateUser(editName.value, editAvatar.value);
  emit("updated");
  emit("close");
}
</script>

<template>
  <Dialog :open="show" @update:open="(v: boolean) => { if (!v) emit('close') }">
    <DialogContent>
      <DialogHeader>
        <DialogTitle>用户信息</DialogTitle>
      </DialogHeader>
      <div class="space-y-4">
        <div class="flex flex-col items-center gap-3">
          <div
            class="flex size-16 items-center justify-center rounded-full bg-primary text-xl font-medium text-primary-foreground"
          >
            <img
              v-if="editAvatar"
              :src="editAvatar"
              class="size-full rounded-full object-cover"
              alt=""
            />
            <span v-else>{{ (editName || "用户").charAt(0) }}</span>
          </div>
          <label
            class="cursor-pointer text-sm text-primary hover:underline"
          >
            更换头像
            <input
              type="file"
              accept="image/*"
              class="hidden"
              @change="handleAvatarUpload"
            />
          </label>
        </div>
        <div class="space-y-1.5">
          <label class="text-sm font-medium text-foreground">名称</label>
          <input
            v-model="editName"
            class="w-full rounded-lg border border-border bg-background px-3 py-2 text-sm transition-colors placeholder:text-muted-foreground focus:border-primary focus:outline-none"
            placeholder="用户"
          />
        </div>
        <button
          class="w-full rounded-lg bg-primary py-2.5 text-sm font-medium text-primary-foreground transition-colors hover:bg-primary/90"
          @click="save"
        >
          保存
        </button>
      </div>
    </DialogContent>
  </Dialog>
</template>
