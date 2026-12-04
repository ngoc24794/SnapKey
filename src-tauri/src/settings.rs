use std::path::{Path, PathBuf};

use tauri_plugin_global_shortcut::{Code, Modifiers, Shortcut};

use crate::models::AppSettings;

pub fn settings_path_from_db(db_path: &Path) -> PathBuf {
    db_path.with_file_name("settings.json")
}

pub fn load_settings(path: &Path) -> AppSettings {
    match std::fs::read_to_string(path) {
        Ok(raw) => serde_json::from_str(&raw).unwrap_or_default(),
        Err(_) => AppSettings::default(),
    }
}

pub fn save_settings(path: &Path, settings: &AppSettings) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| format!("failed to create settings directory: {e}"))?;
    }
    let json = serde_json::to_string_pretty(settings)
        .map_err(|e| format!("failed to serialize settings: {e}"))?;
    let tmp_path = path.with_extension("json.tmp");
    std::fs::write(&tmp_path, json)
        .map_err(|e| format!("failed to write temp settings: {e}"))?;
    std::fs::rename(&tmp_path, path)
        .map_err(|e| format!("failed to save settings: {e}"))?;
    Ok(())
}

pub fn apply_windows_startup(enabled: bool) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        use std::process::Command;

        const CREATE_NO_WINDOW: u32 = 0x08000000;
        const RUN_KEY: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";

        if enabled {
            let exe = std::env::current_exe()
                .map_err(|e| format!("failed to resolve current executable: {e}"))?;
            let exe_quoted = format!("\"{}\"", exe.to_string_lossy());
            let output = Command::new("reg")
                .args([
                    "add",
                    RUN_KEY,
                    "/v",
                    "SnapKey",
                    "/t",
                    "REG_SZ",
                    "/d",
                    &exe_quoted,
                    "/f",
                ])
                .creation_flags(CREATE_NO_WINDOW)
                .output()
                .map_err(|e| format!("failed to run reg add: {e}"))?;
            if !output.status.success() {
                let err = String::from_utf8_lossy(&output.stderr);
                return Err(format!("failed to enable Windows startup: {err}"));
            }
        } else {
            let _ = Command::new("reg")
                .args(["delete", RUN_KEY, "/v", "SnapKey", "/f"])
                .creation_flags(CREATE_NO_WINDOW)
                .output();
        }
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = enabled;
    }
    Ok(())
}

pub fn parse_shortcut(hotkey: &str) -> Result<Shortcut, String> {
    let parts: Vec<String> = hotkey
        .split('+')
        .map(|s| s.trim().to_ascii_lowercase())
        .filter(|s| !s.is_empty())
        .collect();

    if parts.len() < 2 {
        return Err("Phím tắt cần ít nhất một phím bổ trợ và một phím chính".to_string());
    }

    let mut modifiers = Modifiers::empty();
    let mut key_code: Option<Code> = None;

    for part in parts {
        match part.as_str() {
            "ctrl" | "control" => modifiers |= Modifiers::CONTROL,
            "alt" => modifiers |= Modifiers::ALT,
            "shift" => modifiers |= Modifiers::SHIFT,
            "super" | "meta" | "win" | "cmd" => modifiers |= Modifiers::SUPER,
            key => {
                if key_code.is_some() {
                    return Err("Phím tắt chỉ được chứa một phím chính".to_string());
                }
                key_code = Some(parse_key_code(key)?);
            }
        }
    }

    if modifiers.is_empty() {
        return Err("Phím tắt cần ít nhất một phím bổ trợ (Ctrl, Alt, Shift)".to_string());
    }

    let code = key_code.ok_or_else(|| "Thiếu phím chính trong phím tắt".to_string())?;
    Ok(Shortcut::new(Some(modifiers), code))
}

fn parse_key_code(key: &str) -> Result<Code, String> {
    let code = match key {
        "space" => Code::Space,
        "a" => Code::KeyA,
        "b" => Code::KeyB,
        "c" => Code::KeyC,
        "d" => Code::KeyD,
        "e" => Code::KeyE,
        "f" => Code::KeyF,
        "g" => Code::KeyG,
        "h" => Code::KeyH,
        "i" => Code::KeyI,
        "j" => Code::KeyJ,
        "k" => Code::KeyK,
        "l" => Code::KeyL,
        "m" => Code::KeyM,
        "n" => Code::KeyN,
        "o" => Code::KeyO,
        "p" => Code::KeyP,
        "q" => Code::KeyQ,
        "r" => Code::KeyR,
        "s" => Code::KeyS,
        "t" => Code::KeyT,
        "u" => Code::KeyU,
        "v" => Code::KeyV,
        "w" => Code::KeyW,
        "x" => Code::KeyX,
        "y" => Code::KeyY,
        "z" => Code::KeyZ,
        "0" => Code::Digit0,
        "1" => Code::Digit1,
        "2" => Code::Digit2,
        "3" => Code::Digit3,
        "4" => Code::Digit4,
        "5" => Code::Digit5,
        "6" => Code::Digit6,
        "7" => Code::Digit7,
        "8" => Code::Digit8,
        "9" => Code::Digit9,
        "f1" => Code::F1,
        "f2" => Code::F2,
        "f3" => Code::F3,
        "f4" => Code::F4,
        "f5" => Code::F5,
        "f6" => Code::F6,
        "f7" => Code::F7,
        "f8" => Code::F8,
        "f9" => Code::F9,
        "f10" => Code::F10,
        "f11" => Code::F11,
        "f12" => Code::F12,
        "enter" | "return" => Code::Enter,
        "tab" => Code::Tab,
        "escape" | "esc" => Code::Escape,
        "backspace" => Code::Backspace,
        "delete" | "del" => Code::Delete,
        "insert" => Code::Insert,
        "home" => Code::Home,
        "end" => Code::End,
        "pageup" => Code::PageUp,
        "pagedown" => Code::PageDown,
        "up" | "arrowup" => Code::ArrowUp,
        "down" | "arrowdown" => Code::ArrowDown,
        "left" | "arrowleft" => Code::ArrowLeft,
        "right" | "arrowright" => Code::ArrowRight,
        "-" | "minus" => Code::Minus,
        "=" | "equal" => Code::Equal,
        "[" | "bracketleft" => Code::BracketLeft,
        "]" | "bracketright" => Code::BracketRight,
        "\\" | "backslash" => Code::Backslash,
        ";" | "semicolon" => Code::Semicolon,
        "'" | "quote" => Code::Quote,
        "," | "comma" => Code::Comma,
        "." | "period" => Code::Period,
        "/" | "slash" => Code::Slash,
        "`" | "backquote" => Code::Backquote,
        other => return Err(format!("Phím không được hỗ trợ: {other}")),
    };
    Ok(code)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::ThemeMode;

    #[test]
    fn settings_load_save_roundtrip() {
        let path = std::env::temp_dir().join(format!("snapkey_settings_{}.json", cuid2::create_id()));
        let default_loaded = load_settings(&path);
        assert_eq!(default_loaded, AppSettings::default());

        let custom = AppSettings {
            global_hotkey: "Ctrl+Shift+K".to_string(),
            theme: ThemeMode::Light,
            clipboard_clear_secs: 30,
            auto_lock_mins: 5,
            start_with_windows: true,
            last_backup_at: Some("2026-12-03T10:00:00Z".to_string()),
        };
        save_settings(&path, &custom).unwrap();
        let loaded = load_settings(&path);
        assert_eq!(loaded, custom);

        std::fs::write(&path, "{invalid json").unwrap();
        assert_eq!(load_settings(&path), AppSettings::default());

        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn shortcut_parser_validates_combinations() {
        assert!(parse_shortcut("Alt+Space").is_ok());
        assert!(parse_shortcut("Ctrl+Shift+K").is_ok());
        assert!(parse_shortcut("Ctrl+Alt+F12").is_ok());
        assert!(parse_shortcut("Space").is_err());
        assert!(parse_shortcut("Ctrl+Alt").is_err());
        assert!(parse_shortcut("Ctrl+UnknownKey").is_err());
    }
}
