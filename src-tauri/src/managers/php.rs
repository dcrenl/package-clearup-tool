// PHP 生态：Composer
use super::PackageManager;
use super::common::{home_dir, local_app_data};
use std::path::PathBuf;

pub struct Composer;

impl PackageManager for Composer {
    fn id(&self) -> &str {
        "composer"
    }
    fn display_name(&self) -> &str {
        "Composer"
    }
    fn description(&self) -> &str {
        "PHP Composer 缓存"
    }
    fn command_name(&self) -> &str {
        "composer"
    }
    fn resolve_cache_path(&self) -> Result<PathBuf, String> {
        if let Some(p) = std::env::var_os("COMPOSER_CACHE_DIR").map(PathBuf::from) {
            return Ok(p);
        }
        if let Some(home) = std::env::var_os("COMPOSER_HOME").map(PathBuf::from) {
            return Ok(home.join("cache"));
        }
        if cfg!(target_os = "windows") {
            if let Some(la) = local_app_data() {
                return Ok(la.join("Composer").join("cache"));
            }
        }
        let home = home_dir().ok_or("无法获取用户主目录")?;
        Ok(home.join(".composer").join("cache"))
    }
}
