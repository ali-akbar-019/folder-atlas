#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod analyzer;
mod browse;
mod scanner;

use std::{path::PathBuf, sync::{Arc, Mutex, atomic::{AtomicBool, Ordering}}};
use tauri::{AppHandle, Emitter, State};

#[derive(Default)]
struct AppState {
    cancel: Arc<AtomicBool>,
    running: AtomicBool,
    last_scan: Mutex<Option<scanner::Scan>>,
}

#[derive(serde::Serialize)]
struct Outcome {
    stats: scanner::Stats,
    warnings: Vec<String>,
    analysis: analyzer::Analysis,
}

#[tauri::command]
async fn start_scan(path: String, app: AppHandle, state: State<'_, AppState>) -> Result<Option<Outcome>, String> {
    if state.running.swap(true, Ordering::SeqCst) {
        return Err("A scan is already running.".into());
    }
    state.cancel.store(false, Ordering::SeqCst);
    let cancel = state.cancel.clone();
    let result = tauri::async_runtime::spawn_blocking(move || {
        scanner::scan(&PathBuf::from(path), &cancel, |s| { let _ = app.emit("scan-progress", s.clone()); })
    })
    .await;
    state.running.store(false, Ordering::SeqCst);

    let scan = result.map_err(|e| e.to_string())?.map_err(|e| e.to_string())?;
    Ok(scan.map(|s| {
        let outcome = Outcome { stats: s.stats.clone(), warnings: s.warnings.clone(), analysis: analyzer::analyze(&s.nodes) };
        *state.last_scan.lock().unwrap() = Some(s);
        outcome
    }))
}

#[tauri::command]
fn cancel_scan(state: State<'_, AppState>) {
    state.cancel.store(true, Ordering::SeqCst);
}

#[tauri::command]
fn get_folder(id: usize, state: State<'_, AppState>) -> Result<browse::Folder, String> {
    state.last_scan.lock().unwrap().as_ref()
        .and_then(|s| browse::folder(&s.nodes, id))
        .ok_or_else(|| "This folder is no longer available. Scan again.".into())
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(AppState::default())
        .invoke_handler(tauri::generate_handler![start_scan, cancel_scan, get_folder])
        .run(tauri::generate_context!())
        .expect("failed to start FolderAtlas");
}
