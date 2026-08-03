// JavaScript 生态：npm / Yarn / pnpm
use super::PackageManager;
use super::common::{first_existing, home_dir, local_app_data, run_command};
use std::path::PathBuf;

pub struct Npm;

impl PackageManager for Npm {
    fn id(&self) -> &str {
        "npm"
    }
    fn display_name(&self) -> &str {
        "npm"
    }
    fn description(&self) -> &str {
        "Node.js 包管理器缓存"
    }
    fn command_name(&self) -> &str {
        "npm"
    }
    fn resolve_cache_path(&self) -> Result<PathBuf, String> {
        match run_command("npm", &["config", "get", "cache"]) {
            Ok(out) if !out.is_empty() && out != "undefined" => Ok(PathBuf::from(out)),
            _ => {
                if cfg!(target_os = "windows") {
                    local_app_data()
                        .map(|p| p.join("npm-cache"))
                        .ok_or_else(|| "无法确定 npm 缓存路径".to_string())
                } else {
                    home_dir()
                        .map(|p| p.join(".npm"))
                        .ok_or_else(|| "无法确定 npm 缓存路径".to_string())
                }
            }
        }
    }
    fn detection_note(&self) -> Option<String> {
        Some("缓存路径来自 `npm config get cache`，未安装 npm 时回退到默认位置".to_string())
    }
}

pub struct Yarn;

impl PackageManager for Yarn {
    fn id(&self) -> &str {
        "yarn"
    }
    fn display_name(&self) -> &str {
        "Yarn"
    }
    fn description(&self) -> &str {
        "Yarn 包缓存（兼容 classic 与 berry）"
    }
    fn command_name(&self) -> &str {
        "yarn"
    }
    fn resolve_cache_path(&self) -> Result<PathBuf, String> {
        if let Ok(out) = run_command("yarn", &["config", "get", "cache-folder"]) {
            let t = out.trim();
            if !t.is_empty() && t != "undefined" && t != "null" {
                let p = PathBuf::from(t);
                if p.is_absolute() && p.exists() {
                    return Ok(p);
                }
            }
        }
        let mut candidates: Vec<PathBuf> = Vec::new();
        if let Some(h) = home_dir() {
            candidates.push(h.join(".yarn").join("cache"));
            candidates.push(h.join(".yarn").join("berry").join("cache"));
        }
        if cfg!(target_os = "windows") {
            if let Some(la) = local_app_data() {
                candidates.push(la.join("Yarn").join("Cache"));
            }
        }
        Ok(first_existing(candidates))
    }
    fn detection_note(&self) -> Option<String> {
        Some("优先读取 `yarn config get cache-folder`，未配置时探测 classic/berry 默认位置".to_string())
    }
}

pub struct Pnpm;

impl PackageManager for Pnpm {
    fn id(&self) -> &str {
        "pnpm"
    }
    fn display_name(&self) -> &str {
        "pnpm"
    }
    fn description(&self) -> &str {
        "pnpm 内容寻址存储（store）"
    }
    fn command_name(&self) -> &str {
        "pnpm"
    }
    fn resolve_cache_path(&self) -> Result<PathBuf, String> {
        if let Ok(out) = run_command("pnpm", &["store", "path"]) {
            let t = out.trim();
            if !t.is_empty() {
                let p = PathBuf::from(t);
                if p.is_absolute() {
                    return Ok(p);
                }
            }
        }
        let candidates = if cfg!(target_os = "windows") {
            vec![
                local_app_data().map(|p| p.join("pnpm").join("store")),
                home_dir().map(|p| p.join(".pnpm-store")),
            ]
            .into_iter()
            .flatten()
            .collect()
        } else {
            vec![
                home_dir().map(|p| p.join(".local").join("share").join("pnpm").join("store")),
                home_dir().map(|p| p.join(".pnpm-store")),
            ]
            .into_iter()
            .flatten()
            .collect()
        };
        Ok(first_existing(candidates))
    }
    fn detection_note(&self) -> Option<String> {
        Some("store 路径来自 `pnpm store path`；清理后已链接项目可能需重新执行 `pnpm install`".to_string())
    }
}
