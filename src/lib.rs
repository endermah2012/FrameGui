//! framegui core library.
//!
//! Shared by the Tauri GUI (`src/main.rs`) and the CLI (`src/bin/wfkit.rs`).
//!
//! Safety contract: the only game-related input is the local cache file that
//! AlecaFrame writes to disk (`%LOCALAPPDATA%\AlecaFrame\lastData.dat`).
//! We never read game memory and never write to AlecaFrame's folder.

pub mod assembly;
pub mod cache;
pub mod itemdb;
pub mod model;
pub mod worldstate;

use serde::Serialize;

use model::Inventory;

/// Everything the inventory tabs need, built in one pass over the cache.
#[derive(Debug, Serialize)]
pub struct GameState {
    pub inventory: Inventory,
    pub assembly: assembly::AssemblyReport,
}

/// Enrich every set with its localized name and icon from the game data
/// that AlecaFrame already keeps on disk (lang.json / basic.json).
pub fn enrich_sets(asm: &mut assembly::AssemblyReport) {
    for s in &mut asm.sets {
        if let Some(m) = itemdb::set_meta_for(&s.stem, s.prime) {
            if s.name_ru.is_none() {
                s.name_ru = m.ru;
            }
            if s.pic.is_none() {
                s.pic = m.pic;
            }
        }
    }
}

/// Load the cache and build the full state. `cache_path` may be None for
/// auto-detection.
pub fn load_state(cache_path: Option<&str>, key_hex: &str, iv_hex: &str) -> Result<GameState, String> {
    let loaded = cache::load(cache_path, key_hex, iv_hex).map_err(|e| e.to_string())?;
    let root_obj = loaded.root.as_object().ok_or("cache root is not a JSON object")?;
    let inventory = Inventory::from_root(&loaded.root).ok_or("cache root is not a JSON object")?;
    let mut asm = assembly::analyze(root_obj);
    enrich_sets(&mut asm);
    Ok(GameState {
        inventory,
        assembly: asm,
    })
}