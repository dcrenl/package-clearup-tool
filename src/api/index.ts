import { invoke } from "@tauri-apps/api/core";
import type {
  CacheInfo,
  CleanResult,
  CustomManagerConfig,
  ManagerMeta,
} from "../types";

export const listPackageManagers = () =>
  invoke<ManagerMeta[]>("list_package_managers");

export const listCustomManagers = () =>
  invoke<CustomManagerConfig[]>("list_custom_managers");

export const validateCustom = (cfg: CustomManagerConfig) =>
  invoke<void>("validate_custom", { cfg });

export const upsertCustomManager = (cfg: CustomManagerConfig) =>
  invoke<CustomManagerConfig[]>("upsert_custom_manager", { cfg });

export const deleteCustomManager = (id: string) =>
  invoke<CustomManagerConfig[]>("delete_custom_manager", { id });

export const getCacheInfo = (manager: string) =>
  invoke<CacheInfo>("get_cache_info", { manager });

export const cleanCache = (manager: string, target: string | null) =>
  invoke<CleanResult>("clean_cache", { manager, target });

export const openPath = (path: string) =>
  invoke<void>("open_path", { path });
