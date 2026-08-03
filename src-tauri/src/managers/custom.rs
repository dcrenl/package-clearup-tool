// 用户自定义包管理器：根据 CustomManagerConfig 解析为固定缓存路径
use super::PackageManager;
use super::common::CustomManagerConfig;
use std::path::PathBuf;

pub struct CustomPackageManager {
    cfg: CustomManagerConfig,
}

impl CustomPackageManager {
    pub fn new(cfg: CustomManagerConfig) -> Self {
        Self { cfg }
    }
}

impl PackageManager for CustomPackageManager {
    fn id(&self) -> &str {
        &self.cfg.id
    }
    fn display_name(&self) -> &str {
        &self.cfg.display_name
    }
    fn description(&self) -> &str {
        &self.cfg.description
    }
    fn resolve_cache_path(&self) -> Result<PathBuf, String> {
        Ok(PathBuf::from(self.cfg.cache_path.trim()))
    }
    fn detection_note(&self) -> Option<String> {
        self.cfg
            .detection_note
            .clone()
            .or_else(|| Some("用户自定义包管理器缓存路径".to_string()))
    }
}
