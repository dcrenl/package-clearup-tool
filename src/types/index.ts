// 与 Rust 后端共用的数据结构
export interface CacheEntry {
  name: string;
  path: string;
  size: number;
  modified: number | null;
  item_count: number;
}

export interface CacheInfo {
  manager: string;
  display_name: string;
  cache_path: string;
  exists: boolean;
  /** 包管理器 CLI 是否可用（未安装时为 false） */
  available: boolean;
  total_size: number;
  total_items: number;
  entries: CacheEntry[];
  detection_note: string | null;
  /** 不可用时的原因说明 */
  unavailable_reason: string | null;
}

export interface CleanResult {
  manager: string;
  target: string | null;
  freed_bytes: number;
  removed_items: number;
  errors: string[];
}

export interface ManagerMeta {
  id: string;
  display_name: string;
  description: string;
  custom: boolean;
}

export interface CustomManagerConfig {
  id: string;
  display_name: string;
  description: string;
  cache_path: string;
  detection_note: string | null;
}
