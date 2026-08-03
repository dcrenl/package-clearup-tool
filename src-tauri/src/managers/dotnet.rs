// .NET 生态：NuGet
use super::PackageManager;
use super::common::{home_dir, which_command};
use std::path::PathBuf;

pub struct NuGet;

impl PackageManager for NuGet {
    fn id(&self) -> &str {
        "nuget"
    }
    fn display_name(&self) -> &str {
        "NuGet"
    }
    fn description(&self) -> &str {
        ".NET 包缓存（~/.nuget/packages）"
    }
    fn command_name(&self) -> &str {
        "nuget"
    }
    /// NuGet 功能有两种使用方式：独立 `nuget.exe` CLI 或 `dotnet nuget` 子命令；
    /// 只要 `dotnet` SDK 存在就视为 NuGet 可用。
    fn command_available(&self) -> bool {
        which_command("nuget") || which_command("dotnet")
    }
    fn resolve_cache_path(&self) -> Result<PathBuf, String> {
        // 优先读取 NUGET_PACKAGES 环境变量
        if let Some(p) = std::env::var_os("NUGET_PACKAGES")
            .filter(|s| !s.is_empty())
            .map(PathBuf::from)
        {
            return Ok(p);
        }
        // 回退到默认路径：~/.nuget/packages
        let home = home_dir().ok_or("无法获取用户主目录")?;
        Ok(home.join(".nuget").join("packages"))
    }
    fn detection_note(&self) -> Option<String> {
        Some("路径来自 NUGET_PACKAGES 环境变量或默认 ~/.nuget/packages".to_string())
    }
}
