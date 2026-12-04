use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Mutex;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use chrono::Utc;
use tauri::{AppHandle, Emitter, Manager, State};
use tauri_plugin_clipboard_manager::ClipboardExt;
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_global_shortcut::GlobalShortcutExt;
use zeroize::Zeroizing;

use crate::crypto::{
    create_verification_token, derive_key_from_b64_salt, generate_salt_b64, verify_key,
};
use crate::db::{validate_backup_db, VaultDb};
use crate::models::{
    AppSettings, BackupFileInfo, CreateSecretInput, SecretDetail, SecretSummary,
    UpdateSecretInput, VaultInfo, VaultStatus,
};
use crate::settings::{
    apply_windows_startup, load_settings, parse_shortcut, save_settings, settings_path_from_db,
};

pub struct AppState {
    pub db_path: PathBuf,
    pub settings_path: PathBuf,
    pub master_key: Mutex<Option<Zeroizing<[u8; 32]>>>,
    pub clipboard_gen: AtomicU64,
    pub suppress_blur: AtomicBool,
    pub last_activity_epoch: AtomicU64,
}

impl AppState {
    pub fn new(db_path: PathBuf) -> Self {
        let settings_path = settings_path_from_db(&db_path);
        Self {
            db_path,
            settings_path,
            master_key: Mutex::new(None),
            clipboard_gen: AtomicU64::new(0),
            suppress_blur: AtomicBool::new(false),
            last_activity_epoch: AtomicU64::new(current_epoch_secs()),
        }
    }

    pub fn lock_key(&self) {
        if let Ok(mut guard) = self.master_key.lock() {
            *guard = None;
        }
    }

    pub fn is_unlocked(&self) -> bool {
        self.master_key
            .lock()
            .map(|guard| guard.is_some())
            .unwrap_or(false)
    }

    pub fn touch_activity(&self) {
        self.last_activity_epoch
            .store(current_epoch_secs(), Ordering::SeqCst);
    }
}

pub fn current_epoch_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

struct BlurGuard<'a>(&'a AtomicBool);

impl<'a> BlurGuard<'a> {
    fn new(flag: &'a AtomicBool) -> Self {
        flag.store(true, Ordering::SeqCst);
        Self(flag)
    }
}

impl Drop for BlurGuard<'_> {
    fn drop(&mut self) {
        self.0.store(false, Ordering::SeqCst);
    }
}

pub fn toggle_main_window(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let visible = window.is_visible().unwrap_or(false);
        if visible {
            let _ = window.hide();
        } else {
            app.state::<AppState>().touch_activity();
            let _ = window.show();
            let _ = window.unminimize();
            let _ = window.set_focus();
            let _ = app.emit("snapkey://summon", ());
        }
    }
}

fn require_key(state: &AppState) -> Result<Zeroizing<[u8; 32]>, String> {
    state.touch_activity();
    let guard = state
        .master_key
        .lock()
        .map_err(|_| "failed to lock master_key".to_string())?;
    guard
        .as_ref()
        .map(|k| Zeroizing::new(**k))
        .ok_or_else(|| "vault is locked".to_string())
}

fn build_status(db: &VaultDb, state: &AppState) -> Result<VaultStatus, String> {
    let initialized = db.is_initialized()?;
    let unlocked = state.is_unlocked();
    Ok(VaultStatus {
        initialized,
        unlocked,
        is_dev: cfg!(debug_assertions),
    })
}

fn spawn_clipboard_autoclear(app: AppHandle, gen: u64, expected_text: Zeroizing<String>, secs: u64) {
    if secs == 0 {
        return;
    }
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_secs(secs));
        let current_gen = app.state::<AppState>().clipboard_gen.load(Ordering::SeqCst);
        if current_gen == gen {
            if let Ok(current_text) = app.clipboard().read_text() {
                if current_text == expected_text.as_str() {
                    let _ = app.clipboard().write_text("");
                }
            }
        }
        drop(expected_text);
    });
}

#[tauri::command]
pub fn vault_status(state: State<'_, AppState>) -> Result<VaultStatus, String> {
    state.touch_activity();
    let db = VaultDb::open(&state.db_path)?;
    build_status(&db, &state)
}

#[tauri::command]
pub fn init_vault(password: String, state: State<'_, AppState>) -> Result<VaultStatus, String> {
    state.touch_activity();
    if password.trim().len() < 4 {
        return Err("Mật khẩu chính phải có ít nhất 4 ký tự".to_string());
    }
    let db = VaultDb::open(&state.db_path)?;
    if db.is_initialized()? {
        return Err("Vault đã được khởi tạo".to_string());
    }
    let salt = generate_salt_b64();
    let key = derive_key_from_b64_salt(&password, &salt)?;
    let (verify_token, verify_nonce) = create_verification_token(&key)?;
    db.init_meta(&salt, &verify_token, &verify_nonce)?;

    let mut guard = state
        .master_key
        .lock()
        .map_err(|_| "failed to lock master_key".to_string())?;
    *guard = Some(key);
    drop(guard);

    build_status(&db, &state)
}

#[tauri::command]
pub fn unlock_vault(password: String, state: State<'_, AppState>) -> Result<VaultStatus, String> {
    state.touch_activity();
    if password.trim().is_empty() {
        return Err("Vui lòng nhập mật khẩu chính".to_string());
    }
    let db = VaultDb::open(&state.db_path)?;
    let meta = db
        .get_meta()?
        .ok_or_else(|| "Vault chưa được khởi tạo".to_string())?;
    let key = derive_key_from_b64_salt(&password, &meta.salt)?;
    if !verify_key(&key, &meta.verify_token, &meta.verify_nonce) {
        return Err("Sai mật khẩu chính".to_string());
    }

    let mut guard = state
        .master_key
        .lock()
        .map_err(|_| "failed to lock master_key".to_string())?;
    *guard = Some(key);
    drop(guard);

    build_status(&db, &state)
}

#[tauri::command]
pub fn lock_vault(state: State<'_, AppState>) -> Result<VaultStatus, String> {
    state.lock_key();
    let db = VaultDb::open(&state.db_path)?;
    build_status(&db, &state)
}

#[tauri::command]
pub fn list_secrets(state: State<'_, AppState>) -> Result<Vec<SecretSummary>, String> {
    let _key = require_key(&state)?;
    let db = VaultDb::open(&state.db_path)?;
    db.list_secrets()
}

#[tauri::command]
pub fn get_secret(id: String, state: State<'_, AppState>) -> Result<SecretDetail, String> {
    let key = require_key(&state)?;
    let db = VaultDb::open(&state.db_path)?;
    db.get_secret(&id, &key)
}

#[tauri::command]
pub fn create_secret(
    input: CreateSecretInput,
    state: State<'_, AppState>,
) -> Result<SecretSummary, String> {
    let key = require_key(&state)?;
    let db = VaultDb::open(&state.db_path)?;
    db.create_secret(&input, &key)
}

#[tauri::command]
pub fn update_secret(
    input: UpdateSecretInput,
    state: State<'_, AppState>,
) -> Result<SecretSummary, String> {
    let key = require_key(&state)?;
    let db = VaultDb::open(&state.db_path)?;
    db.update_secret(&input, &key)
}

#[tauri::command]
pub fn delete_secret(id: String, state: State<'_, AppState>) -> Result<(), String> {
    let _key = require_key(&state)?;
    let db = VaultDb::open(&state.db_path)?;
    db.delete_secret(&id)
}

#[tauri::command]
pub fn delete_secrets(ids: Vec<String>, state: State<'_, AppState>) -> Result<usize, String> {
    let _key = require_key(&state)?;
    let mut db = VaultDb::open(&state.db_path)?;
    db.delete_secrets(&ids)
}

#[tauri::command]
pub fn copy_secret_to_clipboard(
    app: AppHandle,
    id: String,
    hide_after_ms: Option<u64>,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let key = require_key(&state)?;
    let db = VaultDb::open(&state.db_path)?;
    let detail = db.get_secret(&id, &key)?;
    let secret = Zeroizing::new(detail.secret);
    let settings = load_settings(&state.settings_path);

    app.clipboard()
        .write_text(secret.as_str())
        .map_err(|e| format!("failed to write clipboard: {e}"))?;

    let gen = state.clipboard_gen.fetch_add(1, Ordering::SeqCst) + 1;
    spawn_clipboard_autoclear(app.clone(), gen, secret, settings.clipboard_clear_secs);

    match hide_after_ms {
        Some(ms) if ms > 0 => {
            let app_hide = app.clone();
            std::thread::spawn(move || {
                std::thread::sleep(Duration::from_millis(ms));
                if let Some(window) = app_hide.get_webview_window("main") {
                    let _ = window.hide();
                }
            });
        }
        _ => {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.hide();
            }
        }
    }

    Ok(())
}

#[tauri::command]
pub fn copy_text_to_clipboard(
    app: AppHandle,
    text: String,
    hide_after_ms: Option<u64>,
    state: State<'_, AppState>,
) -> Result<(), String> {
    state.touch_activity();
    let secret = Zeroizing::new(text);
    let settings = load_settings(&state.settings_path);

    app.clipboard()
        .write_text(secret.as_str())
        .map_err(|e| format!("failed to write clipboard: {e}"))?;

    let gen = state.clipboard_gen.fetch_add(1, Ordering::SeqCst) + 1;
    spawn_clipboard_autoclear(app.clone(), gen, secret, settings.clipboard_clear_secs);

    if let Some(ms) = hide_after_ms {
        if ms > 0 {
            let app_hide = app.clone();
            std::thread::spawn(move || {
                std::thread::sleep(Duration::from_millis(ms));
                if let Some(window) = app_hide.get_webview_window("main") {
                    let _ = window.hide();
                }
            });
        } else if let Some(window) = app.get_webview_window("main") {
            let _ = window.hide();
        }
    }

    Ok(())
}

#[tauri::command]
pub fn seed_dev_secrets(state: State<'_, AppState>) -> Result<Vec<SecretSummary>, String> {
    if !cfg!(debug_assertions) {
        return Err("seed_dev_secrets is only available in dev builds".to_string());
    }
    let key = require_key(&state)?;
    let db = VaultDb::open(&state.db_path)?;
    let existing: HashSet<String> = db
        .list_secrets()?
        .into_iter()
        .map(|s| s.title)
        .collect();

    let samples = [
        CreateSecretInput {
            title: "Prod DB - PostgreSQL Avina".to_string(),
            tags: vec![
                "prod".to_string(),
                "postgres".to_string(),
                "db".to_string(),
                "avina".to_string(),
            ],
            secret: "postgresql://avina_prod:S3cur3Pr0d!2026@10.10.20.15:5432/avina_core?sslmode=require".to_string(),
        },
        CreateSecretInput {
            title: "VPN FortiGate - Tài khoản dev".to_string(),
            tags: vec![
                "vpn".to_string(),
                "fortigate".to_string(),
                "dev".to_string(),
                "network".to_string(),
            ],
            secret: "FgDev#2026!AvinaNet".to_string(),
        },
        CreateSecretInput {
            title: "Redis Cache - Staging K8s".to_string(),
            tags: vec![
                "redis".to_string(),
                "staging".to_string(),
                "k8s".to_string(),
                "cache".to_string(),
            ],
            secret: "redis://:StgR3disPass99@redis-master.staging.svc.cluster.local:6379/0".to_string(),
        },
        CreateSecretInput {
            title: "API Key - OpenAI nội bộ".to_string(),
            tags: vec![
                "api".to_string(),
                "openai".to_string(),
                "ai".to_string(),
                "internal".to_string(),
            ],
            secret: "OPENAI_API_KEY=sk-proj-avina-internal-demo-key-9876543210\nOPENAI_ORG_ID=org-avina-prod-2026\nOPENAI_MODEL=gpt-4o-mini".to_string(),
        },
        CreateSecretInput {
            title: "SSH Root - SrvMaster".to_string(),
            tags: vec![
                "ssh".to_string(),
                "root".to_string(),
                "server".to_string(),
                "linux".to_string(),
            ],
            secret: "ssh root@192.168.1.49 -p 2222\nPassphrase: MasterNode!Key#49".to_string(),
        },
    ];

    for sample in &samples {
        if !existing.contains(&sample.title) {
            db.create_secret(sample, &key)?;
        }
    }

    db.list_secrets()
}

#[tauri::command]
pub fn hide_window(app: AppHandle) -> Result<(), String> {
    if let Some(window) = app.get_webview_window("main") {
        window
            .hide()
            .map_err(|e| format!("failed to hide window: {e}"))?;
    }
    Ok(())
}

#[tauri::command]
pub fn get_settings(state: State<'_, AppState>) -> Result<AppSettings, String> {
    state.touch_activity();
    Ok(load_settings(&state.settings_path))
}

#[tauri::command]
pub fn update_settings(
    app: AppHandle,
    settings: AppSettings,
    state: State<'_, AppState>,
) -> Result<AppSettings, String> {
    state.touch_activity();
    let old = load_settings(&state.settings_path);

    if settings.global_hotkey != old.global_hotkey {
        let new_shortcut = parse_shortcut(&settings.global_hotkey)?;
        let _ = app.global_shortcut().unregister_all();
        if let Err(e) = app.global_shortcut().register(new_shortcut) {
            if let Ok(old_shortcut) = parse_shortcut(&old.global_hotkey) {
                let _ = app.global_shortcut().register(old_shortcut);
            }
            return Err(format!(
                "Không thể đăng ký phím tắt {}: {e}",
                settings.global_hotkey
            ));
        }
    }

    if settings.start_with_windows != old.start_with_windows {
        apply_windows_startup(settings.start_with_windows)?;
    }

    save_settings(&state.settings_path, &settings)?;
    Ok(settings)
}

#[tauri::command]
pub fn change_master_password(
    current_password: String,
    new_password: String,
    state: State<'_, AppState>,
) -> Result<(), String> {
    state.touch_activity();
    let mut db = VaultDb::open(&state.db_path)?;
    let new_key = db.change_master_password(&current_password, &new_password)?;
    let mut guard = state
        .master_key
        .lock()
        .map_err(|_| "failed to lock master_key".to_string())?;
    *guard = Some(new_key);
    Ok(())
}

#[tauri::command]
pub fn get_vault_info(state: State<'_, AppState>) -> Result<VaultInfo, String> {
    state.touch_activity();
    let db = VaultDb::open(&state.db_path)?;
    let secret_count = db.count_secrets()?;
    let file_size_bytes = std::fs::metadata(&state.db_path)
        .map(|m| m.len())
        .unwrap_or(0);
    let settings = load_settings(&state.settings_path);
    Ok(VaultInfo {
        vault_path: state.db_path.to_string_lossy().to_string(),
        secret_count,
        file_size_bytes,
        last_backup_at: settings.last_backup_at,
    })
}

#[tauri::command]
pub fn open_vault_folder(state: State<'_, AppState>) -> Result<(), String> {
    state.touch_activity();
    let folder = state
        .db_path
        .parent()
        .ok_or_else(|| "unable to resolve vault folder".to_string())?;
    std::fs::create_dir_all(folder)
        .map_err(|e| format!("failed to create vault folder: {e}"))?;

    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        use std::process::Command;
        const CREATE_NO_WINDOW: u32 = 0x08000000;
        Command::new("explorer")
            .arg(folder)
            .creation_flags(CREATE_NO_WINDOW)
            .spawn()
            .map_err(|e| format!("failed to open folder: {e}"))?;
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = folder;
    }
    Ok(())
}

#[tauri::command]
pub async fn export_vault_backup(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<Option<BackupFileInfo>, String> {
    state.touch_activity();
    let _guard = BlurGuard::new(&state.suppress_blur);
    let date_str = Utc::now().format("%Y%m%d").to_string();
    let default_name = format!("snapkey-backup-{date_str}.snapkey");
    let app_clone = app.clone();

    let picked = tauri::async_runtime::spawn_blocking(move || {
        app_clone
            .dialog()
            .file()
            .set_file_name(&default_name)
            .add_filter("SnapKey Vault Backup", &["snapkey", "db"])
            .blocking_save_file()
    })
    .await
    .map_err(|e| format!("dialog task failed: {e}"))?;

    let Some(file_path) = picked else {
        return Ok(None);
    };
    let dest_path = file_path
        .into_path()
        .map_err(|e| format!("invalid backup destination path: {e}"))?;

    std::fs::copy(&state.db_path, &dest_path)
        .map_err(|e| format!("Không thể sao lưu tệp Vault: {e}"))?;

    let size_bytes = std::fs::metadata(&dest_path).map(|m| m.len()).unwrap_or(0);
    let file_name = dest_path
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_default();

    let mut settings = load_settings(&state.settings_path);
    settings.last_backup_at = Some(Utc::now().to_rfc3339());
    save_settings(&state.settings_path, &settings)?;

    Ok(Some(BackupFileInfo {
        path: dest_path.to_string_lossy().to_string(),
        file_name,
        size_bytes,
    }))
}

#[tauri::command]
pub async fn pick_backup_file(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<Option<BackupFileInfo>, String> {
    state.touch_activity();
    let _guard = BlurGuard::new(&state.suppress_blur);
    let app_clone = app.clone();

    let picked = tauri::async_runtime::spawn_blocking(move || {
        app_clone
            .dialog()
            .file()
            .add_filter("SnapKey Vault Backup", &["snapkey", "db"])
            .blocking_pick_file()
    })
    .await
    .map_err(|e| format!("dialog task failed: {e}"))?;

    let Some(file_path) = picked else {
        return Ok(None);
    };
    let path = file_path
        .into_path()
        .map_err(|e| format!("invalid backup file path: {e}"))?;

    let size_bytes = std::fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
    let file_name = path
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_default();

    Ok(Some(BackupFileInfo {
        path: path.to_string_lossy().to_string(),
        file_name,
        size_bytes,
    }))
}

#[tauri::command]
pub fn restore_vault_backup(
    app: AppHandle,
    path: String,
    state: State<'_, AppState>,
) -> Result<(), String> {
    state.touch_activity();
    let src_path = Path::new(&path);
    validate_backup_db(src_path)?;

    if let Some(parent) = state.db_path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| format!("failed to create vault directory: {e}"))?;
    }
    let tmp_path = state.db_path.with_extension("db.restore.tmp");
    std::fs::copy(src_path, &tmp_path)
        .map_err(|e| format!("Không thể đọc tệp sao lưu: {e}"))?;
    std::fs::rename(&tmp_path, &state.db_path)
        .map_err(|e| format!("Không thể khôi phục tệp Vault: {e}"))?;

    state.lock_key();
    let _ = app.emit("snapkey://vault-locked", ());
    Ok(())
}

#[tauri::command]
pub fn set_blur_suppressed(suppressed: bool, state: State<'_, AppState>) {
    state.suppress_blur.store(suppressed, Ordering::SeqCst);
}
