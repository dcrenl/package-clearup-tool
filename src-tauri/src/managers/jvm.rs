// JVM 生态：Maven / Gradle
use super::PackageManager;
use super::common::home_dir;
use std::path::PathBuf;

pub struct Maven;

impl PackageManager for Maven {
    fn id(&self) -> &str {
        "maven"
    }
    fn display_name(&self) -> &str {
        "Maven"
    }
    fn description(&self) -> &str {
        "Maven 本地仓库（~/.m2/repository）"
    }
    fn command_name(&self) -> &str {
        "mvn"
    }
    fn resolve_cache_path(&self) -> Result<PathBuf, String> {
        let home = home_dir().ok_or("无法获取用户主目录")?;
        Ok(home.join(".m2").join("repository"))
    }
    fn detection_note(&self) -> Option<String> {
        Some("默认本地仓库；若在 settings.xml 中自定义了 localRepository 需手动调整".to_string())
    }
}

pub struct Gradle;

impl PackageManager for Gradle {
    fn id(&self) -> &str {
        "gradle"
    }
    fn display_name(&self) -> &str {
        "Gradle"
    }
    fn description(&self) -> &str {
        "Gradle 依赖与构建缓存（~/.gradle/caches）"
    }
    fn command_name(&self) -> &str {
        "gradle"
    }
    fn resolve_cache_path(&self) -> Result<PathBuf, String> {
        let gh = std::env::var_os("GRADLE_USER_HOME")
            .map(PathBuf::from)
            .or_else(|| home_dir().map(|h| h.join(".gradle")))
            .ok_or("无法获取用户主目录")?;
        Ok(gh.join("caches"))
    }
}
