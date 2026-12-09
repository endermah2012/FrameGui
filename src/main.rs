//! FrameGui — desktop GUI over the AlecaFrame cache.
//!
//! Safety contract: read-only access to the AlecaFrame cache file
//! (`%LOCALAPPDATA%\AlecaFrame\lastData.dat` by default) and public HTTP APIs
//! (warframestat.us). No game memory, no writes to AlecaFrame's folder, no
//! token logging.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::path::PathBuf;
use std::sync::mpsc;
use std::time::{Duration, UNIX_EPOCH};

use tauri::Emitter as _;

use framegui_lib::{cache, itemdb, worldstate};

/// Read the cache and return the full state (inventory + assembly).
/// `cache_path`/`key_hex`/`iv_hex` may be empty (auto-detect + defaults).
#[tauri::command]
fn get_state(
    cache_path: Option<String>,
    key_hex: Option<String>,
    iv_hex: Option<String>,
) -> Result<framegui_lib::GameState, String> {
    let pick = |v: Option<String>, d: &str| {
        v.map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| d.to_string())
    };
    let key = pick(key_hex, cache::DEFAULT_KEY_HEX);
    let iv = pick(iv_hex, cache::DEFAULT_IV_HEX);
    framegui_lib::load_state(cache_path.as_deref(), &key, &iv)
}

/// Metadata about the cache file for the settings tab (never the contents).
#[tauri::command]
fn cache_info(cache_path: Option<String>) -> Result<serde_json::Value, String> {
    let path = cache::resolve_path(cache_path.as_deref()).map_err(|e| e.to_string())?;
    let meta = std::fs::metadata(&path).map_err(|e| format!("{}: {}", path.display(), e))?;
    let modified = meta
        .modified()
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_secs());
    Ok(serde_json::json!({
        "path": path.display().to_string(),
        "bytes": meta.len(),
        "modified": modified,
    }))
}

/// Fetch the live worldstate (warframestat.us, in-memory cache 2 min).
#[tauri::command]
async fn get_worldstate(force: bool) -> Result<serde_json::Value, String> {
    tauri::async_runtime::spawn_blocking(move || {
        worldstate::get(force).map(framegui_lib::enrich_worldstate)
    })
    .await
    .map_err(|e| e.to_string())?
}

/// Batch item metadata (EN/RU names + icon file names) from AlecaFrame's
/// cachedData folder. Heavy one-time load happens on a blocking thread.
#[tauri::command]
async fn get_item_meta(types: Vec<String>) -> Result<std::collections::HashMap<String, itemdb::ItemMeta>, String> {
    tauri::async_runtime::spawn_blocking(move || itemdb::meta_for(&types))
        .await
        .map_err(|e| e.to_string())
}

// ---------- cache file watcher ----------

#[derive(Clone)]
enum WatchMsg {
    /// Watch this directory instead of the current one.
    Config(PathBuf),
    /// A `lastData.dat` event happened in the watched directory.
    Event,
}

/// Handle the UI uses to point the watcher at a (custom) cache directory.
struct WatcherHandle(mpsc::Sender<WatchMsg>);

/// Resolve the default AlecaFrame directory.
fn aleca_dir() -> Option<PathBuf> {
    let base = std::env::var_os("LOCALAPPDATA")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from)?;
    let dir = base.join("AlecaFrame");
    dir.exists().then_some(dir)
}

fn is_cache_event(ev: &notify::Event) -> bool {
    ev.paths.iter().any(|p| {
        p.file_name()
            .map(|f| f == "lastData.dat")
            .unwrap_or(false)
    })
}

/// Spawn the watcher thread. It watches one directory at a time (the default
/// AlecaFrame dir, or a custom one the UI sets) and emits `cache-changed`
/// after a quiet period, so we only read the file once AlecaFrame is done
/// writing it.
fn spawn_cache_watcher(
    app: tauri::AppHandle,
    tx: mpsc::Sender<WatchMsg>,
    rx: mpsc::Receiver<WatchMsg>,
) {
    std::thread::spawn(move || {
        let mut watcher: Option<Box<dyn notify::Watcher>> = None;
        let mut watched: Option<PathBuf> = None;

        // (Re)start the watcher on `dir`.
        fn watch(
            watcher: &mut Option<Box<dyn notify::Watcher>>,
            watched: &mut Option<PathBuf>,
            tx: &mpsc::Sender<WatchMsg>,
            dir: PathBuf,
        ) {
            if *watched == Some(dir.clone()) {
                return;
            }
            let tx = tx.clone();
            let w: Box<dyn notify::Watcher> = match notify::recommended_watcher(
                move |res: notify::Result<notify::Event>| {
                    if let Ok(ev) = res {
                        if is_cache_event(&ev) {
                            let _ = tx.send(WatchMsg::Event);
                        }
                    }
                },
            ) {
                Ok(w) => Box::new(w),
                Err(_) => return,
            };
            let mut w = w;
            if w.watch(&dir, notify::RecursiveMode::NonRecursive).is_ok() {
                *watcher = Some(w);
                *watched = Some(dir);
            }
        }

        if let Some(dir) = aleca_dir() {
            watch(&mut watcher, &mut watched, &tx, dir);
        }

        while let Ok(msg) = rx.recv() {
            match msg {
                WatchMsg::Config(dir) => watch(&mut watcher, &mut watched, &tx, dir),
                WatchMsg::Event => {
                    // Quiet period: wait until no more events for 2.5 s, then
                    // notify the UI. Config changes that arrive meanwhile are
                    // applied after the emit.
                    let mut deferred = None;
                    loop {
                        match rx.recv_timeout(Duration::from_millis(2500)) {
                            Ok(WatchMsg::Event) => continue,
                            Ok(WatchMsg::Config(dir)) => {
                                deferred = Some(dir);
                                break;
                            }
                            Err(mpsc::RecvTimeoutError::Timeout) => break,
                            Err(mpsc::RecvTimeoutError::Disconnected) => return,
                        }
                    }
                    let _ = app.emit("cache-changed", ());
                    if let Some(dir) = deferred {
                        watch(&mut watcher, &mut watched, &tx, dir);
                    }
                }
            }
        }
    });
}

#[tauri::command]
fn watch_dir(handle: tauri::State<WatcherHandle>, dir: String) {
    let dir = PathBuf::from(dir.trim());
    if !dir.is_dir() {
        return;
    }
    let _ = handle.0.send(WatchMsg::Config(dir));
}

fn main() {
    let (tx, rx) = mpsc::channel::<WatchMsg>();

    tauri::Builder::default()
        .manage(WatcherHandle(tx.clone()))
        .invoke_handler(tauri::generate_handler![
            get_state,
            get_worldstate,
            cache_info,
            get_item_meta,
            watch_dir
        ])
        .setup(move |app| {
            spawn_cache_watcher(app.handle().clone(), tx, rx);
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running FrameGui");
}