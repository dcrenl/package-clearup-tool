// 公共类型与目录扫描/清理工具函数
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

/// 将路径字符串中的分隔符统一为当前系统风格
/// Windows: 全部转为 `\`；Unix: 全部转为 `/`
pub fn normalize_path_str(s: &str) -> String {
    if cfg!(target_os = "windows") {
        s.replace('/', "\\")
    } else {
        s.replace('\\', "/")
    }
}

/// 对 PathBuf 做同样的规范化（先 to_string_lossy 再统一分隔符）
pub fn normalize_path_buf(path: &Path) -> String {
    normalize_path_str(&path.to_string_lossy())
}

/// 缓存下的单个子条目（包/子缓存目录）
#[derive(Debug, Clone, Serialize)]
pub struct CacheEntry {
    pub name: String,
    pub path: String,
    pub size: u64,
    /// 最近修改时间（unix 秒），可能为空
    pub modified: Option<u64>,
    /// 包含的文件数量
    pub item_count: u64,
}

/// 某个包管理器的缓存总览
#[derive(Debug, Clone, Serialize)]
pub struct CacheInfo {
    pub manager: String,
    pub display_name: String,
    pub cache_path: String,
    /// 缓存目录是否存在
    pub exists: bool,
    /// 包管理器 CLI 是否可用（未安装时为 false）
    pub available: bool,
    pub total_size: u64,
    pub total_items: u64,
    pub entries: Vec<CacheEntry>,
    /// 路径检测说明（例如 npm 路径来自 `npm config get cache`）
    pub detection_note: Option<String>,
    /// 不可用时的原因说明
    pub unavailable_reason: Option<String>,
}

/// 清理结果
#[derive(Debug, Clone, Serialize)]
pub struct CleanResult {
    pub manager: String,
    /// 被清理的具体目标（None 表示清理整个缓存）
    pub target: Option<String>,
    pub freed_bytes: u64,
    pub removed_items: u64,
    pub errors: Vec<String>,
}

/// 包管理器元信息
#[derive(Debug, Clone, Serialize)]
pub struct ManagerMeta {
    pub id: String,
    pub display_name: String,
    pub description: String,
    /// true 表示为用户自定义
    pub custom: bool,
}

/// 用户自定义包管理器配置（JSON 持久化结构）
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CustomManagerConfig {
    /// 唯一标识（小写字母/数字/下划线/连字符，长度 1-40）
    pub id: String,
    pub display_name: String,
    pub description: String,
    /// 缓存根目录的绝对路径
    pub cache_path: String,
    /// 可选的检测说明
    #[serde(default)]
    pub detection_note: Option<String>,
}

/// Tauri 应用的配置目录（用于存储 custom-managers.json）
/// Windows: %APPDATA%\com.dcrenl.packageclearup
/// macOS: ~/Library/Application Support/com.dcrenl.packageclearup
/// Linux: $XDG_CONFIG_HOME/com.dcrenl.packageclearup 或 ~/.config/com.dcrenl.packageclearup
pub fn app_config_dir() -> Result<PathBuf, String> {
    const APP_ID: &str = "com.dcrenl.packageclearup";
    if cfg!(target_os = "windows") {
        if let Some(roaming) = std::env::var_os("APPDATA").map(PathBuf::from) {
            return Ok(roaming.join(APP_ID));
        }
        return home_dir()
            .map(|h| h.join("AppData").join("Roaming").join(APP_ID))
            .ok_or_else(|| "无法确定 AppData 目录".to_string());
    }
    if cfg!(target_os = "macos") {
        return home_dir()
            .map(|h| {
                h.join("Library")
                    .join("Application Support")
                    .join(APP_ID)
            })
            .ok_or_else(|| "无法确定应用支持目录".to_string());
    }
    // Linux / 其他 Unix
    if let Some(xdg) = std::env::var_os("XDG_CONFIG_HOME")
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
    {
        return Ok(xdg.join(APP_ID));
    }
    home_dir()
        .map(|h| h.join(".config").join(APP_ID))
        .ok_or_else(|| "无法确定用户主目录".to_string())
}

pub fn custom_managers_path() -> Result<PathBuf, String> {
    Ok(app_config_dir()?.join("custom-managers.json"))
}

/// 读取自定义配置（文件不存在时返回空数组）
pub fn load_custom_configs() -> Result<Vec<CustomManagerConfig>, String> {
    let path = custom_managers_path()?;
    if !path.exists() {
        return Ok(Vec::new());
    }
    let content =
        std::fs::read_to_string(&path).map_err(|e| format!("读取 {} 失败: {}", path.display(), e))?;
    if content.trim().is_empty() {
        return Ok(Vec::new());
    }
    serde_json::from_str(&content)
        .map_err(|e| format!("解析 custom-managers.json 失败: {}", e))
}

/// 保存自定义配置（自动创建目录）
pub fn save_custom_configs(list: &[CustomManagerConfig]) -> Result<(), String> {
    let path = custom_managers_path()?;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| format!("创建目录 {} 失败: {}", parent.display(), e))?;
    }
    let content = serde_json::to_string_pretty(list)
        .map_err(|e| format!("序列化配置失败: {}", e))?;
    std::fs::write(&path, content)
        .map_err(|e| format!("写入 {} 失败: {}", path.display(), e))
}

/// 校验自定义配置字段，并确保 id 不与内置管理器冲突
pub fn validate_custom_config(cfg: &CustomManagerConfig) -> Result<(), String> {
    let id = cfg.id.trim();
    if id.is_empty() || id.len() > 40 {
        return Err("ID 长度需在 1~40 之间".to_string());
    }
    let ok_chars = id
        .chars()
        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_');
    if !ok_chars {
        return Err("ID 只能包含小写字母、数字、连字符、下划线".to_string());
    }
    if cfg.display_name.trim().is_empty() {
        return Err("显示名称不能为空".to_string());
    }
    if cfg.cache_path.trim().is_empty() {
        return Err("缓存路径不能为空".to_string());
    }
    // 不允许绝对路径以外的值
    let p = PathBuf::from(cfg.cache_path.trim());
    if !p.is_absolute() {
        return Err("缓存路径必须为绝对路径".to_string());
    }
    Ok(())
}

pub const BUILTIN_IDS: &[&str] = &[
    "npm", "yarn", "pnpm", "pip", "poetry", "uv", "conda", "maven", "gradle", "cargo", "go",
    "composer", "nuget",
];

pub fn is_builtin(id: &str) -> bool {
    BUILTIN_IDS.iter().any(|b| *b == id)
}

/// 用户主目录（Windows 优先 USERPROFILE，否则 HOME）
pub fn home_dir() -> Option<PathBuf> {
    std::env::var_os("USERPROFILE")
        .or_else(|| std::env::var_os("HOME"))
        .map(PathBuf::from)
}

/// Windows 下的 LOCALAPPDATA
pub fn local_app_data() -> Option<PathBuf> {
    std::env::var_os("LOCALAPPDATA").map(PathBuf::from)
}

/// 递归计算目录总大小与文件数量
pub fn dir_size(path: &Path) -> (u64, u64) {
    let mut size = 0u64;
    let mut count = 0u64;
    for entry in walkdir::WalkDir::new(path).follow_links(false) {
        let Ok(e) = entry else { continue };
        if e.file_type().is_file() {
            if let Ok(m) = e.metadata() {
                size += m.len();
                count += 1;
            }
        }
    }
    (size, count)
}

/// 目录最近修改时间（unix 秒）
pub fn dir_modified(path: &Path) -> Option<u64> {
    let md = std::fs::metadata(path).ok()?;
    md.modified()
        .ok()?
        .duration_since(UNIX_EPOCH)
        .ok()
        .map(|d| d.as_secs())
}

/// 列出根目录下的一级子目录（按大小降序），附带大小/数量/时间
pub fn list_entries(root: &Path) -> Vec<CacheEntry> {
    let mut entries = Vec::new();
    let Ok(rd) = std::fs::read_dir(root) else {
        return entries;
    };
    for entry in rd.flatten() {
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }
        let name = entry.file_name().to_string_lossy().to_string();
        let (size, count) = dir_size(&path);
        entries.push(CacheEntry {
            name,
            path: normalize_path_buf(&path),
            size,
            modified: dir_modified(&path),
            item_count: count,
        });
    }
    entries.sort_by(|a, b| b.size.cmp(&a.size));
    entries
}

/// 跨平台执行命令并返回 stdout（Windows 下通过 cmd /C 调用，确保能找到 .cmd 脚本）
/// Windows 下隐藏 CMD 窗口（CREATE_NO_WINDOW），避免弹出黑色控制台
pub fn run_command(program: &str, args: &[&str]) -> Result<String, String> {
    let output = if cfg!(target_os = "windows") {
        let mut full = vec!["/C", program];
        full.extend_from_slice(args);
        #[cfg(target_os = "windows")]
        {
            use std::os::windows::process::CommandExt;
            const CREATE_NO_WINDOW: u32 = 0x08000000;
            std::process::Command::new("cmd")
                .args(&full)
                .creation_flags(CREATE_NO_WINDOW)
                .output()
        }
        #[cfg(not(target_os = "windows"))]
        {
            std::process::Command::new("cmd").args(&full).output()
        }
    } else {
        std::process::Command::new(program).args(args).output()
    };
    let out = output.map_err(|e| format!("执行 {} 失败: {}", program, e))?;
    if !out.status.success() {
        return Err(format!(
            "{} 执行失败: {}",
            program,
            String::from_utf8_lossy(&out.stderr)
        ));
    }
    Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
}

/// 检查指定命令是否在系统 PATH 中可用
/// 返回 true 表示可执行；命令名空字符串时始终返回 true（表示无需 CLI）
/// 实现方式：Windows 用 `where <cmd>`，Unix 用 `which <cmd>`，
/// 严格检查退出码为 0（命令存在且在 PATH 中），设置 1.5 秒超时避免卡住。
pub fn which_command(cmd: &str) -> bool {
    if cmd.is_empty() {
        return true;
    }

    use std::process::{Command, Stdio};
    use std::time::{Duration, Instant};

    let mut child = if cfg!(target_os = "windows") {
        // Windows: cmd /C where <cmd>（隐藏 CMD 窗口）
        #[cfg(target_os = "windows")]
        {
            use std::os::windows::process::CommandExt;
            const CREATE_NO_WINDOW: u32 = 0x08000000;
            match Command::new("cmd")
                .args(["/C", "where", cmd])
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .creation_flags(CREATE_NO_WINDOW)
                .spawn()
            {
                Ok(c) => c,
                Err(_) => return false,
            }
        }
        #[cfg(not(target_os = "windows"))]
        {
            let _ = cmd; // avoid unused warning
            return false;
        }
    } else {
        // Unix: which <cmd>
        match Command::new("which")
            .arg(cmd)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
        {
            Ok(c) => c,
            Err(_) => return false,
        }
    };

    let start = Instant::now();
    while start.elapsed() < Duration::from_millis(1500) {
        match child.try_wait() {
            Ok(Some(status)) => return status.success(),
            Ok(None) => std::thread::sleep(Duration::from_millis(50)),
            Err(_) => return false,
        }
    }
    let _ = child.kill();
    false
}

/// 删除指定路径（目录或文件），返回 (大小, 文件数, 错误列表)
/// 先统计大小再删除，因此 freed_bytes 即为该路径占用大小
pub fn clean_path(path: &Path) -> (u64, u64, Vec<String>) {
    let (size, count) = if path.is_dir() {
        dir_size(path)
    } else if path.is_file() {
        (path.metadata().map(|m| m.len()).unwrap_or(0), 1)
    } else {
        (0, 0)
    };
    let mut errors = Vec::new();
    if path.is_dir() {
        // Go 模块缓存等会将文件设为只读，先清除只读位再删除
        clear_readonly_recursive(path);
        if let Err(e) = std::fs::remove_dir_all(path) {
            errors.push(format!("删除 {} 失败: {}", path.display(), e));
        }
    } else if path.is_file() {
        clear_readonly_file(path);
        if let Err(e) = std::fs::remove_file(path) {
            errors.push(format!("删除 {} 失败: {}", path.display(), e));
        }
    } else {
        errors.push(format!("路径不存在: {}", path.display()));
    }
    (size, count, errors)
}

/// 在候选路径中返回第一个已存在的；都不存在则返回首个候选
pub fn first_existing(candidates: Vec<PathBuf>) -> PathBuf {
    candidates
        .iter()
        .find(|p| p.exists())
        .cloned()
        .or_else(|| candidates.first().cloned())
        .unwrap_or_else(|| PathBuf::from("."))
}

/// 通用缓存目录解析：优先读取环境变量；Windows 用 %LOCALAPPDATA%/<win_sub>，
/// Unix 用 ~/.cache/<unix_sub>
pub fn tool_cache_dir(env_var: &str, win_sub: &str, unix_sub: &str) -> PathBuf {
    if let Some(p) = std::env::var_os(env_var)
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
    {
        return p;
    }
    if cfg!(target_os = "windows") {
        if let Some(la) = local_app_data() {
            return la.join(win_sub);
        }
    }
    if let Some(home) = home_dir() {
        return home.join(".cache").join(unix_sub);
    }
    PathBuf::from(".")
}

#[cfg(target_os = "windows")]
fn clear_readonly_file(path: &Path) {
    if let Ok(meta) = std::fs::metadata(path) {
        let mut perms = meta.permissions();
        if perms.readonly() {
            perms.set_readonly(false);
            let _ = std::fs::set_permissions(path, perms);
        }
    }
}

#[cfg(not(target_os = "windows"))]
fn clear_readonly_file(_path: &Path) {}

#[cfg(target_os = "windows")]
fn clear_readonly_recursive(root: &Path) {
    for entry in walkdir::WalkDir::new(root) {
        let Ok(e) = entry else { continue };
        clear_readonly_file(e.path());
    }
}

#[cfg(not(target_os = "windows"))]
fn clear_readonly_recursive(_root: &Path) {}
