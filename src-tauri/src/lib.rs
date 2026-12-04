mod commands;
mod crypto;
mod db;
mod models;
mod settings;
mod tray;

use std::sync::atomic::Ordering;
use std::time::Duration;

use tauri::{Emitter, Manager, WindowEvent};
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, Shortcut, ShortcutState};

use crate::commands::{
    change_master_password, copy_secret_to_clipboard, copy_text_to_clipboard, create_secret,
    current_epoch_secs, delete_secret, delete_secrets, export_vault_backup, get_secret, get_settings,
    get_vault_info, hide_window, init_vault, list_secrets, lock_vault, open_vault_folder,
    pick_backup_file, restore_vault_backup, seed_dev_secrets, set_blur_suppressed,
    toggle_main_window, unlock_vault, update_secret, update_settings, vault_status, AppState,
};
use crate::db::resolve_vault_db_path;
use crate::settings::{load_settings, parse_shortcut};
use crate::tray::setup_tray;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, _shortcut, event| {
                    if event.state() == ShortcutState::Pressed {
                        toggle_main_window(app);
                    }
                })
                .build(),
        )
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let fallback_dir = app.path().app_data_dir().ok();
            let db_path = resolve_vault_db_path(fallback_dir)?;
            let state = AppState::new(db_path);
            let loaded_settings = load_settings(&state.settings_path);
            app.manage(state);

            setup_tray(app.handle())?;

            let preferred = parse_shortcut(&loaded_settings.global_hotkey)
                .unwrap_or_else(|_| Shortcut::new(Some(Modifiers::ALT), Code::Space));
            if app.global_shortcut().register(preferred).is_err() {
                let fallback = Shortcut::new(
                    Some(Modifiers::CONTROL | Modifiers::SHIFT),
                    Code::KeyK,
                );
                let _ = app.global_shortcut().register(fallback);
            }

            let app_handle = app.handle().clone();
            std::thread::spawn(move || loop {
                std::thread::sleep(Duration::from_secs(15));
                let state = app_handle.state::<AppState>();
                if !state.is_unlocked() {
                    continue;
                }
                let settings = load_settings(&state.settings_path);
                if settings.auto_lock_mins == 0 {
                    continue;
                }
                let now = current_epoch_secs();
                let last = state.last_activity_epoch.load(Ordering::SeqCst);
                if now.saturating_sub(last) >= settings.auto_lock_mins * 60 {
                    state.lock_key();
                    let _ = app_handle.emit("snapkey://vault-locked", ());
                }
            });

            Ok(())
        })
        .on_window_event(|window, event| {
            if window.label() == "main" {
                match event {
                    WindowEvent::Focused(false) => {
                        let suppress = window
                            .app_handle()
                            .state::<AppState>()
                            .suppress_blur
                            .load(Ordering::SeqCst);
                        if !suppress {
                            let _ = window.hide();
                        }
                    }
                    WindowEvent::CloseRequested { api, .. } => {
                        api.prevent_close();
                        let _ = window.hide();
                    }
                    _ => {}
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            vault_status,
            init_vault,
            unlock_vault,
            lock_vault,
            list_secrets,
            get_secret,
            create_secret,
            update_secret,
            delete_secret,
            delete_secrets,
            copy_secret_to_clipboard,
            copy_text_to_clipboard,
            seed_dev_secrets,
            hide_window,
            get_settings,
            update_settings,
            change_master_password,
            get_vault_info,
            open_vault_folder,
            export_vault_backup,
            pick_backup_file,
            restore_vault_backup,
            set_blur_suppressed
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
