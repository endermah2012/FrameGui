//! Item metadata (localized names + icon file names) from AlecaFrame's
//! `cachedData` folder.
//!
//! Safety contract: strictly read-only against
//! `%LOCALAPPDATA%\AlecaFrame\cachedData\` — we never write there.
//!
//! Sources (all shipped by AlecaFrame itself, public game data):
//! - `json/lang.json`  — uniqueName → { lang → { name } }, incl. `ru` (100% coverage)
//! - `custom/basic.json` — uniqueName → { name (EN), pic (icon file), wiki }
//! - `json/*.json`     — per-category DBs with `uniqueName`, `name`, `imageName`
//!
//! Icons themselves are fetched by the UI from the public CDN
//! `https://cdn.warframestat.us/img/<pic>`.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

/// Everything the UI needs for one item type.
#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ItemMeta {
    /// English name, e.g. `Frost Prime`.
    pub name: Option<String>,
    /// Russian name, e.g. `Эш Прайм`.
    pub ru: Option<String>,
    /// Icon file name, e.g. `FrostPrime.png`. Resolved against the CDN by the UI.
    pub pic: Option<String>,
}

#[derive(Deserialize)]
struct BasicEntry {
    name: Option<String>,
    pic: Option<String>,
}

#[derive(Deserialize)]
struct BasicFile {
    items: HashMap<String, BasicEntry>,
}

#[derive(Deserialize)]
struct LangEntry {
    name: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct DbEntry {
    unique_name: Option<String>,
    name: Option<String>,
    image_name: Option<String>,
}

/// Per-category DBs worth loading (skip the huge `Relics.json`, which the
/// inventory never references by `uniqueName` we need).
const DB_FILES: &[&str] = &[
    "Warframes.json",
    "Primary.json",
    "Secondary.json",
    "Melee.json",
    "Mods.json",
    "Components.json",
    "Misc.json",
    "Sentinels.json",
    "SentinelWeapons.json",
    "Arcanes.json",
    "Gear.json",
    "Pets.json",
    "Archwing.json",
    "Arch-Gun.json",
    "Arch-Melee.json",
    "Quests.json",
    "Resources.json",
    "Sigils.json",
    "Skins.json",
];

pub struct ItemDb {
    items: HashMap<String, ItemMeta>,
}

/// basic.json occasionally stores a full URL (e.g. a wikia link) instead of a
/// bare file name. Reduce it to the trailing `Name.ext` segment so the CDN
/// (`cdn.warframestat.us/img/<file>`) can resolve it.
fn normalize_pic(pic: &str) -> String {
    if !pic.starts_with("http://") && !pic.starts_with("https://") {
        return pic.to_string();
    }
    let path = pic
        .split(['?', '#'])
        .next()
        .unwrap_or(pic)
        .trim_end_matches('/');
    // wikia URLs end in `/revision/latest` — take the last segment that looks
    // like a file (has an extension).
    path.rsplit('/')
        .find(|s| s.contains('.') && !s.contains(" "))
        .unwrap_or(pic)
        .to_string()
}

impl ItemDb {
    fn empty() -> Self {
        Self { items: HashMap::new() }
    }

    /// Load the metadata DB from an AlecaFrame `cachedData` directory.
    /// Missing files are skipped silently — the DB degrades gracefully.
    pub fn load(cached_data: &Path) -> Self {
        let mut db = Self::empty();
        if !cached_data.is_dir() {
            return db;
        }

        // 1) custom/basic.json — EN name + icon file.
        if let Ok(text) = std::fs::read_to_string(cached_data.join("custom").join("basic.json")) {
            if let Ok(file) = serde_json::from_str::<BasicFile>(&text) {
                for (unique, entry) in file.items {
                    let meta = db.items.entry(unique).or_default();
                    if meta.name.is_none() {
                        meta.name = entry.name;
                    }
                    if meta.pic.is_none() {
                        meta.pic = entry.pic.map(|p| normalize_pic(&p));
                    }
                }
            }
        }

        // 2) json/*.json — per-category name/imageName (fills gaps for mods, parts…).
        for file in DB_FILES {
            let path = cached_data.join("json").join(file);
            let Ok(text) = std::fs::read_to_string(&path) else { continue };
            let Ok(entries) = serde_json::from_str::<Vec<DbEntry>>(&text) else { continue };
            for entry in entries {
                let Some(unique) = entry.unique_name else { continue };
                let meta = db.items.entry(unique).or_default();
                if meta.name.is_none() {
                    meta.name = entry.name;
                }
                if meta.pic.is_none() {
                    meta.pic = entry.image_name.map(|p| normalize_pic(&p));
                }
            }
        }

        // 3) json/lang.json — Russian names (last, so EN/pic above win).
        if let Ok(text) = std::fs::read_to_string(cached_data.join("json").join("lang.json")) {
            if let Ok(map) =
                serde_json::from_str::<HashMap<String, HashMap<String, LangEntry>>>(&text)
            {
                for (unique, langs) in map {
                    if let Some(ru) = langs.get("ru").and_then(|e| e.name.clone()) {
                        db.items.entry(unique).or_default().ru = Some(ru);
                    }
                }
            }
        }

        db
    }

    /// Look up one item type, with a `…Blueprint` → `…` fallback (some DBs
    /// only know the component, e.g. `AshHelmetComponent` vs `AshHelmetBlueprint`).
    pub fn get(&self, item_type: &str) -> Option<&ItemMeta> {
        if let Some(m) = self.items.get(item_type) {
            return Some(m);
        }
        if let Some(stripped) = item_type.strip_suffix("Blueprint") {
            if stripped.len() > "Blueprint".len() {
                if let Some(m) = self.items.get(stripped) {
                    return Some(m);
                }
                // Some DBs name components `…Component` instead.
                let with_component = format!("{stripped}Component");
                if let Some(m) = self.items.get(with_component.as_str()) {
                    return Some(m);
                }
            }
        }
        None
    }
}

/// The process-wide DB, built once from the default AlecaFrame directory.
static DB: OnceLock<ItemDb> = OnceLock::new();

fn default_cached_data() -> Option<PathBuf> {
    let base = std::env::var_os("LOCALAPPDATA")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from)?;
    let dir = base.join("AlecaFrame").join("cachedData");
    dir.is_dir().then_some(dir)
}

fn shared_db() -> &'static ItemDb {
    DB.get_or_init(|| match default_cached_data() {
        Some(dir) => ItemDb::load(&dir),
        None => ItemDb::empty(),
    })
}

/// Batch lookup used by the GUI: item types → metadata (only found ones).
pub fn meta_for(types: &[String]) -> HashMap<String, ItemMeta> {
    let db = shared_db();
    types
        .iter()
        .filter_map(|t| db.get(t).map(|m| (t.clone(), m.clone())))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_url_pics_to_file_names() {
        let url = "https://static.wikia.nocookie.net/warframe/images/5/58/HeatedChargeMod.png/revision/latest?cb=2022";
        assert_eq!(normalize_pic(url), "HeatedChargeMod.png");
        assert_eq!(normalize_pic("FrostPrime.png"), "FrostPrime.png");
    }

    #[test]
    fn loads_from_real_cached_data_if_present() {
        // Runs only where AlecaFrame is installed; otherwise silently passes.
        let Some(dir) = default_cached_data() else { return };
        let db = ItemDb::load(&dir);
        if db.items.is_empty() {
            return; // folder exists but unreadable — not a failure for CI.
        }
        // lang.json guarantees Russian names for most entries.
        assert!(db.items.values().any(|m| m.ru.is_some()));
        // basic.json guarantees at least some icons.
        assert!(db.items.values().any(|m| m.pic.is_some()));
    }
}