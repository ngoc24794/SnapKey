mod commands;
mod crypto;
mod db;
mod models;
mod tray;

use tauri::{Manager, WindowEvent};
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, Shortcut, ShortcutState};

use crate::commands::{
    copy_secret_to_clipboard, create_secret, delete_secret, get_secret, hide_window, init_vault,
    list_secrets, lock_vault, seed_dev_secrets, toggle_main_window, unlock_vault, update_secret,
    vault_status, AppState,
};
use crate::db::resolve_vault_db_path;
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
        .setup(|app| {
            let fallback_dir = app.path().app_data_dir().ok();
            let db_path = resolve_vault_db_path(fallback_dir)?;
            app.manage(AppState::new(db_path));

            setup_tray(app.handle())?;

            let alt_space = Shortcut::new(Some(Modifiers::ALT), Code::Space);
            if app.global_shortcut().register(alt_space).is_err() {
                let fallback = Shortcut::new(
                    Some(Modifiers::CONTROL | Modifiers::SHIFT),
                    Code::KeyK,
                );
                let _ = app.global_shortcut().register(fallback);
            }

            Ok(())
        })
        .on_window_event(|window, event| {
            if window.label() == "main" {
                match event {
                    WindowEvent::Focused(false) => {
                        let _ = window.hide();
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
            copy_secret_to_clipboard,
            seed_dev_secrets,
            hide_window
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
