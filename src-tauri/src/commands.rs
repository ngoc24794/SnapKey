use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;
use std::time::Duration;

use tauri::{AppHandle, Emitter, Manager, State};
use tauri_plugin_clipboard_manager::ClipboardExt;
use zeroize::Zeroizing;

use crate::crypto::{
    create_verification_token, derive_key_from_b64_salt, generate_salt_b64, verify_key,
};
use crate::db::VaultDb;
use crate::models::{
    CreateSecretInput, SecretDetail, SecretSummary, SecretType, UpdateSecretInput, VaultStatus,
};

pub struct AppState {
    pub db_path: PathBuf,
    pub master_key: Mutex<Option<Zeroizing<[u8; 32]>>>,
    pub clipboard_gen: AtomicU64,
}

impl AppState {
    pub fn new(db_path: PathBuf) -> Self {
        Self {
            db_path,
            master_key: Mutex::new(None),
            clipboard_gen: AtomicU64::new(0),
        }
    }

    pub fn lock_key(&self) {
        if let Ok(mut guard) = self.master_key.lock() {
            *guard = None;
        }
    }
}

pub fn toggle_main_window(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let visible = window.is_visible().unwrap_or(false);
        if visible {
            let _ = window.hide();
        } else {
            let _ = window.show();
            let _ = window.unminimize();
            let _ = window.set_focus();
            let _ = app.emit("snapkey://summon", ());
        }
    }
}

fn require_key(state: &AppState) -> Result<Zeroizing<[u8; 32]>, String> {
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
    let unlocked = state
        .master_key
        .lock()
        .map(|guard| guard.is_some())
        .unwrap_or(false);
    Ok(VaultStatus {
        initialized,
        unlocked,
        is_dev: cfg!(debug_assertions),
    })
}

#[tauri::command]
pub fn vault_status(state: State<'_, AppState>) -> Result<VaultStatus, String> {
    let db = VaultDb::open(&state.db_path)?;
    build_status(&db, &state)
}

#[tauri::command]
pub fn init_vault(password: String, state: State<'_, AppState>) -> Result<VaultStatus, String> {
    if password.trim().is_empty() {
        return Err("master password cannot be empty".to_string());
    }
    let db = VaultDb::open(&state.db_path)?;
    if db.is_initialized()? {
        return Err("vault is already initialized".to_string());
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
    if password.trim().is_empty() {
        return Err("master password cannot be empty".to_string());
    }
    let db = VaultDb::open(&state.db_path)?;
    let meta = db
        .get_meta()?
        .ok_or_else(|| "vault is not initialized".to_string())?;
    let key = derive_key_from_b64_salt(&password, &meta.salt)?;
    if !verify_key(&key, &meta.verify_token, &meta.verify_nonce) {
        return Err("invalid master password".to_string());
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
pub fn copy_secret_to_clipboard(
    app: AppHandle,
    id: String,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let key = require_key(&state)?;
    let db = VaultDb::open(&state.db_path)?;
    let detail = db.get_secret(&id, &key)?;
    let secret = Zeroizing::new(detail.secret);

    app.clipboard()
        .write_text(secret.as_str())
        .map_err(|e| format!("failed to write clipboard: {e}"))?;

    if let Some(window) = app.get_webview_window("main") {
        let _ = window.hide();
    }

    let gen = state.clipboard_gen.fetch_add(1, Ordering::SeqCst) + 1;
    let app_handle = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_secs(20));
        let current_gen = app_handle.state::<AppState>().clipboard_gen.load(Ordering::SeqCst);
        if current_gen == gen {
            if let Ok(current_text) = app_handle.clipboard().read_text() {
                if current_text == secret.as_str() {
                    let _ = app_handle.clipboard().write_text("");
                }
            }
        }
        drop(secret);
    });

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
            secret_type: SecretType::ConnectionString,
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
            secret_type: SecretType::Password,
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
            secret_type: SecretType::ConnectionString,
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
            secret_type: SecretType::Env,
            secret: "OPENAI_API_KEY=sk-proj-avina-internal-demo-key-9876543210".to_string(),
        },
        CreateSecretInput {
            title: "SSH Root - SrvMaster".to_string(),
            tags: vec![
                "ssh".to_string(),
                "root".to_string(),
                "server".to_string(),
                "linux".to_string(),
            ],
            secret_type: SecretType::Note,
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
