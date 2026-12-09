//! FrameGui — desktop GUI over the AlecaFrame cache.
//!
//! Safety contract: read-only access to `%LOCALAPPDATA%\AlecaFrame\lastData.dat`
//! and public HTTP APIs (warframestat.us). No game memory, no writes to
//! AlecaFrame's folder, no token logging.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::path::PathBuf;
use std::sync::mpsc;
use std::time::Duration;

use notify::Watcher as _;
use tauri::Emitter as _;

use framegui_lib::{cache, worldstate};

/// Read the cache and return the full state (inventory + assembly).
#[tauri::command]
fn get_state() -> Result<framegui_lib::GameState, String> {
    framegui_lib::load_state(None, cache::DEFAULT_KEY_HEX, cache::DEFAULT_IV_HEX)
}

/// Fetch the live worldstate (warframestat.us, in-memory cache 2 min).
#[tauri::command]
async fn get_worldstate(force: bool) -> Result<serde_json::Value, String> {
    tauri::async_runtime::spawn_blocking(move || worldstate::get(force))
        .await
        .map_err(|e| e.to_string())?
}

/// Resolve the AlecaFrame directory without depending on tauri internals.
fn aleca_dir() -> Option<PathBuf> {
    let base = std::env::var_os("LOCALAPPDATA")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from)?;
    let dir = base.join("AlecaFrame");
    dir.exists().then_some(dir)
}

/// Watch `lastData.dat` for modifications and emit `cache-changed` to the UI.
fn spawn_cache_watcher(app: tauri::AppHandle) {
    std::thread::spawn(move || {
        let Some(dir) = aleca_dir() else { return };
        let (tx, rx) = mpsc::channel::<()>();

        let mut watcher = match notify::recommended_watcher(
            move |res: notify::Result<notify::Event>| {
                if let Ok(ev) = res {
                    let relevant = ev.paths.iter().any(|p| {
                        p.file_name()
                            .map(|f| f == "lastData.dat")
                            .unwrap_or(false)
                    });
                    if relevant {
                        let _ = tx.send(());
                    }
                }
            },
        ) {
            Ok(w) => w,
            Err(_) => return,
        };
        if watcher.watch(&dir, notify::RecursiveMode::NonRecursive).is_err() {
            return;
        }

        loop {
            // On first event, wait a quiet period in case AlecaFrame is still
            // writing (it rewrites the file in bursts), then notify the UI.
            if rx.recv().is_err() {
                break;
            }
            let _ = rx.recv_timeout(Duration::from_millis(2500));
            let _ = app.emit("cache-changed", ());
        }
    });
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![get_state, get_worldstate])
        .setup(|app| {
            spawn_cache_watcher(app.handle().clone());
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running FrameGui");
}