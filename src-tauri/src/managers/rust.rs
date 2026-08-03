// Rust 生态：Cargo
use super::PackageManager;
use super::common::home_dir;
use std::path::PathBuf;

pub struct Cargo;

impl PackageManager for Cargo {
    fn id(&self) -> &str {
        "cargo"
    }
    fn display_name(&self) -> &str {
        "Cargo"
    }
    fn description(&self) -> &str {
        "Rust 包注册表缓存（~/.cargo/registry）"
    }
    fn command_name(&self) -> &str {
        "cargo"
    }
    fn resolve_cache_path(&self) -> Result<PathBuf, String> {
        let ch = std::env::var_os("CARGO_HOME")
            .map(PathBuf::from)
            .or_else(|| home_dir().map(|h| h.join(".cargo")))
            .ok_or("无法获取用户主目录")?;
        Ok(ch.join("registry"))
    }
    fn detection_note(&self) -> Option<String> {
        Some("仅清理 registry（下载的 crate 缓存与解压源码），不影响 ~/.cargo/bin".to_string())
    }
}
