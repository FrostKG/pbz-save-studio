#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use pbz_core::api::Studio;
use serde_json::Value;
use std::sync::{Arc, Mutex};
use tauri::{Manager, State};

type Shared = Arc<Mutex<Studio>>;

/// Runs off the UI thread: reading the game executable and saving take a moment.
#[tauri::command]
async fn call(studio: State<'_, Shared>, method: String, params: Value) -> Result<Value, String> {
    let studio = studio.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let mut studio = studio.lock().unwrap_or_else(|e| e.into_inner());
        studio.call(&method, params).map_err(|e| format!("{e:#}"))
    }).await.map_err(|e| e.to_string())?
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            // Beside the program, where people look for their backups.
            let data = std::env::current_exe()?.with_file_name("PBZ-Save-Studio-data");
            app.manage::<Shared>(Arc::new(Mutex::new(Studio::new(data))));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![call])
        .run(tauri::generate_context!())
        .expect("failed to start PBZ Save Studio");
}
