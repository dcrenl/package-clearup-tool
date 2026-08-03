<script setup lang="ts">
import { computed, onMounted, ref } from "vue";
import { getCacheInfo, listPackageManagers } from "../api";
import type { CacheInfo, ManagerMeta } from "../types";

const emit = defineEmits<{
  selectManager: [id: string];
  availabilityUpdated: [map: Map<string, boolean>];
}>();

const managers = ref<ManagerMeta[]>([]);
const infoMap = ref<Map<string, CacheInfo>>(new Map());
// 本地维护可用性状态，每扫描完一个就 emit 给外层
const availability = ref<Map<string, boolean>>(new Map());
const loading = ref(false);
const progress = ref({ done: 0, total: 0, current: "" });
const refreshError = ref("");
const filter = ref<"all" | "nonempty" | "empty" | "unavailable">("all");

function fmtBytes(n: number): string {
  if (!Number.isFinite(n) || n <= 0) return "0 B";
  const units = ["B", "KB", "MB", "GB", "TB", "PB"];
  let i = 0;
  let v = n;
  while (v >= 1024 && i < units.length - 1) {
    v /= 1024;
    i++;
  }
  return `${v.toFixed(v >= 100 || i === 0 ? 0 : 2)} ${units[i]}`;
}

function fmtCount(n: number): string {
  if (!Number.isFinite(n)) return "0";
  if (n < 10_000) return n.toString();
  if (n < 1_000_000) return `${(n / 1000).toFixed(1)} K`;
  return `${(n / 1_000_000).toFixed(2)} M`;
}

function ecoOf(id: string): string {
  switch (id) {
    case "npm":
    case "yarn":
    case "pnpm":
      return "JavaScript";
    case "pip":
    case "poetry":
    case "uv":
    case "conda":
      return "Python";
    case "maven":
    case "gradle":
      return "JVM";
    case "cargo":
      return "Rust";
    case "go":
      return "Go";
    case "composer":
      return "PHP";
    case "nuget":
      return "dotnet";
  }
  return "自定义";
}

async function refresh() {
  if (loading.value) return;
  loading.value = true;
  refreshError.value = "";
  try {
    if (!managers.value.length) {
      managers.value = await listPackageManagers();
    }
    const list = managers.value;
    progress.value = { done: 0, total: list.length, current: "" };
    for (const m of list) {
      progress.value.current = m.display_name;
      try {
        const info = await getCacheInfo(m.id);
        infoMap.value.set(m.id, info);
        availability.value.set(m.id, info.available);
      } catch (e) {
        infoMap.value.delete(m.id);
        availability.value.set(m.id, false);
      } finally {
        // 每扫描完一个就实时同步给外层，侧边栏即时更新
        emit("availabilityUpdated", new Map(availability.value));
        progress.value.done += 1;
      }
    }
  } catch (e) {
    refreshError.value = String(e);
  } finally {
    loading.value = false;
    progress.value.current = "";
  }
}

onMounted(refresh);

// 供外部调用：更新单个管理器的缓存信息（清理后同步概览，无需全量重扫）
function updateManagerInfo(id: string, info: CacheInfo) {
  infoMap.value.set(id, info);
  availability.value.set(id, info.available);
  emit("availabilityUpdated", new Map(availability.value));
}

defineExpose({ updateManagerInfo });

const stats = computed(() => {
  let totalSize = 0;
  let totalItems = 0;
  let cachedMgrs = 0;
  let nonEmptyMgrs = 0;
  let missingMgrs = 0;
  let unavailableMgrs = 0;
  const eco = new Map<string, { size: number; items: number; count: number }>();
  for (const m of managers.value) {
    const info = infoMap.value.get(m.id);
    if (!info) continue;
    cachedMgrs += 1;
    if (!info.available) unavailableMgrs += 1;
    else if (info.exists && info.total_size > 0) nonEmptyMgrs += 1;
    else if (!info.exists) missingMgrs += 1;
    totalSize += Number(info.total_size || 0);
    totalItems += Number(info.total_items || 0);
    const k = ecoOf(m.id);
    const prev = eco.get(k) || { size: 0, items: 0, count: 0 };
    prev.size += Number(info.total_size || 0);
    prev.items += Number(info.total_items || 0);
    prev.count += 1;
    eco.set(k, prev);
  }
  const ecoList = [...eco.entries()]
    .map(([name, d]) => ({ name, ...d }))
    .sort((a, b) => b.size - a.size);
  return {
    totalSize,
    totalItems,
    cachedMgrs,
    nonEmptyMgrs,
    missingMgrs,
    unavailableMgrs,
    totalMgrs: managers.value.length,
    ecoList,
  };
});

const rankedRows = computed(() => {
  const rows = managers.value
    .map((m) => ({ meta: m, info: infoMap.value.get(m.id) }))
    .map(({ meta, info }) => {
      const size = Number(info?.total_size || 0);
      const items = Number(info?.total_items || 0);
      const exists = info?.exists ?? false;
      const available = info?.available ?? true;
      return {
        id: meta.id,
        display_name: meta.display_name,
        custom: meta.custom,
        description: meta.description,
        size,
        items,
        exists,
        available,
        loaded: !!info,
        eco: ecoOf(meta.id),
        cache_path: info?.cache_path ?? "",
        detection_note: info?.detection_note,
        unavailable_reason: info?.unavailable_reason,
      };
    });
  if (filter.value === "nonempty") {
    rows.splice(0, rows.length, ...rows.filter((r) => r.available && r.exists && r.size > 0));
  } else if (filter.value === "empty") {
    rows.splice(
      0,
      rows.length,
      ...rows.filter((r) => r.available && (!r.exists || r.size === 0))
    );
  } else if (filter.value === "unavailable") {
    rows.splice(0, rows.length, ...rows.filter((r) => !r.available));
  }
  rows.sort((a, b) => {
    // 不可用的排到最后
    if (a.available !== b.available) return a.available ? -1 : 1;
    return b.size - a.size;
  });
  return rows;
});

const maxSize = computed(() => {
  let best = 0;
  for (const r of rankedRows.value) if (r.available && r.size > best) best = r.size;
  return best;
});

function progressPct(): string {
  if (!progress.value.total) return "0%";
  return `${Math.round((progress.value.done / progress.value.total) * 100)}%`;
}

function go(id: string) {
  emit("selectManager", id);
}
</script>

<template>
  <section class="dashboard">
    <div class="db-head">
      <div>
        <h2>概览</h2>
        <p class="sub">聚合扫描所有包管理器的缓存占用</p>
      </div>
      <div class="db-head-actions">
        <div class="seg">
          <button
            :class="{ active: filter === 'all' }"
            @click="filter = 'all'"
          >全部</button>
          <button
            :class="{ active: filter === 'nonempty' }"
            @click="filter = 'nonempty'"
          >有占用</button>
          <button
            :class="{ active: filter === 'empty' }"
            @click="filter = 'empty'"
          >空缓存</button>
          <button
            :class="{ active: filter === 'unavailable' }"
            @click="filter = 'unavailable'"
          >未安装</button>
        </div>
        <button class="btn btn-primary" :disabled="loading" @click="refresh">
          {{ loading ? "扫描中…" : "重新扫描" }}
        </button>
      </div>
    </div>

    <div
      v-if="loading"
      class="scan-progress"
    >
      <div class="sp-icon">
        <div class="spinner"></div>
      </div>
      <div class="sp-body">
        <div class="sp-row">
          <span class="sp-current">
            {{ progress.current ? `正在扫描 ${progress.current}` : "准备中…" }}
          </span>
          <span class="sp-count">{{ progress.done }} / {{ progress.total }} · {{ progressPct() }}</span>
        </div>
        <div class="bar"><div class="fill" :style="{ width: progressPct() }"></div></div>
      </div>
    </div>

    <p v-if="refreshError" class="error-line">{{ refreshError }}</p>

    <div class="stat-cards">
      <div class="stat-card">
        <div class="sc-label">总占用空间</div>
        <div class="sc-value primary">{{ fmtBytes(stats.totalSize) }}</div>
        <div class="sc-foot">{{ stats.cachedMgrs }} / {{ stats.totalMgrs }} 已扫描</div>
      </div>
      <div class="stat-card">
        <div class="sc-label">文件 / 目录总数</div>
        <div class="sc-value">{{ fmtCount(stats.totalItems) }}</div>
        <div class="sc-foot">全部缓存中的递归计数</div>
      </div>
      <div class="stat-card">
        <div class="sc-label">有缓存的管理器</div>
        <div class="sc-value success">{{ stats.nonEmptyMgrs }}</div>
        <div class="sc-foot">存在目录且占用 > 0 B</div>
      </div>
      <div class="stat-card stat-card-warn">
        <div class="sc-label">未安装 / 不可用</div>
        <div class="sc-value warn">{{ stats.unavailableMgrs }}</div>
        <div class="sc-foot">CLI 不在 PATH 中</div>
      </div>
    </div>

    <div class="panels">
      <div class="panel eco-panel">
        <h3>按生态分布</h3>
        <div v-if="!stats.ecoList.length" class="empty">暂无数据，点击「重新扫描」开始</div>
        <ul v-else class="eco-list">
          <li v-for="e in stats.ecoList" :key="e.name" class="eco-row">
            <div class="eco-name">{{ e.name }}</div>
            <div class="eco-bar">
              <div
                class="eco-fill"
                :style="{ width: stats.totalSize ? (e.size / stats.totalSize * 100) + '%' : '0%' }"
                :class="`eco-${e.name.toLowerCase()}`"
              ></div>
            </div>
            <div class="eco-meta">
              <span class="eco-size">{{ fmtBytes(e.size) }}</span>
              <span class="eco-count">{{ e.count }} 项 · {{ fmtCount(e.items) }}</span>
            </div>
          </li>
        </ul>
      </div>

      <div class="panel rank-panel">
        <h3>管理器占用排行</h3>
        <div v-if="!rankedRows.length" class="empty">暂无匹配数据</div>
        <ul v-else class="rank-list">
          <li
            v-for="(r, idx) in rankedRows"
            :key="r.id"
            class="rank-row"
            :class="{ clickable: r.loaded, unavailable: !r.available }"
            @click="r.loaded && go(r.id)"
          >
            <div class="rank-head">
              <div class="rank-idx" aria-hidden="true">
                <span v-if="!r.available" class="tag tag-warn" style="padding:0 4px;font-size:9px;">!</span>
                <span v-else>{{ idx + 1 }}</span>
              </div>
              <div class="rank-main">
                <div class="rank-title">
                  <span class="rank-name">{{ r.display_name }}</span>
                  <span v-if="r.custom" class="badge">自定义</span>
                  <span class="rank-eco">{{ r.eco }}</span>
                  <span v-if="!r.available" class="tag tag-danger">未安装</span>
                </div>
                <div class="rank-desc">
                  {{ r.description }}
                </div>
              </div>
              <div class="rank-num">
                <div class="rank-size">
                  <template v-if="!r.available">
                    <span class="tag tag-danger">不可用</span>
                  </template>
                  <template v-else-if="r.loaded">
                    {{ fmtBytes(r.size) }}
                  </template>
                  <template v-else>—</template>
                </div>
                <div class="rank-items">
                  <template v-if="!r.available && r.unavailable_reason">
                    <span class="unavailable-reason">{{ r.unavailable_reason }}</span>
                  </template>
                  <template v-else-if="r.loaded">
                    <span v-if="!r.exists" class="tag tag-warn">目录不存在</span>
                    <span v-else>{{ fmtCount(r.items) }} 项</span>
                  </template>
                  <span v-else class="tag tag-dim">未扫描</span>
                </div>
              </div>
            </div>
            <div v-if="r.loaded && r.available" class="rank-bar">
              <div
                class="rank-fill"
                :style="{ width: maxSize ? (r.size / maxSize * 100) + '%' : '0%' }"
                :class="{ zero: r.size === 0 }"
              ></div>
            </div>
            <div v-if="r.cache_path" class="rank-path">
              {{ r.cache_path }}
            </div>
          </li>
        </ul>
      </div>
    </div>
  </section>
</template>
