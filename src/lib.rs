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
        // Part paths (`/WeaponParts/…`) carry no class info — fall back to
        // the finished item's game path from the item DB.
        if s.kind == assembly::SetKind::Weapon && s.weapon_class.is_none() {
            if let Some(u) = itemdb::unique_for_stem_pub(&s.stem, s.prime) {
                s.weapon_class = class_from_path(&u);
            }
        }
    }
    for o in &mut asm.others {
        // Blueprints often carry no localization of their own — fall back to
        // the finished/consumable twin (`Bronze Spectre` → «Туманный спектр»).
        let m = itemdb::meta_by_unique(&o.item_type)
            .or_else(|| itemdb::meta_for_display_name(&o.name));
        if let Some(m) = m {
            if o.name_ru.is_none() {
                o.name_ru = m.ru;
            }
            if o.pic.is_none() {
                o.pic = m.pic;
            }
        }
    }
}

/// Add every Warframe and weapon from the local item catalog that the player
/// does **not** own yet, as fully-missing sets — the assembly tab doubles as
/// a "collect everything" wishlist. Existing sets (grouped from owned
/// blueprints/parts) and owned finished items are skipped.
pub fn add_missing_sets(asm: &mut assembly::AssemblyReport) {
    use assembly::{PartSlot, PartState, SetKind};
    use itemdb::CatalogClass;

    // Normalized keys already covered: set stems (+prime) and owned uniques.
    let mut covered: std::collections::HashSet<String> = std::collections::HashSet::new();
    for s in &asm.sets {
        let base = s.stem.replace("Prime", "");
        covered.insert(norm_key(&format!("{}{}", base, if s.prime { "Prime" } else { "" }))); 
    }
    for u in &asm.owned_uniques {
        covered.insert(norm_key(u));
        if let Some(last) = u.rsplit('/').next() {
            covered.insert(norm_key(last));
        }
    }

    let mut added_names: std::collections::HashSet<String> = std::collections::HashSet::new();
    for e in itemdb::catalog() {
        let prime = e.name.to_lowercase().contains("prime");
        let key = norm_key(&e.name);
        if key.is_empty() || !added_names.insert(key.clone()) || covered.contains(&key) {
            continue;
        }
        // Skip when an existing set already resolves to this exact item.
        let stem = e.name.trim_end_matches(" Prime").to_string();
        if let Some(u) = itemdb::unique_for_stem_pub(&stem, prime) {
            if asm.owned_uniques.contains(&u) || asm.sets.iter().any(|s| s.owned_item_type.as_deref() == Some(u.as_str())) {
                continue;
            }
        }

        let kind = match e.class {
            CatalogClass::Warframe => SetKind::Warframe,
            _ => SetKind::Weapon,
        };
        let weapon_class = match e.class {
            CatalogClass::Warframe => None,
            CatalogClass::Primary => Some("primary".to_string()),
            CatalogClass::Secondary => Some("secondary".to_string()),
            CatalogClass::Melee => Some("melee".to_string()),
        };

        // Slots from the item's own component list; fall back to the canonical
        // slot template for that kind of item.
        let mut parts: Vec<PartSlot> = Vec::new();
        let mut seen: std::collections::HashSet<String> = std::collections::HashSet::new();
        for comp in &e.components {
            let Some(c) = assembly::classify(comp) else { continue };
            let token = c.slot.clone().unwrap_or_else(|| "Blueprint".to_string());
            if !seen.insert(token.clone()) {
                continue;
            }
            parts.push(PartSlot {
                token,
                state: PartState::Missing,
                count: 0,
                item_type: Some(comp.clone()),
            });
        }
        if parts.is_empty() {
            let slots: &[&str] = match kind {
                SetKind::Warframe => assembly::WARFRAME_SLOTS,
                SetKind::Weapon if weapon_class.as_deref() == Some("melee") => assembly::MELEE_SLOTS,
                _ => {
                    if matches!(kind, SetKind::Weapon) {
                        assembly::GUN_SLOTS
                    } else {
                        &[]
                    }
                }
            };
            parts = slots.iter().map(|t| PartSlot {
                token: (*t).to_string(),
                state: PartState::Missing,
                count: 0,
                item_type: None,
            }).collect();
        }

        asm.sets.push(assembly::AssemblySet {
            kind,
            name: e.name.clone(),
            stem,
            prime,
            owned: false,
            owned_item_type: None,
            xp: None,
            name_ru: None,
            pic: None,
            can_build: false,
            weapon_class,
            parts,
        });
    }
}

/// Primary/Secondary/Melee from a finished item's game path.
fn class_from_path(unique: &str) -> Option<String> {
    let l = unique.to_lowercase();
    if l.contains("/melee/") || l.contains("/fedgloves/") {
        Some("melee".to_string())
    } else if l.contains("/longguns/") || l.contains("/bows/") || l.contains("/rifles/") || l.contains("/shotguns/") {
        Some("primary".to_string())
    } else if l.contains("/pistols/") || l.contains("/throwingweapons/") {
        Some("secondary".to_string())
    } else {
        None
    }
}

fn norm_key(s: &str) -> String {
    s.chars().filter(|c| c.is_ascii_alphanumeric()).collect::<String>().to_lowercase()
}

/// Attach Russian names + icons to Baro Ki'Teer's inventory entries so the
/// timers tab can show them localized.
pub fn enrich_worldstate(mut ws: serde_json::Value) -> serde_json::Value {
    if let Some(inv) = ws
        .get_mut("voidTrader")
        .and_then(|vt| vt.get_mut("inventory"))
        .and_then(|v| v.as_array_mut())
    {
        for entry in inv.iter_mut() {
            let Some(name) = entry.get("item").and_then(|v| v.as_str()).map(|s| s.to_string()) else { continue };
            if let Some(m) = itemdb::meta_for_display_name(&name) {
                if let Some(obj) = entry.as_object_mut() {
                    if let Some(ru) = m.ru {
                        obj.insert("nameRu".into(), serde_json::Value::String(ru));
                    }
                    if let Some(pic) = m.pic {
                        obj.insert("pic".into(), serde_json::Value::String(pic));
                    }
                }
            }
        }
    }
    ws
}

/// Load the cache and build the full state. `cache_path` may be None for
/// auto-detection.
pub fn load_state(cache_path: Option<&str>, key_hex: &str, iv_hex: &str) -> Result<GameState, String> {
    let loaded = cache::load(cache_path, key_hex, iv_hex).map_err(|e| e.to_string())?;
    let root_obj = loaded.root.as_object().ok_or("cache root is not a JSON object")?;
    let inventory = Inventory::from_root(&loaded.root).ok_or("cache root is not a JSON object")?;
    let mut asm = assembly::analyze(root_obj);
    add_missing_sets(&mut asm);
    enrich_sets(&mut asm);
    Ok(GameState {
        inventory,
        assembly: asm,
    })
}