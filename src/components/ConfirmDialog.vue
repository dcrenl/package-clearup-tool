<script setup lang="ts">
defineProps<{
  visible: boolean;
  title: string;
  message: string;
  confirmText?: string;
  cancelText?: string;
}>();

const emit = defineEmits<{
  confirm: [];
  cancel: [];
}>();
</script>

<template>
  <div v-if="visible" class="dialog-mask">
    <div class="dialog">
      <h3 class="dialog-title">{{ title }}</h3>
      <p class="dialog-message">{{ message }}</p>
      <div class="dialog-actions">
        <button class="btn btn-ghost" @click="emit('cancel')">
          {{ cancelText ?? "取消" }}
        </button>
        <button class="btn btn-danger" @click="emit('confirm')">
          {{ confirmText ?? "确定清理" }}
        </button>
      </div>
    </div>
  </div>
</template>
