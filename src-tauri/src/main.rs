#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod analyzer;
mod browse;
mod duplicates;
mod scanner;
mod search;

use std::{path::PathBuf, sync::{Arc, Mutex, atomic::{AtomicBool, Ordering}}};
use tauri::{AppHandle, Emitter, State};

#[derive(Default)]
struct AppState {
    cancel: Arc<AtomicBool>,
    running: AtomicBool,
    hash_cancel: Arc<AtomicBool>,
    hashing: AtomicBool,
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

#[tauri::command]
async fn search_files(query: search::Query, state: State<'_, AppState>) -> Result<search::Results, String> {
    let guard = state.last_scan.lock().unwrap();
    let scan = guard.as_ref().ok_or("Scan a folder first.")?;
    Ok(search::search(&scan.nodes, &query))
}

/// Takes an id from the current scan, never a path from the interface.
#[tauri::command]
fn reveal_item(id: usize, state: State<'_, AppState>) -> Result<(), String> {
    let guard = state.last_scan.lock().unwrap();
    let scan = guard.as_ref().filter(|s| id < s.nodes.len()).ok_or("Item not found. Scan again.")?;
    tauri_plugin_opener::reveal_item_in_dir(analyzer::item(&scan.nodes, id).path)
        .map_err(|e| format!("Could not show this item: {e}"))
}

#[derive(serde::Serialize)]
struct DupFile { id: usize, #[serde(flatten)] item: analyzer::Item }

#[derive(serde::Serialize)]
struct DupGroup { size: u64, files: Vec<DupFile> }

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct DupReport { groups: Vec<DupGroup>, total_groups: usize, savings: u64, skipped: usize }

#[tauri::command]
async fn find_duplicates(app: AppHandle, state: State<'_, AppState>) -> Result<Option<DupReport>, String> {
    let files: Vec<duplicates::Candidate> = {
        let guard = state.last_scan.lock().unwrap();
        let nodes = &guard.as_ref().ok_or("Scan a folder first.")?.nodes;
        (0..nodes.len()).filter(|&i| !nodes[i].is_dir)
            .map(|id| duplicates::Candidate { id, path: analyzer::item(nodes, id).path.into(), size: nodes[id].size })
            .collect()
    };
    if state.hashing.swap(true, Ordering::SeqCst) {
        return Err("A duplicate check is already running.".into());
    }
    state.hash_cancel.store(false, Ordering::SeqCst);
    let cancel = state.hash_cancel.clone();
    let result = tauri::async_runtime::spawn_blocking(move || {
        duplicates::find(files, &cancel, |done, total| { let _ = app.emit("hash-progress", (done, total)); })
    })
    .await;
    state.hashing.store(false, Ordering::SeqCst);

    let Some(found) = result.map_err(|e| e.to_string())? else { return Ok(None) };
    let guard = state.last_scan.lock().unwrap();
    let nodes = &guard.as_ref().ok_or("Scan a folder first.")?.nodes;
    let total_groups = found.groups.len();
    let savings = found.groups.iter().map(|(size, ids)| size * (ids.len() as u64 - 1)).sum();
    let groups = found.groups.into_iter().take(200).map(|(size, ids)| DupGroup {
        size,
        // A newer scan may have replaced the tree, so skip ids that no longer exist.
        files: ids.into_iter().filter(|&id| id < nodes.len()).map(|id| DupFile { id, item: analyzer::item(nodes, id) }).collect(),
    }).filter(|g| !g.files.is_empty()).collect();
    Ok(Some(DupReport { groups, total_groups, savings, skipped: found.skipped }))
}

#[tauri::command]
fn cancel_duplicates(state: State<'_, AppState>) {
    state.hash_cancel.store(true, Ordering::SeqCst);
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(AppState::default())
        .invoke_handler(tauri::generate_handler![start_scan, cancel_scan, get_folder, search_files, reveal_item, find_duplicates, cancel_duplicates])
        .run(tauri::generate_context!())
        .expect("failed to start FolderAtlas");
}
