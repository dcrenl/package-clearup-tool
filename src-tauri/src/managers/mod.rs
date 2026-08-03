// 包管理器抽象与分发
pub mod common;
pub mod custom;
pub mod dotnet;
pub mod golang;
pub mod javascript;
pub mod jvm;
pub mod php;
pub mod python;
pub mod rust;

use common::{
    which_command, clean_path, dir_size, is_builtin, list_entries, normalize_path_buf,
    CacheEntry, CacheInfo, CleanResult, CustomManagerConfig, ManagerMeta,
};
use custom::CustomPackageManager;
use std::path::PathBuf;

/// 包管理器接口：每种管理器只需提供元信息与缓存路径解析
pub trait PackageManager: Send + Sync {
    fn id(&self) -> &str;
    fn display_name(&self) -> &str;
    fn description(&self) -> &str;
    /// 解析缓存根路径（可能调用外部命令，如 `npm config get cache`）
    fn resolve_cache_path(&self) -> Result<PathBuf, String>;
    /// 路径检测说明，展示给用户
    fn detection_note(&self) -> Option<String> {
        None
    }
    /// 包管理器对应的 CLI 命令名（空字符串表示无需 CLI，如用户自定义路径）
    fn command_name(&self) -> &str {
        ""
    }
    /// 检查 CLI 是否在 PATH 中可用
    fn command_available(&self) -> bool {
        which_command(self.command_name())
    }

    /// 扫描缓存目录，汇总大小与一级子条目
    fn info(&self) -> Result<CacheInfo, String> {
        let cli_available = self.command_available();
        let path = match self.resolve_cache_path() {
            Ok(p) => p,
            Err(e) if !cli_available => {
                // CLI 不可用且路径解析也失败：标记为不可用
                return Ok(CacheInfo {
                    manager: self.id().to_string(),
                    display_name: self.display_name().to_string(),
                    cache_path: String::new(),
                    exists: false,
                    available: false,
                    total_size: 0,
                    total_items: 0,
                    entries: Vec::new(),
                    detection_note: self.detection_note(),
                    unavailable_reason: Some(format!(
                        "{} 未安装或不在 PATH 中（{}）",
                        self.display_name(),
                        e
                    )),
                });
            }
            Err(e) => return Err(e),
        };
        let exists = path.exists();
        let entries: Vec<CacheEntry> = if exists { list_entries(&path) } else { Vec::new() };
        let (total_size, total_items) = if exists { dir_size(&path) } else { (0, 0) };
        // 规则：CLI 可用 → 算可用；CLI 不可用但缓存目录存在 → 也算可用（文件系统层面可清理）
        let available = cli_available || exists;
        // 仅当 CLI 不可用且目录也不存在时才标不可用原因
        let unavailable_reason = if !available {
            Some(format!(
                "{} 未安装或不在 PATH 中，以下为默认缓存路径",
                self.display_name()
            ))
        } else if !cli_available && exists {
            Some(format!(
                "{} 未安装或不在 PATH 中，检测到缓存目录存在，可直接清理",
                self.display_name()
            ))
        } else {
            None
        };
        Ok(CacheInfo {
            manager: self.id().to_string(),
            display_name: self.display_name().to_string(),
            cache_path: normalize_path_buf(&path),
            exists,
            available,
            total_size,
            total_items,
            entries,
            detection_note: self.detection_note(),
            unavailable_reason,
        })
    }

    /// 清理缓存：target 为 None 时清空根目录下所有内容（保留根目录）；
    /// target 为 Some(name) 时仅删除该子条目，并校验路径不得越出根目录
    fn clean(&self, target: Option<&str>) -> Result<CleanResult, String> {
        let root = self.resolve_cache_path()?;
        if !root.exists() {
            return Ok(CleanResult {
                manager: self.id().to_string(),
                target: target.map(str::to_string),
                freed_bytes: 0,
                removed_items: 0,
                errors: vec!["缓存目录不存在".to_string()],
            });
        }
        // CLI 不可用时仍允许清理（直接走文件系统删除），但给出一条提示
        let cli_available = self.command_available() || self.command_name().is_empty();
        let (mut freed, mut removed, mut errors) = (0u64, 0u64, Vec::new());
        if !cli_available {
            errors.push(format!(
                "提示：{} CLI 不可用，将直接删除文件（不调用 CLI 官方清理命令）",
                self.display_name()
            ));
        }

        match target {
            None => {
                let Ok(rd) = std::fs::read_dir(&root) else {
                    return Err(format!("读取目录失败: {}", root.display()));
                };
                for entry in rd.flatten() {
                    let p = entry.path();
                    let (s, c, mut errs) = clean_path(&p);
                    freed += s;
                    removed += c;
                    errors.append(&mut errs);
                }
            }
            Some(name) => {
                let target_path = root.join(name);
                if !target_path.exists() {
                    return Err(format!("目标条目不存在: {}", name));
                }
                // 路径越界校验，防止通过 ../ 逃逸
                let canon_root = root.canonicalize().unwrap_or_else(|_| root.clone());
                let canon_target = target_path
                    .canonicalize()
                    .map_err(|e| format!("解析路径失败: {}", e))?;
                if !canon_target.starts_with(&canon_root) {
                    return Err("非法的目标路径".to_string());
                }
                let (s, c, errs) = clean_path(&target_path);
                freed += s;
                removed += c;
                errors.extend(errs);
            }
        }

        Ok(CleanResult {
            manager: self.id().to_string(),
            target: target.map(str::to_string),
            freed_bytes: freed,
            removed_items: removed,
            errors,
        })
    }
}

/// 内置管理器列表（固定 13 个）
fn builtin_mgrs() -> Vec<Box<dyn PackageManager>> {
    vec![
        Box::new(javascript::Npm),
        Box::new(javascript::Yarn),
        Box::new(javascript::Pnpm),
        Box::new(python::Pip),
        Box::new(python::Poetry),
        Box::new(python::Uv),
        Box::new(python::Conda),
        Box::new(jvm::Maven),
        Box::new(jvm::Gradle),
        Box::new(rust::Cargo),
        Box::new(golang::Go),
        Box::new(php::Composer),
        Box::new(dotnet::NuGet),
    ]
}

/// 合并内置与自定义的元信息列表（内置在前，自定义按 id 排序在后）
pub fn list_managers(customs: &[CustomManagerConfig]) -> Vec<ManagerMeta> {
    let mut out = Vec::new();
    for m in builtin_mgrs() {
        out.push(ManagerMeta {
            id: m.id().to_string(),
            display_name: m.display_name().to_string(),
            description: m.description().to_string(),
            custom: false,
        });
    }
    let mut custom_metas: Vec<ManagerMeta> = customs
        .iter()
        .map(|c| ManagerMeta {
            id: c.id.clone(),
            display_name: c.display_name.clone(),
            description: c.description.clone(),
            custom: true,
        })
        .collect();
    custom_metas.sort_by(|a, b| a.id.cmp(&b.id));
    out.extend(custom_metas);
    out
}

/// 按 id 获取包管理器实例（自定义 id 优先匹配自定义列表，避免和内置冲突——
/// 但 CRUD 阶段已经禁止 id 等于内置，这里仍给内置优先）
pub fn get_manager(id: &str, customs: &[CustomManagerConfig]) -> Option<Box<dyn PackageManager>> {
    if is_builtin(id) {
        return builtin_mgrs().into_iter().find(|m| m.id() == id);
    }
    customs
        .iter()
        .find(|c| c.id == id)
        .cloned()
        .map(|cfg| Box::new(CustomPackageManager::new(cfg)) as Box<dyn PackageManager>)
}
