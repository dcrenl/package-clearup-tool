<script setup lang="ts">
import { reactive, ref, watch } from "vue";
import ConfirmDialog from "./ConfirmDialog.vue";
import {
  deleteCustomManager,
  listCustomManagers,
  upsertCustomManager,
  validateCustom,
} from "../api";
import type { CustomManagerConfig } from "../types";

const props = defineProps<{ visible: boolean }>();
const emit = defineEmits<{
  close: [];
  saved: [];
}>();

const list = ref<CustomManagerConfig[]>([]);
const loading = ref(false);
const error = ref("");

const showEditor = ref(false);
const editingId = ref<string | null>(null);
const formValidError = ref("");
const submitting = ref(false);
const form = reactive<CustomManagerConfig>({
  id: "",
  display_name: "",
  description: "",
  cache_path: "",
  detection_note: null,
});

const deleteConfirm = ref<{
  visible: boolean;
  id: string;
}>({ visible: false, id: "" });

watch(
  () => props.visible,
  (v) => {
    if (v) refresh();
  }
);

const isEditing = () => editingId.value != null;

function resetForm() {
  form.id = "";
  form.display_name = "";
  form.description = "";
  form.cache_path = "";
  form.detection_note = null;
  editingId.value = null;
  formValidError.value = "";
}

async function refresh() {
  loading.value = true;
  error.value = "";
  resetForm();
  showEditor.value = false;
  try {
    list.value = await listCustomManagers();
  } catch (e) {
    error.value = String(e);
  } finally {
    loading.value = false;
  }
}

function startAdd() {
  resetForm();
  showEditor.value = true;
}

function startEdit(c: CustomManagerConfig) {
  form.id = c.id;
  form.display_name = c.display_name;
  form.description = c.description;
  form.cache_path = c.cache_path;
  form.detection_note = c.detection_note;
  editingId.value = c.id;
  showEditor.value = true;
  formValidError.value = "";
}

function cancelEditor() {
  showEditor.value = false;
  resetForm();
}

async function submit() {
  submitting.value = true;
  formValidError.value = "";
  try {
    const payload: CustomManagerConfig = {
      id: form.id.trim(),
      display_name: form.display_name.trim(),
      description: form.description.trim(),
      cache_path: form.cache_path.trim(),
      detection_note:
        form.detection_note && form.detection_note.trim() ? form.detection_note.trim() : null,
    };
    await validateCustom(payload);
    list.value = await upsertCustomManager(payload);
    emit("saved");
    cancelEditor();
  } catch (e) {
    formValidError.value = String(e);
  } finally {
    submitting.value = false;
  }
}

function askDelete(c: CustomManagerConfig) {
  deleteConfirm.value = { visible: true, id: c.id };
}

async function doDelete() {
  deleteConfirm.value.visible = false;
  try {
    const refreshAfter = selectedAfterDelete(deleteConfirm.value.id);
    list.value = await deleteCustomManager(deleteConfirm.value.id);
    if (refreshAfter) {
      emit("saved");
    }
  } catch (e) {
    error.value = String(e);
  }
}

function selectedAfterDelete(deletedId: string): boolean {
  // 外层 App 里 saved 时会重新 loadManagers 并刷新选中；这里无需区分
  void deletedId;
  return true;
}
</script>

<template>
  <div v-if="visible" class="dialog-mask">
    <div class="dialog dialog-lg">
      <div class="dlg-head">
        <h3>自定义管理器</h3>
        <button class="btn btn-ghost" @click="emit('close')">关闭</button>
      </div>

      <p v-if="error" class="error-line">{{ error }}</p>
      <p v-else class="hint">
        在这里维护用户自定义的包管理器缓存路径。保存后会出现在左侧列表中。
      </p>

      <div class="custom-toolbar">
        <button class="btn btn-primary" @click="startAdd">➕ 新增</button>
      </div>

      <div v-if="loading" class="state">加载中…</div>
      <div v-else-if="!list.length" class="empty">暂无自定义管理器，点击右上角「新增」开始。</div>
      <ul v-else class="custom-list">
        <li v-for="c in list" :key="c.id" class="custom-item">
          <div class="ci-main">
            <div class="ci-title">
              <span class="ci-id">{{ c.id }}</span>
              <span class="ci-name">{{ c.display_name }}</span>
            </div>
            <div class="ci-meta">{{ c.description }}</div>
            <div class="ci-path">{{ c.cache_path }}</div>
          </div>
          <div class="ci-actions">
            <button class="btn btn-mini" @click="startEdit(c)">编辑</button>
            <button class="btn btn-mini btn-danger-line" @click="askDelete(c)">删除</button>
          </div>
        </li>
      </ul>

      <Transition name="editor">
        <div v-if="showEditor" class="editor-panel">
          <h4>{{ isEditing() ? '编辑自定义管理器' : '新增自定义管理器' }}</h4>
          <div class="grid">
            <label>
              <span>ID <em>(唯一，小写字母/数字/—/_)</em></span>
              <input
                v-model="form.id"
                :disabled="isEditing()"
                placeholder="例如 my-pkg-manager"
              />
            </label>
            <label>
              <span>显示名称</span>
              <input v-model="form.display_name" placeholder="例如 My Package Manager" />
            </label>
            <label>
              <span>描述</span>
              <input v-model="form.description" placeholder="一句话说明这个缓存的作用" />
            </label>
            <label class="full">
              <span>缓存路径（绝对路径）</span>
              <input
                v-model="form.cache_path"
                placeholder="例如 C:\Users\you\.cache 或 /Users/you/.cache"
              />
            </label>
            <label class="full">
              <span>检测说明（可选）</span>
              <input v-model="form.detection_note" placeholder="用户可在界面看到这个提示" />
            </label>
          </div>
          <p v-if="formValidError" class="error-line">{{ formValidError }}</p>
          <div class="editor-actions">
            <button class="btn btn-ghost" :disabled="submitting" @click="cancelEditor">
              取消
            </button>
            <button class="btn btn-primary" :disabled="submitting" @click="submit">
              {{ submitting ? "保存中…" : "保存" }}
            </button>
          </div>
        </div>
      </Transition>
    </div>

    <ConfirmDialog
      :visible="deleteConfirm.visible"
      title="删除自定义管理器"
      :message="`确定要删除该自定义管理器吗？（只会删除配置，不会删除实际的缓存文件。）`"
      confirm-text="删除"
      @cancel="deleteConfirm.visible = false"
      @confirm="doDelete"
    />
  </div>
</template>
