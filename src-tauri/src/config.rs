use std::path::PathBuf;
use std::fs;
use crate::models::AppConfig;

pub fn get_config_path() -> PathBuf {
    // 1. Check next to current exe
    if let Ok(exe_path) = std::env::current_exe() {
        if let Some(dir) = exe_path.parent() {
            let exe_cfg = dir.join("config.json");
            if exe_cfg.exists() {
                return exe_cfg;
            }
        }
    }

    // 2. Check %LOCALAPPDATA%\md-monitor\config.json
    if let Ok(local_app_data) = std::env::var("LOCALAPPDATA") {
        let appdata_cfg = PathBuf::from(local_app_data)
            .join("md-monitor")
            .join("config.json");
        if appdata_cfg.exists() {
            return appdata_cfg;
        }
    }

    // 3. If current_exe() directory exists and is not a Cargo build target dir, use exe_dir\config.json
    if let Ok(exe_path) = std::env::current_exe() {
        if let Some(dir) = exe_path.parent() {
            let dir_lower = dir.to_string_lossy().to_lowercase().replace('/', "\\");
            if !dir_lower.contains("\\target\\debug") && !dir_lower.contains("\\target\\release") {
                return dir.join("config.json");
            }
        }
    }

    // 4. Fallback to D:\note-dev\MD_Monitor\config.json
    PathBuf::from(r"D:\note-dev\MD_Monitor\config.json")
}

pub fn load_config() -> AppConfig {
    let path = get_config_path();
    if path.exists() {
        if let Ok(content) = fs::read_to_string(&path) {
            if let Ok(cfg) = serde_json::from_str::<AppConfig>(&content) {
                return cfg;
            }
        }
    }
    AppConfig::default()
}

pub fn save_config(config: &AppConfig) -> Result<(), String> {
    let path = get_config_path();
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let json_str = serde_json::to_string_pretty(config).map_err(|e| e.to_string())?;
    fs::write(&path, json_str).map_err(|e| format!("Failed to write config to {:?}: {}", path, e))?;
    Ok(())
}

pub fn set_autostart_registry(enable: bool) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x08000000;
        let key = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";
        let app_name = "MD Monitor";

        if enable {
            let exe_path = std::env::current_exe().map_err(|e| e.to_string())?;
            let exe_str = exe_path.to_str().ok_or("Invalid executable path")?;
            let cmd_val = format!("\"{}\"", exe_str);

            let output = std::process::Command::new("reg")
                .args(["add", key, "/v", app_name, "/t", "REG_SZ", "/d", &cmd_val, "/f"])
                .creation_flags(CREATE_NO_WINDOW)
                .output()
                .map_err(|e| format!("Failed to execute reg.exe: {}", e))?;

            if !output.status.success() {
                let err = String::from_utf8_lossy(&output.stderr);
                return Err(format!("reg add failed: {}", err));
            }
        } else {
            let output = std::process::Command::new("reg")
                .args(["delete", key, "/v", app_name, "/f"])
                .creation_flags(CREATE_NO_WINDOW)
                .output()
                .map_err(|e| format!("Failed to execute reg.exe: {}", e))?;

            let _ = output;
        }
        Ok(())
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = enable;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_get_config_path_is_always_absolute() {
        let path = get_config_path();
        assert!(path.is_absolute(), "Expected absolute config path, got {:?}", path);
        assert_eq!(path.file_name().and_then(|s| s.to_str()), Some("config.json"));
    }
}
