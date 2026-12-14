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
//! `https://raw.githubusercontent.com/wfcd/warframe-items/master/data/img/<pic>`.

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
    #[serde(default)]
    components: Option<Vec<DbComp>>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct DbComp {
    unique_name: Option<String>,
    item_count: Option<i64>,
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

/// Last segments that mark a *part* or blueprint rather than a finished item.
/// Used to keep the set-name index clean.
const PART_SEGMENTS: &[&str] = &[
    "blueprint", "component", "barrel", "receiver", "stock", "blade", "handle",
    "link", "hilt", "guard", "stars", "grip", "limb", "string", "disc", "engine",
    "cerebrum", "beacon", "gauntlet", "glove", "rivet", "carapace", "neuroptics",
    "chassis", "systems", "upperlimb", "lowerlimb", "weapon", "horn", "tail",
];

/// Manual overrides for sets whose grouped stem is an internal placeholder
/// that matches no display name in any DB (key = normalized stem+prime).
/// Each maps to the finished item's uniqueName.
const SET_OVERRIDES: &[(&str, &str)] = &[
    ("1hshotgunprime", "/Lotus/Weapons/Tenno/Pistols/AllNew1hSG/AllNew1hSG"), // Euphona Prime
    ("crpgunblade", "/Lotus/Weapons/Corpus/Melee/Gunblade/CrpGunBlade/CrpGunbladeWeapon"), // Stropha
    ("inftransformclawsweapon", "/Lotus/Weapons/Infested/Melee/InfTransformClaw/InfTransformClawsWeapon"), // Keratinos
    ("daxduviriasymmetricallongbow", "/Lotus/Weapons/Tenno/Bows/DaxDuviriAsymetricalBow/DaxDuviriAsymmetricalLongBowPlayerWeapon"), // Cinta
    ("lidaggerprime", "/Lotus/Weapons/Tenno/ThrowingWeapons/PrimeLiDagger/PrimeLiDagger"), // Spira Prime
    ("lightninggunprime", "/Lotus/Weapons/Tenno/LongGuns/PrimeLightningGun/PrimeLightningGun"), // Vadarya Prime
    ("carriersentinelprime", "/Lotus/Types/Sentinels/SentinelPowersuits/PrimeCarrierPowerSuit"), // Carrier Prime
    ("nautilussentinelprime", "/Lotus/Types/Sentinels/SentinelPowersuits/NautilusPrimeSentinelPowerSuit"), // Nautilus Prime
];

/// Which display category a catalogued finished item belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CatalogClass {
    Warframe,
    Primary,
    Secondary,
    Melee,
    /// Archwing jetpack frames.
    Archwing,
    /// Archwing ranged weapons.
    ArchGun,
    /// Archwing melee weapons.
    ArchMelee,
    /// Sentinel power suits (companions).
    Sentinel,
    /// Pet power suits and their modular gear (moa, hounds, mutagens…).
    Pet,
    /// Modular kitgun components (handles / barrels / clips) — they live in
    /// the Misc DB with real crafting recipes.
    KitgunPart,
    AmpPart,
}

/// One finished Warframe / weapon from the per-category DBs — used to show
/// items the player does *not* own yet ("wishlist" reminders on the
/// assembly tab).
#[derive(Debug, Clone)]
pub struct CatalogEntry {
    pub unique_name: String,
    /// English display name, e.g. `Akarius Prime`.
    pub name: String,
    pub class: CatalogClass,
    /// Blueprint/part/resource components (uniqueName + amount).
    pub components: Vec<(String, i64)>,
}

pub struct ItemDb {
    items: HashMap<String, ItemMeta>,
    catalog: Vec<CatalogEntry>,
    /// Authoritative weapon class (from the Primary/Secondary/Melee DBs) —
    /// internal game paths often carry no class info at all.
    class_by_unique: HashMap<String, CatalogClass>,
    /// Lowercased last path segment of *finished* items (no part suffixes)
    /// → their uniqueName. Lets the UI resolve a set's Russian name and icon
    /// from the stem it grouped parts under, e.g. `AHBoltace` → «Телос Болтэс».
    stem_index: HashMap<String, String>,
    /// Blueprint/component stems → the finished item they belong to
    /// (alnum-only lowercased key). Covers frames whose game paths use
    /// internal names: `WolfFrameBlueprint` → Voruna, `Frumentarius…` → Cyte-09.
    alias_index: HashMap<String, String>,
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
        Self {
            items: HashMap::new(),
            catalog: Vec::new(),
            class_by_unique: HashMap::new(),
            stem_index: HashMap::new(),
            alias_index: HashMap::new(),
        }
    }

    /// Build the finished-item stem index from whatever was loaded. Two keys
    /// per item: the last path segment (`Ninja`) and the lowercased display
    /// name (`ash`) — warframes are stored under alias paths, so the stem the
    /// assembly uses (`AshBlueprint` → `Ash`) only matches the display name.
    fn build_stem_index(&mut self) {
        let mut best: HashMap<String, (i8, String)> = HashMap::new();
        for (unique, m) in &self.items {
            if unique.contains("/WeaponParts/") || unique.contains("/Recipes/") {
                continue;
            }
            // Skins reuse finished-item stems (TextureOverrides/Frost would
            // shadow the Frost warframe) — never index them.
            if unique.contains("/Skins/") {
                continue;
            }
            // Prefer entries that actually have a Russian name and an icon,
            // and real frames/weapons over everything else.
            let score = i8::from(m.ru.is_some())
                + 2 * i8::from(m.pic.is_some())
                + 4 * i8::from(
                    unique.starts_with("/Lotus/Powersuits/")
                        || unique.starts_with("/Lotus/Weapons/"),
                );
            let mut keys: Vec<String> = Vec::new();
            if let Some(last) = unique.rsplit('/').next() {
                if !PART_SEGMENTS.iter().any(|s| last.to_lowercase().ends_with(s)) {
                    keys.push(last.to_lowercase());
                }
            }
            if let Some(name) = &m.name {
                // Query stems are camelCase without spaces, so index the
                // alnum-only normalized display name too ("Ack & Brunt" →
                // "ackbrunt", "Akarius Prime" → "akariusprime").
                keys.push(norm_key(name));
            }
            for lower in keys {
                match best.get(&lower) {
                    Some((prev, _)) if *prev >= score => {}
                    _ => {
                        best.insert(lower, (score, unique.clone()));
                    }
                }
            }
        }
        self.stem_index = best.into_iter().map(|(k, (_, v))| (k, v)).collect();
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
        //    Also index component blueprint stems as aliases of the finished
        //    item, so `WolfFrame` resolves to Voruna's meta.
        let mut aliases: HashMap<String, String> = HashMap::new();
        let mut catalog: Vec<CatalogEntry> = Vec::new();
        let mut class_by_unique: HashMap<String, CatalogClass> = HashMap::new();
        let mut seen_catalog: std::collections::HashSet<String> = std::collections::HashSet::new();
        for &file in DB_FILES {
            let class = match file {
                "Warframes.json" => Some(CatalogClass::Warframe),
                "Primary.json" => Some(CatalogClass::Primary),
                "Secondary.json" => Some(CatalogClass::Secondary),
                "Melee.json" => Some(CatalogClass::Melee),
                "Archwing.json" => Some(CatalogClass::Archwing),
                "Arch-Gun.json" => Some(CatalogClass::ArchGun),
                "Arch-Melee.json" => Some(CatalogClass::ArchMelee),
                "Sentinels.json" => Some(CatalogClass::Sentinel),
                "Pets.json" => Some(CatalogClass::Pet),
                "Misc.json" => Some(CatalogClass::KitgunPart),
                _ => None,
            };
            let path = cached_data.join("json").join(file);
            let Ok(text) = std::fs::read_to_string(&path) else { continue };
            let Ok(entries) = serde_json::from_str::<Vec<DbEntry>>(&text) else { continue };
            for entry in entries {
                let Some(unique) = entry.unique_name else { continue };
                // Catalysts are consumable upgrades, not collectible gear.
                if unique.contains("Catalyst") {
                    continue;
                }
                // Amp components also live in Misc.json; give them their own
                // class so the Amp section can group prisms/scaffolds/braces.
                let class = if class == Some(CatalogClass::KitgunPart)
                    && unique.contains("/OperatorAmplifiers/")
                {
                    Some(CatalogClass::AmpPart)
                } else {
                    class
                };
                if let Some(c) = class {
                    if c != CatalogClass::Warframe {
                        class_by_unique.insert(unique.clone(), c);
                    }
                }
                let meta = db.items.entry(unique.clone()).or_default();
                if meta.name.is_none() {
                    meta.name = entry.name.clone();
                }
                if meta.pic.is_none() {
                    meta.pic = entry.image_name.map(|p| normalize_pic(&p));
                }
                if let Some(class) = class {
                    let name = entry.name.clone().unwrap_or_default();
                    // Only real, named items with a game path — never parts.
                    let ok_path = unique.starts_with("/Lotus/")
                        && ((class == CatalogClass::Warframe
                            || class == CatalogClass::Archwing)
                            // Only the modular kitgun gear (Infested + Corpus
                            // Solaris United sets), never the rest of the Misc
                            // DB (consumables, spectres, amp parts…).
                            || (class == CatalogClass::KitgunPart
                                && (unique.contains("/InfKitGun/")
                                    || unique.contains("/SUModular")))
                            || (class == CatalogClass::AmpPart
                                && unique.contains("/OperatorAmplifiers/"))
                            // Real weapons; kitgun-class Misc entries are
                            // handled by the clause above, not this one.
                            || (class != CatalogClass::KitgunPart
                                && unique.starts_with("/Lotus/Weapons/"))
                            // Companions: finished power suits, plus the
                            // modular pet gear that is actually crafted.
                            || (class == CatalogClass::Sentinel
                                && unique.ends_with("PowerSuit"))
                            || (class == CatalogClass::Pet
                                && (unique.ends_with("PowerSuit")
                                    || unique.to_lowercase().contains("petparts"))));
                    // PvP-only variants duplicate a real part name with no
                    // components — skip them so the real entry wins.
                    let ok_path = ok_path && !unique.contains("PvPVariant");
                    if ok_path && !name.is_empty() && seen_catalog.insert(unique.clone()) {
                        let components = entry
                            .components
                            .iter()
                            .flatten()
                            .filter_map(|c| {
                                c.unique_name.clone().map(|u| (u, c.item_count.unwrap_or(1)))
                            })
                            .collect();
                        catalog.push(CatalogEntry { unique_name: unique.clone(), name, class, components });
                    }
                }
                for comp in entry.components.iter().flatten().filter_map(|c| c.unique_name.as_deref()) {
                    let Some(last) = comp.rsplit('/').next() else { continue };
                    let stem = last
                        .strip_suffix("Blueprint")
                        .or_else(|| last.strip_suffix("Component"))
                        .filter(|s| !s.is_empty());
                    let Some(stem) = stem else { continue };
                    let key: String = stem
                        .chars()
                        .filter(|c| c.is_ascii_alphanumeric())
                        .collect::<String>()
                        .to_lowercase();
                    if key.len() >= 3 {
                        aliases.entry(key).or_insert_with(|| unique.clone());
                    }
                }
            }
        }
        db.alias_index = aliases;
        catalog.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
        db.catalog = catalog;
        db.class_by_unique = class_by_unique;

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

        db.build_stem_index();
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

/// Normalise a stem or display name into an index key: ASCII-alphanumeric,
/// lowercase (`"Li Dagger Prime"` → `"lidaggerprime"`).
fn norm_key(s: &str) -> String {
    s.chars().filter(|c| c.is_ascii_alphanumeric()).collect::<String>().to_lowercase()
}

/// Resolve a stem (+prime flag) to the finished item's uniqueName.
fn unique_for_stem<'a>(db: &'a ItemDb, stem: &str, prime: bool) -> Option<&'a str> {
    let base = if prime { format!("{stem}Prime") } else { stem.to_string() };
    let key = norm_key(&base);
    SET_OVERRIDES
        .iter()
        .find(|(k, _)| *k == key)
        .map(|(_, u)| *u)
        .or_else(|| db.stem_index.get(&key).map(String::as_str))
        .or_else(|| db.alias_index.get(&key).map(String::as_str))
}

/// Resolve the metadata of a *finished set item* (warframe/weapon/companion)
/// from its grouped stem, e.g. `("Frost", true)` → Frost Prime's meta with
/// Russian name and icon. Returns None when the item is unknown.
pub fn set_meta_for(stem: &str, prime: bool) -> Option<ItemMeta> {
    let db = shared_db();
    let unique = unique_for_stem(db, stem, prime)?;
    db.items.get(unique).cloned()
}

/// Metadata of a finished item by its exact game path.
pub fn meta_by_unique(unique: &str) -> Option<ItemMeta> {
    shared_db().items.get(unique).cloned()
}

/// Authoritative weapon class from the Primary/Secondary/Melee DBs, when the
/// item is listed there.
pub fn class_of_unique(unique: &str) -> Option<CatalogClass> {
    shared_db().class_by_unique.get(unique).copied()
}

/// The finished-item catalog (all Warframes + Primary/Secondary/Melee weapons
/// from the per-category DBs), for "not owned yet" reminders.
pub fn catalog() -> &'static [CatalogEntry] {
    &shared_db().catalog
}

/// Resolve the uniqueName behind a set stem, if known (used to dedupe the
/// catalog against sets that were grouped from blueprints).
pub fn unique_for_stem_pub(stem: &str, prime: bool) -> Option<String> {
    unique_for_stem(shared_db(), stem, prime).map(|s| s.to_string())
}

/// Metadata lookup for a *display* name such as a Baro inventory entry
/// (`"Spira Prime Blueprint"`). Strips blueprint/component suffixes, then
/// goes through the stem and alias indexes.
pub fn meta_for_display_name(name: &str) -> Option<ItemMeta> {
    let db = shared_db();
    let base = name
        .trim()
        .strip_suffix("Blueprint")
        .or_else(|| name.trim().strip_suffix("Component"))
        .unwrap_or(name.trim());
    let key = norm_key(base);
    let unique = db
        .stem_index
        .get(&key)
        .or_else(|| db.alias_index.get(&key))
        .map(String::as_str)?;
    db.items.get(unique).cloned()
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
    fn resolves_set_meta_from_stem_if_present() {
        let Some(dir) = default_cached_data() else { return };
        let db = ItemDb::load(&dir);
        if db.items.is_empty() {
            return;
        }
        if let Some(m) = db.stem_index.get("frostprime") {
            assert!(m.contains("Frost"));
            let meta = db.items.get(m).unwrap();
            assert!(meta.ru.is_some(), "Frost Prime should have a Russian name");
        }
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