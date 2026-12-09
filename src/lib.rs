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
                // The DB category is authoritative; paths only as fallback.
                s.weapon_class = itemdb::class_of_unique(&u)
                    .map(|c| match c {
                        itemdb::CatalogClass::Primary => "primary",
                        itemdb::CatalogClass::Secondary => "secondary",
                        itemdb::CatalogClass::Melee => "melee",
                        itemdb::CatalogClass::Warframe => "melee",
                    })
                    .map(str::to_string)
                    .or_else(|| class_from_path(&u));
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
/// Warframes that exist in the game data but can never be assembled: the
/// preorder-only Excalibur Prime, the quest-only Umbra variant, the Helminth
/// "mechanic" pseudo-frame and unreleased internal codenames.
const EXCLUDED_FRAMES: &[&str] = &[
    "Excalibur Prime",
    "Helminth",
    "Bonewidow",
    "Follie",
    "Narin",
    "Temple",
    "Uriel",
    "Sirius & Orion",
];

/// True for weapons that cannot be crafted at all: Kuva/Tenet/Coda drop from
/// bosses, Mk1 weapons are bought, not built.
fn uncraftable_weapon(name: &str) -> bool {
    let n = name.to_lowercase();
    n.contains("kuva ") || n.contains(" tenet ") || n.contains(" coda ")
        || n.starts_with("mk1") || n.ends_with(" Umbra")
}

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
        if e.class == CatalogClass::Warframe && EXCLUDED_FRAMES.contains(&e.name.as_str()) {
            continue;
        }
        if e.class != CatalogClass::Warframe && uncraftable_weapon(&e.name) {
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

        // Slots come from the item's own component list. An entry whose
        // components contain no real physical part (legacy/preorder frames,
        // Equinox's metamorph bits, mechanic pseudo-frames…) is not a
        // buildable set and is skipped entirely.
        let mut parts: Vec<PartSlot> = Vec::new();
        let mut seen: std::collections::HashSet<String> = std::collections::HashSet::new();
        let mut has_physical = false;
        for comp in &e.components {
            let Some(c) = assembly::classify(comp) else { continue };
            let token = match &c.slot {
                Some(tok) => { has_physical = true; tok.clone() }
                None if c.blueprint => "Blueprint".to_string(),
                None => continue,
            };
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
        if !has_physical {
            continue;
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

/// Primary/Secondary/Melee/Archwing from a finished item's game path.
/// Game paths use both singular and plural ("/Rifle/" vs "/LongGuns/").
fn class_from_path(unique: &str) -> Option<String> {
    let l = unique.to_lowercase();
    if l.contains("/melee") || l.contains("/fedgloves") {
        Some("melee".to_string())
    } else if (l.contains("/archgun") || l.contains("/archwing")) && !l.contains("/mechs/") {
        Some("archwing".to_string())
    } else if l.contains("/longgun") || l.contains("/bow") || l.contains("/rifle") || l.contains("/shotgun") || l.contains("/launcher") {
        Some("primary".to_string())
    } else if l.contains("/pistol") || l.contains("/throwingweapon") {
        Some("secondary".to_string())
    } else {
        None
    }
}

/// Finished items often live under internal names (`Cyte09` →
/// `/Lotus/Powersuits/Frumentarius/Frumentarius`), so a set grouped under
/// `Cyte09` never matched the owned `Frumentarius`. Resolve every unowned
/// set through the item DB and mark it owned when the player has it.
pub fn mark_alias_owned(asm: &mut assembly::AssemblyReport, inv: &model::Inventory) {
    let xp_by_type: std::collections::HashMap<&str, Option<u64>> = inv
        .equipment
        .iter()
        .filter_map(|e| e.item.item_type.as_deref().map(|t| (t, e.item.xp)))
        .collect();
    for s in &mut asm.sets {
        if s.owned {
            continue;
        }
        let Some(u) = itemdb::unique_for_stem_pub(&s.stem, s.prime) else { continue };
        if !asm.owned_uniques.contains(&u) {
            continue;
        }
        s.owned = true;
        s.owned_item_type = Some(u.clone());
        s.xp = xp_by_type.get(u.as_str()).copied().flatten();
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
    mark_alias_owned(&mut asm, &inventory);
    Ok(GameState {
        inventory,
        assembly: asm,
    })
}