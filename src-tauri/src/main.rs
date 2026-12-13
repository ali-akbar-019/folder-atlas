#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod analyzer;
mod browse;
mod cleanup;
mod demo;
mod duplicates;
mod export;
mod junk;
mod persist;
mod scanner;
mod search;

use std::{collections::HashSet, path::PathBuf, sync::{Arc, Mutex, atomic::{AtomicBool, AtomicU64, Ordering}}};
use tauri::{AppHandle, Emitter, State};

#[derive(Default)]
struct AppState {
    cancel: Arc<AtomicBool>,
    running: AtomicBool,
    hash_cancel: Arc<AtomicBool>,
    hashing: AtomicBool,
    generation: AtomicU64,
    demo: Mutex<Option<Vec<u64>>>,
    dup_groups: Mutex<Vec<Vec<usize>>>,
    trashed: Mutex<HashSet<usize>>,
    last_scan: Mutex<Option<scanner::Scan>>,
}

#[derive(serde::Serialize)]
struct Outcome {
    stats: scanner::Stats,
    warnings: Vec<String>,
    analysis: analyzer::Analysis,
    demo: bool,
}

#[tauri::command]
async fn start_scan(path: String, app: AppHandle, state: State<'_, AppState>) -> Result<Option<Outcome>, String> {
    if state.running.swap(true, Ordering::SeqCst) {
        return Err("A scan is already running.".into());
    }
    state.cancel.store(false, Ordering::SeqCst);
    let cancel = state.cancel.clone();
    let excluded = persist::read::<persist::Settings>(&app, "settings.json").excluded;
    let root = path.clone();
    let app2 = app.clone();
    let result = tauri::async_runtime::spawn_blocking(move || {
        scanner::scan(&PathBuf::from(path), &cancel, &excluded, |s| { let _ = app.emit("scan-progress", s.clone()); })
    })
    .await;
    state.running.store(false, Ordering::SeqCst);

    let scan = result.map_err(|e| e.to_string())?.map_err(|e| e.to_string())?;
    Ok(scan.map(|s| {
        let mut outcome = Outcome { stats: s.stats.clone(), warnings: s.warnings.clone(), analysis: analyzer::analyze(&s.nodes), demo: false };
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
        let mut history: Vec<persist::Entry> = persist::read(&app2, "history.json");
        history.insert(0, persist::Entry { id: now * 1000 + history.len() as u64, root, completed_at: now, total_size: s.stats.total_size,
            file_count: s.stats.file_count, folder_count: s.stats.folder_count, error_count: s.stats.error_count });
        history.truncate(100);
        if let Err(e) = persist::write(&app2, "history.json", &history) { outcome.warnings.push(e); }
        *state.last_scan.lock().unwrap() = Some(s);
        *state.demo.lock().unwrap() = None;
        state.generation.fetch_add(1, Ordering::SeqCst);
        state.dup_groups.lock().unwrap().clear();
        state.trashed.lock().unwrap().clear();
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
    if state.demo.lock().unwrap().is_some() {
        return Err("The demo uses sample data, so there is no real file to show.".into());
    }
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
    let generation = state.generation.load(Ordering::SeqCst);
    let demo_keys = state.demo.lock().unwrap().clone();
    let files: Vec<duplicates::Candidate> = {
        let guard = state.last_scan.lock().unwrap();
        let nodes = &guard.as_ref().ok_or("Scan a folder first.")?.nodes;
        (0..nodes.len()).filter(|&i| !nodes[i].is_dir)
            .map(|id| duplicates::Candidate { id, path: analyzer::item(nodes, id).path.into(), size: nodes[id].size })
            .collect()
    };
    let found = if let Some(keys) = demo_keys {
        let guard = state.last_scan.lock().unwrap();
        let nodes = &guard.as_ref().ok_or("Scan a folder first.")?.nodes;
        duplicates::Found { groups: demo::duplicate_groups(nodes, &keys), skipped: 0 }
    } else {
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
    found
    };
    if state.generation.load(Ordering::SeqCst) != generation {
        return Err("The folder was scanned again during the check. Run the check again.".into());
    }
    *state.dup_groups.lock().unwrap() = found.groups.iter().map(|(_, ids)| ids.clone()).collect();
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

#[derive(serde::Serialize)]
struct Moved { id: usize, path: String, ok: bool, message: String }

/// Paths are rebuilt from the scan, so the interface can only name items it was shown.
#[tauri::command]
async fn trash_items(ids: Vec<usize>, state: State<'_, AppState>) -> Result<Vec<Moved>, String> {
    let mut ids = ids;
    ids.sort_unstable();
    ids.dedup();
    let (planned, invalid): (Vec<_>, Vec<_>) = {
        let guard = state.last_scan.lock().unwrap();
        let nodes = &guard.as_ref().ok_or("Scan a folder first.")?.nodes;
        ids.iter().partition(|&&id| id < nodes.len() && !nodes[id].is_dir)
    };
    let planned: Vec<cleanup::Planned> = {
        let guard = state.last_scan.lock().unwrap();
        let nodes = &guard.as_ref().ok_or("Scan a folder first.")?.nodes;
        planned.iter().map(|&id| cleanup::Planned { id, path: analyzer::item(nodes, id).path.into(), size: nodes[id].size, modified: nodes[id].modified }).collect()
    };
    let demo = state.demo.lock().unwrap().is_some();
    let blocked = cleanup::blocked(&state.dup_groups.lock().unwrap(), &state.trashed.lock().unwrap(), &ids);

    let mut results = tauri::async_runtime::spawn_blocking(move || {
        planned.into_iter().map(|p| {
            let outcome = if blocked.contains(&p.id) {
                Err("This would remove every copy of a set of identical files. Keep at least one.".to_string())
            } else if demo {
                Ok(())
            } else {
                cleanup::validate(&p).and_then(|_| trash::delete(&p.path).map_err(|e| format!("The system could not move this file: {e}")))
            };
            Moved { id: p.id, path: p.path.display().to_string(), ok: outcome.is_ok(), message: outcome.err().unwrap_or_else(|| if demo { "Removed from the sample data. Nothing on this computer changed.".into() } else { "Moved to the system trash.".into() }) }
        }).collect::<Vec<_>>()
    }).await.map_err(|e| e.to_string())?;

    state.trashed.lock().unwrap().extend(results.iter().filter(|r| r.ok).map(|r| r.id));
    results.extend(invalid.into_iter().map(|id| Moved { id, path: String::new(), ok: false, message: "This item is not a file from the current scan.".into() }));
    Ok(results)
}

#[tauri::command]
fn find_leftovers(state: State<'_, AppState>) -> Result<Vec<junk::Leftover>, String> {
    let guard = state.last_scan.lock().unwrap();
    Ok(junk::find(&guard.as_ref().ok_or("Scan a folder first.")?.nodes))
}

#[tauri::command]
fn get_settings(app: AppHandle) -> persist::Settings { persist::read(&app, "settings.json") }

#[tauri::command]
fn save_settings(settings: persist::Settings, app: AppHandle) -> Result<(), String> { persist::write(&app, "settings.json", &settings) }

#[tauri::command]
fn get_history(app: AppHandle) -> Vec<persist::Entry> { persist::read(&app, "history.json") }

/// With no id, clears the whole history.
#[tauri::command]
fn delete_history(id: Option<u64>, app: AppHandle) -> Result<(), String> {
    let mut history: Vec<persist::Entry> = persist::read(&app, "history.json");
    history.retain(|e| id.is_some_and(|i| e.id != i));
    persist::write(&app, "history.json", &history)
}

/// kind is json, csv or report; the path comes from the native save dialog.
#[tauri::command]
fn export_scan(kind: String, path: String, state: State<'_, AppState>) -> Result<(), String> {
    let guard = state.last_scan.lock().unwrap();
    let scan = guard.as_ref().ok_or("Scan a folder first.")?;
    let (root, analysis) = (scan.nodes[0].name.as_str(), analyzer::analyze(&scan.nodes));
    let text = match kind.as_str() {
        "csv" => export::csv(&scan.nodes),
        "json" => export::json(root, &scan.stats, &analysis).map_err(|e| e.to_string())?,
        "report" => export::report(root, &scan.stats, &analysis),
        _ => return Err("Unknown export type.".into()),
    };
    std::fs::write(&path, text).map_err(|e| format!("Could not write {path}: {e}"))
}

fn install_demo(state: &AppState, nodes: Vec<scanner::Node>, keys: Vec<u64>) -> Outcome {
    let scan = demo::scan_of(nodes);
    let outcome = Outcome { stats: scan.stats.clone(), warnings: Vec::new(), analysis: analyzer::analyze(&scan.nodes), demo: true };
    *state.last_scan.lock().unwrap() = Some(scan);
    *state.demo.lock().unwrap() = Some(keys);
    state.generation.fetch_add(1, Ordering::SeqCst);
    state.dup_groups.lock().unwrap().clear();
    state.trashed.lock().unwrap().clear();
    outcome
}

/// Also used to reset the demo to its original state.
#[tauri::command]
fn load_demo(state: State<'_, AppState>) -> Outcome {
    let (nodes, keys) = demo::generate();
    install_demo(&state, nodes, keys)
}

/// Applies the simulated cleanup to the sample data and returns the new summary.
#[tauri::command]
fn refresh_demo(state: State<'_, AppState>) -> Result<Outcome, String> {
    let keys = state.demo.lock().unwrap().clone().ok_or("The demo is not loaded.")?;
    let gone = state.trashed.lock().unwrap().clone();
    let (nodes, keys) = {
        let guard = state.last_scan.lock().unwrap();
        demo::remove(&guard.as_ref().ok_or("The demo is not loaded.")?.nodes, &keys, &gone)
    };
    Ok(install_demo(&state, nodes, keys))
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(AppState::default())
        .invoke_handler(tauri::generate_handler![start_scan, cancel_scan, get_folder, search_files, reveal_item, find_duplicates, cancel_duplicates, trash_items, find_leftovers, get_settings, save_settings, get_history, delete_history, export_scan, load_demo, refresh_demo])
        .run(tauri::generate_context!())
        .expect("failed to start FolderAtlas");
}
