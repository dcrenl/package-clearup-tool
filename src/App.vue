<script setup lang="ts">
import { computed, onMounted, ref } from "vue";
import ConfirmDialog from "./components/ConfirmDialog.vue";
import CustomManagersDialog from "./components/CustomManagersDialog.vue";
import Dashboard from "./components/Dashboard.vue";
import { cleanCache, getCacheInfo, listPackageManagers, openPath } from "./api";
import type { CacheInfo, ManagerMeta } from "./types";

const OVERVIEW_ID = "__overview__";

const managers = ref<ManagerMeta[]>([]);
const selectedId = ref("");
// 每个管理器 id -> 是否可用（由 Dashboard 扫描后同步，侧边栏直接读取）
const availabilityMap = ref<Map<string, boolean>>(new Map());
const info = ref<CacheInfo | null>(null);
const loading = ref(false);
const cleaning = ref(false);
const errorMsg = ref("");
const searchQuery = ref("");
const toast = ref<{ msg: string; kind: "ok" | "err" } | null>(null);

const confirm = ref<{
  visible: boolean;
  title: string;
  message: string;
  onConfirm: () => void;
}>({ visible: false, title: "", message: "", onConfirm: () => {} });

const customDlgVisible = ref(false);
const dashboardRef = ref<InstanceType<typeof Dashboard> | null>(null);

async function onCustomSaved() {
  const prevSelected = selectedId.value;
  try {
    managers.value = await listPackageManagers();
    if (prevSelected === OVERVIEW_ID) {
      // 保持概览页即可
      return;
    }
    if (!managers.value.some((m) => m.id === prevSelected)) {
      // 概览作为第一个默认项
      selectedId.value = OVERVIEW_ID;
      info.value = null;
    } else {
      await refresh();
    }
  } catch (e) {
    errorMsg.value = String(e);
  }
}

const selectedManager = computed(
  () => managers.value.find((m) => m.id === selectedId.value) ?? null
);

const isOverview = computed(() => selectedId.value === OVERVIEW_ID);

function formatBytes(bytes: number): string {
  if (!bytes) return "0 B";
  const k = 1024;
  const units = ["B", "KB", "MB", "GB", "TB"];
  const i = Math.min(Math.floor(Math.log(bytes) / Math.log(k)), units.length - 1);
  const v = bytes / Math.pow(k, i);
  return `${v.toFixed(i === 0 ? 0 : 2)} ${units[i]}`;
}

function formatDate(sec: number | null): string {
  if (!sec) return "-";
  return new Date(sec * 1000).toLocaleString();
}

function showToast(msg: string, kind: "ok" | "err" = "ok") {
  toast.value = { msg, kind };
  window.setTimeout(() => (toast.value = null), 3800);
}

async function loadManagers() {
  try {
    managers.value = await listPackageManagers();
    if (!selectedId.value) {
      selectedId.value = OVERVIEW_ID;
    } else if (
      selectedId.value !== OVERVIEW_ID &&
      !managers.value.some((m) => m.id === selectedId.value)
    ) {
      selectedId.value = OVERVIEW_ID;
    }
  } catch (e) {
    errorMsg.value = String(e);
  }
}

async function selectManager(id: string) {
  selectedId.value = id;
  info.value = null;
  errorMsg.value = "";
  searchQuery.value = "";
  loading.value = true;
  try {
    info.value = await getCacheInfo(id);
  } catch (e) {
    errorMsg.value = String(e);
  } finally {
    loading.value = false;
  }
}

// 侧边栏使用：判断某个管理器的 CLI 是否可用
function isMgrAvailable(id: string): boolean {
  // 优先使用 Dashboard 同步过来的全量状态
  if (availabilityMap.value.has(id)) {
    return availabilityMap.value.get(id) === true;
  }
  // 当前选中的管理器如果已经加载过，使用其 available 字段
  if (info.value && info.value.manager === id) {
    return info.value.available;
  }
  // 否则默认视为可用（避免未扫描时全部标红）
  return true;
}

// 包管理器 -> 生态分类 key（用于 CSS 配色）
function ecoKeyOf(id: string): string {
  switch (id) {
    case "npm":
    case "yarn":
    case "pnpm":
      return "js";
    case "pip":
    case "poetry":
    case "uv":
    case "conda":
      return "python";
    case "maven":
    case "gradle":
      return "jvm";
    case "cargo":
      return "rust";
    case "go":
      return "go";
    case "composer":
      return "php";
    case "nuget":
      return "dotnet";
    default:
      return id.startsWith("custom_") ? "custom" : "other";
  }
}

// 包管理器 -> 生态分类 展示名称（语言名）
function ecoLabelOf(id: string): string {
  switch (ecoKeyOf(id)) {
    case "js":
      return "Node.js";
    case "python":
      return "Python";
    case "jvm":
      return "JVM";
    case "rust":
      return "Rust";
    case "go":
      return "Go";
    case "php":
      return "PHP";
    case "dotnet":
      return ".NET";
    case "custom":
      return "自定义";
    default:
      return "其他";
  }
}

// Dashboard 扫描完成时同步可用性状态
function onAvailabilityUpdated(map: Map<string, boolean>) {
  availabilityMap.value = new Map(map);
}

async function refresh() {
  if (selectedId.value && selectedId.value !== OVERVIEW_ID) {
    await selectManager(selectedId.value);
  }
}

// 模糊搜索过滤后的条目
const filteredEntries = computed(() => {
  if (!info.value?.entries) return [];
  const q = searchQuery.value.trim().toLowerCase();
  if (!q) return info.value.entries;
  return info.value.entries.filter(
    (e) => e.name.toLowerCase().includes(q) || e.path.toLowerCase().includes(q),
  );
});

// 搜索结果的总大小
const filteredTotalSize = computed(() =>
  filteredEntries.value.reduce((sum, e) => sum + e.size, 0),
);

// 按搜索结果批量删除
function askCleanFiltered() {
  const entries = filteredEntries.value;
  if (!entries.length) return;
  const names = entries.map((e) => e.name);
  const totalSize = filteredTotalSize.value;
  confirm.value = {
    visible: true,
    title: `清理 ${entries.length} 个搜索结果`,
    message: `将删除以下 ${names.length} 个条目（约 ${formatBytes(totalSize)}）：\n${names.slice(0, 10).join("、")}${names.length > 10 ? ` … 等 ${names.length} 项` : ""}\n此操作不可撤销，确定继续？`,
    onConfirm: () => doCleanFiltered(names),
  };
}

async function doCleanFiltered(names: string[]) {
  confirm.value.visible = false;
  if (!selectedId.value) return;
  cleaning.value = true;
  let totalFreed = 0;
  let totalRemoved = 0;
  const allErrors: string[] = [];
  for (const name of names) {
    try {
      const res = await cleanCache(selectedId.value, name);
      totalFreed += res.freed_bytes;
      totalRemoved += res.removed_items;
      if (res.errors.length) allErrors.push(...res.errors);
    } catch (e) {
      allErrors.push(String(e));
    }
  }
  const tail = allErrors.length ? `，${allErrors.length} 项失败` : "";
  showToast(`已释放 ${formatBytes(totalFreed)}（删除 ${totalRemoved} 项${tail}）`, allErrors.length ? "err" : "ok");
  await refresh();
  // 同步更新概览页缓存
  if (info.value) {
    dashboardRef.value?.updateManagerInfo(selectedId.value, info.value);
  }
  cleaning.value = false;
}

function askCleanAll() {
  if (!info.value || !info.value.exists) return;
  confirm.value = {
    visible: true,
    title: `清理全部 ${info.value.display_name} 缓存`,
    message: `将删除以下目录中的所有内容（约 ${formatBytes(info.value.total_size)}）：\n${info.value.cache_path}\n此操作不可撤销，确定继续？`,
    onConfirm: () => doClean(null),
  };
}

function askCleanEntry(name: string, size: number) {
  confirm.value = {
    visible: true,
    title: `清理条目 ${name}`,
    message: `将删除该条目（约 ${formatBytes(size)}），此操作不可撤销，确定继续？`,
    onConfirm: () => doClean(name),
  };
}

async function doClean(target: string | null) {
  confirm.value.visible = false;
  if (!selectedId.value) return;
  cleaning.value = true;
  try {
    const res = await cleanCache(selectedId.value, target);
    const tail = res.errors.length ? `，${res.errors.length} 项失败` : "";
    showToast(`已释放 ${formatBytes(res.freed_bytes)}（删除 ${res.removed_items} 项${tail}）`, res.errors.length ? "err" : "ok");
    if (res.errors.length) console.warn(res.errors);
    await refresh();
    // 同步更新概览页缓存（无需全量重扫）
    if (info.value) {
      dashboardRef.value?.updateManagerInfo(selectedId.value, info.value);
    }
  } catch (e) {
    showToast(`清理失败: ${e}`, "err");
  } finally {
    cleaning.value = false;
  }
}

onMounted(loadManagers);
</script>

<template>
  <div class="app">
    <header class="app-header">
      <div class="brand">
        <span class="logo">🧹</span>
        <div>
          <h1>包清理工具</h1>
          <p class="subtitle">查看与清理 npm / Yarn / pnpm / pip / Poetry / uv / Conda / Maven / Gradle / Cargo / Go / Composer / NuGet 缓存，支持自定义</p>
        </div>
      </div>
      <div class="header-actions">
        <button class="btn btn-ghost" @click="customDlgVisible = true">自定义管理器</button>
      </div>
    </header>

    <div class="body">
      <aside class="sidebar">
        <h2 class="sidebar-title">导航</h2>
        <button
          class="mgr-item"
          :class="{ active: isOverview, overview: true }"
          @click="selectedId = OVERVIEW_ID"
        >
          <span class="mgr-name">📊 概览</span>
          <span class="mgr-desc">所有包管理器占用统计</span>
        </button>
        <h3 class="sidebar-sub">包管理器</h3>
        <button
          v-for="m in managers"
          :key="m.id"
          class="mgr-item"
          :class="{
            active: m.id === selectedId,
            custom: m.custom,
            unavailable: !isMgrAvailable(m.id)
          }"
          @click="selectManager(m.id)"
        >
          <div class="mgr-row-top">
            <span class="mgr-name">
              {{ m.display_name }}
              <span v-if="m.custom" class="badge">自定义</span>
              <span v-if="!isMgrAvailable(m.id)" class="tag tag-danger mgr-tag-small">未安装</span>
            </span>
            <span class="mgr-eco-tag" :class="'eco-' + ecoKeyOf(m.id)">
              {{ ecoLabelOf(m.id) }}
            </span>
          </div>
          <span class="mgr-desc">{{ m.description }}</span>
        </button>
      </aside>

      <main class="main">
        <Dashboard
          v-show="isOverview"
          ref="dashboardRef"
          @select-manager="selectManager($event)"
          @availability-updated="onAvailabilityUpdated"
        />
        <template v-if="!isOverview && loading">
          <div class="state state-loading">
            <div class="spinner"></div>
            <span>正在扫描缓存信息…</span>
          </div>
        </template>
        <template v-else-if="!isOverview && errorMsg">
          <div class="state state-error">{{ errorMsg }}</div>
        </template>
        <template v-else-if="!isOverview && info">
          <div v-if="!info.available" class="unavailable-banner">
            <div class="ub-icon">⚠️</div>
            <div class="ub-body">
              <div class="ub-title">{{ info.display_name }} 未安装或不在 PATH 中</div>
              <div v-if="info.unavailable_reason" class="ub-reason">{{ info.unavailable_reason }}</div>
              <div class="ub-hint">
                该包管理器的 CLI 工具未检测到，无法执行清理操作。以下展示的是默认缓存路径，仅供参考。
              </div>
            </div>
          </div>

          <div class="info-head">
            <div>
              <h2>
                {{ info.display_name }} 缓存
                <span v-if="!info.available" class="tag tag-danger" style="margin-left:8px;">不可用</span>
              </h2>
              <p v-if="selectedManager" class="mgr-title-desc">{{ selectedManager.description }}</p>
              <p
                v-if="info.cache_path"
                class="path"
                :class="{ clickable: info.exists && info.available }"
                @click="info.exists && info.available && openPath(info.cache_path)"
                :title="info.exists && info.available ? '点击在资源管理器中打开' : ''"
              >
                {{ info.cache_path }}
              </p>
              <p v-if="!info.cache_path" class="path">（未检测到缓存路径）</p>
              <p v-if="info.detection_note" class="note">{{ info.detection_note }}</p>
            </div>
            <div class="actions">
              <button class="btn btn-ghost" :disabled="cleaning" @click="refresh">刷新</button>
              <button
                class="btn btn-danger"
                :disabled="!info.available || !info.exists || cleaning || info.total_size === 0"
                @click="askCleanAll"
              >清理全部</button>
            </div>
          </div>

          <div v-if="!info.available" class="empty">
            该包管理器的 CLI 未安装或不在系统 PATH 中，无法执行清理。
          </div>
          <div v-else-if="!info.exists" class="empty">
            该缓存目录不存在，可能尚未生成任何缓存。
          </div>
          <div v-else class="summary">
            <div class="stat">
              <span class="stat-label">总大小</span>
              <span class="stat-value">{{ formatBytes(info.total_size) }}</span>
            </div>
            <div class="stat">
              <span class="stat-label">文件数</span>
              <span class="stat-value">{{ info.total_items.toLocaleString() }}</span>
            </div>
            <div class="stat">
              <span class="stat-label">条目数</span>
              <span class="stat-value">{{ info.entries.length }}</span>
            </div>
          </div>

          <div v-if="info.available && info.exists && info.entries.length" class="entries">
            <div class="entries-head">
              <span>条目（按大小降序）</span>
              <div class="entries-search">
                <input
                  v-model="searchQuery"
                  type="text"
                  class="search-input"
                  placeholder="搜索条目名称或路径…"
                />
                <button
                  v-if="searchQuery"
                  class="search-clear"
                  @click="searchQuery = ''"
                >×</button>
              </div>
              <button
                v-if="searchQuery && filteredEntries.length"
                class="btn btn-mini btn-danger"
                :disabled="cleaning"
                @click="askCleanFiltered"
              >清理搜索结果 ({{ filteredEntries.length }})</button>
            </div>
            <div v-if="searchQuery" class="search-summary">
              匹配 {{ filteredEntries.length }} / {{ info.entries.length }} 项 · 合计 {{ formatBytes(filteredTotalSize) }}
            </div>
            <ul class="entry-list">
              <li v-for="e in filteredEntries" :key="e.path" class="entry">
                <div class="entry-main">
                  <span class="entry-name" :title="e.path">{{ e.name }}</span>
                  <span class="entry-meta">{{ formatBytes(e.size) }} · {{ e.item_count }} 文件 · {{ formatDate(e.modified) }}</span>
                </div>
                <button class="btn btn-mini" :disabled="cleaning" @click="askCleanEntry(e.name, e.size)">清理</button>
              </li>
              <li v-if="searchQuery && !filteredEntries.length" class="entry-empty">
                未匹配到任何条目
              </li>
            </ul>
          </div>
        </template>
        <template v-else-if="!isOverview">
          <div class="state">请选择一个包管理器</div>
        </template>
      </main>
    </div>

    <ConfirmDialog
      :visible="confirm.visible"
      :title="confirm.title"
      :message="confirm.message"
      @confirm="confirm.onConfirm()"
      @cancel="confirm.visible = false"
    />

    <Transition name="toast">
      <div v-if="toast" class="toast" :class="toast.kind">{{ toast.msg }}</div>
    </Transition>

    <CustomManagersDialog
      :visible="customDlgVisible"
      @close="customDlgVisible = false"
      @saved="onCustomSaved"
    />
  </div>
</template>
