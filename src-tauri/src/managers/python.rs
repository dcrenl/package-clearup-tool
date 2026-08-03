// Python 生态：pip / Poetry / uv / Conda
use super::PackageManager;
use super::common::{first_existing, home_dir, local_app_data, normalize_path_str, run_command, tool_cache_dir, which_command};
use std::path::PathBuf;

pub struct Pip;

impl PackageManager for Pip {
    fn id(&self) -> &str {
        "pip"
    }
    fn display_name(&self) -> &str {
        "pip"
    }
    fn description(&self) -> &str {
        "pip 缓存（含 HTTP 下载与 wheels）"
    }
    fn command_name(&self) -> &str {
        "pip"
    }
    /// 优先调用 `pip cache dir` 获取准确路径，否则退回默认路径
    fn resolve_cache_path(&self) -> Result<PathBuf, String> {
        // 1. PIP_CACHE_DIR 环境变量
        if let Some(p) = std::env::var_os("PIP_CACHE_DIR")
            .filter(|s| !s.is_empty())
            .map(PathBuf::from)
        {
            return Ok(p);
        }
        // 2. 调用 pip cache dir（无论 Windows/macOS/Linux 都能返回准确路径）
        if which_command("pip") {
            if let Ok(out) = run_command("pip", &["cache", "dir"]) {
                let line = out.lines().next().unwrap_or("").trim();
                if !line.is_empty() {
                    return Ok(PathBuf::from(normalize_path_str(line)));
                }
            }
        }
        // 3. 兼容 python -m pip
        if which_command("python") {
            if let Ok(out) = run_command("python", &["-m", "pip", "cache", "dir"]) {
                let line = out.lines().next().unwrap_or("").trim();
                if !line.is_empty() {
                    return Ok(PathBuf::from(normalize_path_str(line)));
                }
            }
        }
        // 4. 回退默认路径（与 tool_cache_dir 逻辑一致）
        if cfg!(target_os = "windows") {
            if let Some(la) = local_app_data() {
                return Ok(la.join("pip").join("Cache"));
            }
        }
        if let Some(home) = home_dir() {
            return Ok(home.join(".cache").join("pip"));
        }
        Ok(PathBuf::from("."))
    }
    fn detection_note(&self) -> Option<String> {
        Some("路径优先来自 `pip cache dir` 命令，回退 PIP_CACHE_DIR / 默认路径".to_string())
    }
}

pub struct Poetry;

impl PackageManager for Poetry {
    fn id(&self) -> &str {
        "poetry"
    }
    fn display_name(&self) -> &str {
        "Poetry"
    }
    fn description(&self) -> &str {
        "Poetry 依赖与缓存目录"
    }
    fn command_name(&self) -> &str {
        "poetry"
    }
    fn resolve_cache_path(&self) -> Result<PathBuf, String> {
        Ok(tool_cache_dir(
            "POETRY_CACHE_DIR",
            "pypoetry/Cache",
            "pypoetry",
        ))
    }
}

pub struct Uv;

impl PackageManager for Uv {
    fn id(&self) -> &str {
        "uv"
    }
    fn display_name(&self) -> &str {
        "uv"
    }
    fn description(&self) -> &str {
        "Astral uv 包缓存"
    }
    fn command_name(&self) -> &str {
        "uv"
    }
    fn resolve_cache_path(&self) -> Result<PathBuf, String> {
        Ok(tool_cache_dir("UV_CACHE_DIR", "uv", "uv"))
    }
}

pub struct Conda;

impl PackageManager for Conda {
    fn id(&self) -> &str {
        "conda"
    }
    fn display_name(&self) -> &str {
        "Conda"
    }
    fn description(&self) -> &str {
        "Conda 包缓存（pkgs）"
    }
    fn command_name(&self) -> &str {
        "conda"
    }
    fn resolve_cache_path(&self) -> Result<PathBuf, String> {
        // CONDA_PKGS_DIRS 可含多个路径（OS 路径分隔符分隔），取第一个
        if let Some(s) = std::env::var_os("CONDA_PKGS_DIRS") {
            let sep = if cfg!(target_os = "windows") { ';' } else { ':' };
            if let Some(first) = s.to_string_lossy().split(sep).next() {
                let trimmed = first.trim();
                if !trimmed.is_empty() {
                    return Ok(PathBuf::from(trimmed));
                }
            }
        }
        let home = home_dir().ok_or("无法获取用户主目录")?;
        let candidates = vec![
            home.join("miniconda3").join("pkgs"),
            home.join("anaconda3").join("pkgs"),
            home.join("miniconda").join("pkgs"),
            home.join("anaconda").join("pkgs"),
            home.join(".conda").join("pkgs"),
        ];
        Ok(first_existing(candidates))
    }
    fn detection_note(&self) -> Option<String> {
        Some("读取 CONDA_PKGS_DIRS 或探测常见安装目录下的 pkgs；自定义路径请设置该环境变量".to_string())
    }
}
