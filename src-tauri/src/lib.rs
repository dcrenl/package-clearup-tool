mod managers;

use managers::common::{
    is_builtin, load_custom_configs, save_custom_configs, validate_custom_config, CacheInfo,
    CleanResult, CustomManagerConfig, ManagerMeta,
};
use managers::{get_manager, list_managers};

/// 返回受支持的包管理器列表（内置 + 用户自定义）
#[tauri::command]
fn list_package_managers() -> Result<Vec<ManagerMeta>, String> {
    let customs = load_custom_configs()?;
    Ok(list_managers(&customs))
}

/// 返回所有自定义管理器配置（不含内置）
#[tauri::command]
fn list_custom_managers() -> Result<Vec<CustomManagerConfig>, String> {
    load_custom_configs()
}

/// 校验一个自定义配置（用于在前端提交前预检）
#[tauri::command]
fn validate_custom(cfg: CustomManagerConfig) -> Result<(), String> {
    validate_custom_config(&cfg)?;
    if is_builtin(&cfg.id) {
        return Err("ID 与内置管理器冲突，请换一个 ID".to_string());
    }
    Ok(())
}

/// 新增或更新自定义管理器：ID 为唯一键
#[tauri::command]
fn upsert_custom_manager(cfg: CustomManagerConfig) -> Result<Vec<CustomManagerConfig>, String> {
    validate_custom_config(&cfg)?;
    let id = cfg.id.clone();
    if is_builtin(&id) {
        return Err("ID 与内置管理器冲突，请换一个 ID".to_string());
    }
    let mut list = load_custom_configs()?;
    let pos = list.iter().position(|c| c.id == id);
    match pos {
        Some(p) => list[p] = cfg,
        None => list.push(cfg),
    }
    save_custom_configs(&list)?;
    Ok(list)
}

/// 删除自定义管理器
#[tauri::command]
fn delete_custom_manager(id: String) -> Result<Vec<CustomManagerConfig>, String> {
    let mut list = load_custom_configs()?;
    let before = list.len();
    list.retain(|c| c.id != id);
    if list.len() == before {
        return Err(format!("未找到自定义管理器: {}", id));
    }
    save_custom_configs(&list)?;
    Ok(list)
}

/// 扫描指定包管理器的缓存信息（异步，在后台线程执行避免阻塞 UI）
#[tauri::command]
async fn get_cache_info(manager: String) -> Result<CacheInfo, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let customs = load_custom_configs()?;
        let m = get_manager(&manager, &customs)
            .ok_or_else(|| format!("未知的包管理器: {}", manager))?;
        m.info()
    })
    .await
    .map_err(|e| format!("扫描任务失败: {}", e))?
}

/// 清理缓存：target 为 None 清空整个缓存，Some(name) 仅清理指定子条目
/// 异步执行避免清理大量文件时阻塞 UI
#[tauri::command]
async fn clean_cache(manager: String, target: Option<String>) -> Result<CleanResult, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let customs = load_custom_configs()?;
        let m = get_manager(&manager, &customs)
            .ok_or_else(|| format!("未知的包管理器: {}", manager))?;
        m.clean(target.as_deref())
    })
    .await
    .map_err(|e| format!("清理任务失败: {}", e))?
}

/// 在系统文件管理器中打开指定路径
#[tauri::command]
fn open_path(path: String) -> Result<(), String> {
    open_in_explorer(&path)
}

fn open_in_explorer(path: &str) -> Result<(), String> {
    use std::path::Path;
    let resolved = Path::new(path)
        .canonicalize()
        .unwrap_or_else(|_| Path::new(path).to_path_buf());
    let resolved_str = resolved.to_string_lossy().to_string();

    if cfg!(target_os = "windows") {
        #[cfg(target_os = "windows")]
        {
            use std::os::windows::process::CommandExt;
            const CREATE_NO_WINDOW: u32 = 0x08000000;
            std::process::Command::new("cmd")
                .args(["/C", "start", "", &resolved_str])
                .creation_flags(CREATE_NO_WINDOW)
                .spawn()
                .map_err(|e| format!("打开目录失败: {}", e))?;
        }
        #[cfg(not(target_os = "windows"))]
        {
            let _ = resolved_str;
        }
    } else if cfg!(target_os = "macos") {
        std::process::Command::new("open")
            .arg(&resolved_str)
            .spawn()
            .map_err(|e| format!("打开目录失败: {}", e))?;
    } else {
        std::process::Command::new("xdg-open")
            .arg(&resolved_str)
            .spawn()
            .map_err(|e| format!("打开目录失败: {}", e))?;
    }
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            list_package_managers,
            list_custom_managers,
            validate_custom,
            upsert_custom_manager,
            delete_custom_manager,
            get_cache_info,
            clean_cache,
            open_path
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
