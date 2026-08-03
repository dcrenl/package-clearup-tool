// Go 生态：Go Modules
use super::PackageManager;
use super::common::{home_dir, run_command};
use std::path::PathBuf;

pub struct Go;

impl PackageManager for Go {
    fn id(&self) -> &str {
        "go"
    }
    fn display_name(&self) -> &str {
        "Go Modules"
    }
    fn description(&self) -> &str {
        "Go 模块缓存（GOMODCACHE）"
    }
    fn command_name(&self) -> &str {
        "go"
    }
    fn resolve_cache_path(&self) -> Result<PathBuf, String> {
        if let Ok(out) = run_command("go", &["env", "GOMODCACHE"]) {
            let t = out.trim();
            if !t.is_empty() {
                let p = PathBuf::from(t);
                if p.is_absolute() {
                    return Ok(p);
                }
            }
        }
        let gopath = std::env::var_os("GOPATH")
            .map(PathBuf::from)
            .or_else(|| home_dir().map(|h| h.join("go")))
            .ok_or("无法获取用户主目录")?;
        Ok(gopath.join("pkg").join("mod"))
    }
    fn detection_note(&self) -> Option<String> {
        Some("路径来自 `go env GOMODCACHE`；模块缓存文件为只读，已自动清除只读位后删除".to_string())
    }
}
