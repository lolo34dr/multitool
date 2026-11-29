mod conversion;
mod image_conversion;

#[tauri::command]
fn get_app_version(app: tauri::AppHandle) -> String {
    app.package_info().version.to_string()
}

#[tauri::command]
fn updater_is_configured(app: tauri::AppHandle) -> bool {
    app.config()
        .plugins
        .0
        .get("updater")
        .and_then(|config| config.get("pubkey"))
        .and_then(serde_json::Value::as_str)
        .is_some_and(|key| !key.trim().is_empty() && !key.starts_with("REPLACE_"))
}

#[tauri::command]
fn is_portable_build() -> bool {
    portable_marker_present()
}

#[tauri::command]
fn auto_updates_supported() -> bool {
    #[cfg(target_os = "windows")]
    {
        !portable_marker_present()
    }
    #[cfg(target_os = "linux")]
    {
        std::env::var_os("APPIMAGE").is_some()
    }
    #[cfg(not(any(target_os = "windows", target_os = "linux")))]
    {
        false
    }
}

fn portable_marker_present() -> bool {
    std::env::current_exe()
        .ok()
        .and_then(|path| {
            path.parent()
                .map(|parent| parent.join(".multitool-portable"))
        })
        .is_some_and(|marker| marker.is_file())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_process::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .invoke_handler(tauri::generate_handler![
            get_app_version,
            updater_is_configured,
            is_portable_build,
            auto_updates_supported,
            conversion::inspect_file,
            conversion::convert_file
        ])
        .run(tauri::generate_context!())
        .expect("MultiTool failed to start");
}
