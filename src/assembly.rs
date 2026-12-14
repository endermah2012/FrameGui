//! "Assemblable" analysis: Warframes/weapons/sentinels built from parts.
//!
//! Pure functions over the decrypted cache root — no I/O.
//!
//! Model: every known set exposes a fixed list of *slots* (Blueprint + the
//! physical parts of that kind of item). Each slot has one of three states:
//!   * `Missing`   — the user has neither the part nor its blueprint;
//!   * `Blueprint` — the part's blueprint is owned, the part is not built;
//!   * `Owned`     — the built part is in `MiscItems`.
//! A set is `owned` when the finished item sits in the equipment arrays, and
//! `can_build` when every slot is `Owned` but the item itself is not owned.
//!
//! Data sources (from the WorldState dump):
//!   * blueprints — `Recipes` array (`/Recipes/…Blueprint`);
//!   * built parts / components — `MiscItems` (`/WeaponParts/`,
//!     `/WarframeRecipes/`);
//!   * finished items — any equipment array entry that carries an `ItemId`.

use serde::Serialize;

/// Physical part tokens, longest first so `UpperLimb` wins over `Limb`.
/// `Blueprint` and `Component` are suffixes handled separately.
const PART_TOKENS: &[&str] = &[
    "UpperLimb", "LowerLimb", "WeaponGlove", "LeftGauntlet", "RightGauntlet", "Receiver",
    "Barrel", "Stock", "Blade", "Handle", "Link", "Guard", "Hilt", "Stars", "Grip", "Limb",
    "String", "Disc", "Engine", "Cerebrum", "Systems", "Chassis", "Helmet", "Beacon",
    "Gauntlet", "Glove", "Rivet", "Carapace", "Neuroptics", "Head", "Wings", "Core",
];

/// Tokens that mean a melee-style weapon (vs. a gun).
const MELEE_TOKENS: &[&str] = &["Blade", "Handle", "Grip", "Hilt", "Stars", "Guard"];

/// Recipe directories that actually build a Warframe / weapon / sentinel set.
/// Everything else under `/Recipes/` is noise for this tab: Spectres
/// (`/Components/`), Deimos/Eidolon gems and ores, Kubrow trait prints,
/// ability overrides, pet/boat parts, Solaris relics, clan tech, keys…
const SET_DIRS: &[&str] = &[
    "/Recipes/Weapons/",
    "/Recipes/WarframeRecipes/",
    "/Recipes/ArchwingRecipes/",
    "/Recipes/SentinelRecipes/",
    // Necramech parts, landing-craft (ship) parts and operator armour are
    // craftable equipment too — they belong on the assembly tab.
    "/Recipes/DeimosRecipes/Mechs/",
    "/Recipes/LandingCraftRecipes/",
    "/Recipes/OperatorArmour/",
];

/// Internal placeholder stems that are not real, obtainable items
/// (unreleased Warframes / quest trinkets found in the game files).
const JUNK_STEMS: &[&str] = &[
    "anima",
    "animus",
    "hunhowtrinket",
    // Unreleased internal codenames found in the game files — the player can
    // own their blueprints from data dumps, but they are not real frames yet.
    "narin",
    "uriel",
    "temple",
    "follie",
    "bonewidow",
    // Sentinel weapons — not tracked at all (they level with the companion).
    "gremlin",
    "dethcube",
];

/// Which group a set belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum SetKind {
    Warframe,
    Weapon,
    Sentinel,
    Archwing,
    Robot,
    /// Modular melee (Zaw) components and combos.
    Zaw,
    /// Modular kitgun components.
    Kitgun,
    /// Pet power suits and their modular gear (moa / hound parts, mutagens…).
    Pet,
    /// Operator amps (Sirocco & co.) — operator gear, not primary weapons.
    Amp,
    Other,
}

/// A crafted thing that is *not* a Warframe/weapon/sentinel set: Spectre
/// blueprints, Deimos/Eidolon materials, Kubrow trait prints, ability
/// overrides… Shown on their own tab so they don't pollute the sets.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OtherItem {
    /// Display name in game spelling, e.g. `Spectre Blueprint`.
    pub name: String,
    /// Russian name from the game's localization, when known.
    pub name_ru: Option<String>,
    /// Icon file name, when known.
    pub pic: Option<String>,
    /// Full game ItemType of the entry.
    pub item_type: String,
    /// Owned copy count (blueprints count as 1).
    pub count: i64,
    /// For ability overrides: the warframe the substitution belongs to
    /// (localized), so the Helminth list says where each power comes from.
    pub source: Option<String>,
}

/// State of one slot of a set.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum PartState {
    /// Neither the part nor its blueprint is owned.
    Missing,
    /// The blueprint is owned, the part is not built yet.
    Blueprint,
    /// The built part is owned.
    Owned,
}

/// One slot of a set, e.g. the Barrel of a gun or the Chassis of a Warframe.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PartSlot {
    /// Canonical token, e.g. `Barrel`, `Neuroptics`, `Blueprint`.
    /// The UI translates it to a localized label.
    pub token: String,
    pub state: PartState,
    /// Owned copy count (0 when the slot is not `Owned`).
    pub count: i64,
    /// How many copies the recipe asks for — dual wield sets need two of the
    /// same part (e.g. two handles for Dual Kamas). Default 1.
    pub need: i64,
    /// Real game `ItemType` behind this slot, when known — lets the UI show
    /// localized names and icons for the concrete part.
    pub item_type: Option<String>,
}

/// A Warframe / weapon / companion that can be assembled from parts.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AssemblySet {
    pub kind: SetKind,
    /// Display name in game spelling, e.g. `Akarius Prime`.
    pub name: String,
    /// Raw camelCase stem (`AkariusPrime`) — the UI uses it to resolve the
    /// localized name and icon of the finished set item.
    pub stem: String,
    pub prime: bool,
    /// The finished item is in the player's inventory.
    pub owned: bool,
    /// `ItemType` of the owned finished item (weapon/warframe type), when owned.
    /// Lets the UI show its rank / mastery instead of a generic name.
    pub owned_item_type: Option<String>,
    /// Stored XP of the owned finished item, when known.
    pub xp: Option<u64>,
    /// Russian display name from the game's own localization, when known.
    pub name_ru: Option<String>,
    /// Icon file name (e.g. `AkariusPrime.png`) for the finished set item.
    pub pic: Option<String>,
    /// Every slot is owned but the finished item is not (ready to build).
    pub can_build: bool,
    /// Weapon class for the UI's Primary/Secondary/Melee sections —
    /// `"primary"` / `"secondary"` / `"melee"`; None for non-weapons and
    /// weapons whose class can't be determined from paths.
    pub weapon_class: Option<String>,
    /// False for things that cannot be built at all (boss drops, shop-only,
    /// quest rewards…) — the UI marks them «Не крафтится».
    pub craftable: bool,
    /// Raw materials the build consumes (blueprint + resources recipes).
    pub resources: Vec<ResourceReq>,
    /// Mastery XP of an item the player mastered in the past but no longer
    /// owns (from XPInfo) — lets the UI highlight historical progress.
    pub mastered_xp: Option<u64>,
    /// Installed Forma count of the owned finished item, when known.
    pub formas: Option<u32>,
    /// All slots of this set, in canonical order.
    pub parts: Vec<PartSlot>,
}

/// Full analysis result.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AssemblyReport {
    pub sets: Vec<AssemblySet>,
    /// Crafted non-set items the player owns (Spectres, gems, prints, …).
    pub others: Vec<OtherItem>,
    /// UniqueNames of finished items the player owns — used to dedupe the
    /// "not owned yet" catalog against real inventory. Not serialized.
    #[serde(skip)]
    pub owned_uniques: std::collections::HashSet<String>,
}

/// Guess the weapon class (primary/secondary/melee) from any number of game
/// item-type paths and physical part tokens.
fn weapon_class<'a>(paths: impl Iterator<Item = &'a str>, tokens: &[String]) -> Option<String> {
    let melee_tok = tokens.iter().any(|t| MELEE_TOKENS.contains(&t.as_str()));
    let mut cls: Option<&'static str> = None;
    for p in paths {
        let l = p.to_lowercase();
        // Game paths use both singular and plural ("/Rifle/", "/LongGuns/").
        if l.contains("/melee") || l.contains("/fedgloves") {
            cls = Some("melee");
            break;
        }
        // Arch-guns and archwing jetpacks are different things — keep them
        // apart so the UI can split them into their own sections.
        if l.contains("/archgun") && !l.contains("/mechs/") {
            cls.get_or_insert("archgun");
        }
        if l.contains("/archwing") && !l.contains("/mechs/") {
            cls.get_or_insert("archwing");
        }
        if l.contains("/longgun") || l.contains("/bow") || l.contains("/rifle") || l.contains("/shotgun") || l.contains("/launcher") {
            cls.get_or_insert("primary");
        }
        if l.contains("/pistol") || l.contains("/throwingweapon") {
            cls.get_or_insert("secondary");
        }
    }
    cls.map(|s| s.to_string()).or_else(|| {
        if melee_tok { Some("melee".to_string()) } else { None }
    })
}

pub struct Classified {
    /// Base name with its original casing, e.g. `Akarius`.
    pub stem: String,
    pub prime: bool,
    /// Physical part token, e.g. `Barrel` (None for the main blueprint).
    pub slot: Option<String>,
    /// True when this entry is a blueprint.
    pub blueprint: bool,
}

/// Sentinel-weapon parts (Cerebrum / weapon Systems under `/WeaponParts/`)
/// are not tracked at all: they level with their companion by design.

/// Turn a game item type into a `Classified`, or None if the type is not a
/// recognizable part / blueprint.
pub fn classify(item_type: &str) -> Option<Classified> {
    let is_part = item_type.contains("/WeaponParts/")
        || item_type.contains("/WarframeRecipes/")
        || item_type.contains("/ArchwingRecipes/")
        || item_type.contains("/DeimosRecipes/Mechs/")
        || item_type.contains("/LandingCraftRecipes/");
    // A blueprint counts only when it lives in a set-building directory, or
    // directly under `/Recipes/` (standalone weapon blueprints such as
    // `Recipes/CronusBlueprint`).
    let in_set_dir = SET_DIRS.iter().any(|d| item_type.contains(d));
    let standalone = item_type.starts_with("/Lotus/Types/Recipes/")
        && !item_type["/Lotus/Types/Recipes/".len()..].contains('/')
        && item_type.ends_with("Blueprint");
    let is_blueprint = item_type.contains("/Recipes/")
        && item_type.ends_with("Blueprint")
        && (in_set_dir || standalone);
    if !is_part && !is_blueprint {
        return None;
    }

    let base_seg = item_type.rsplit('/').next()?;

    let prime = base_seg.contains("Prime");
    let mut stem = base_seg.replace("Prime", "");

    let mut blueprint = false;
    if stem.ends_with("Blueprint") && stem.len() > "Blueprint".len() {
        stem.truncate(stem.len() - "Blueprint".len());
        blueprint = true;
    }
    // `…Component` marks a crafted component, not a distinct part.
    if stem.ends_with("Component") && stem.len() > "Component".len() {
        stem.truncate(stem.len() - "Component".len());
    }

    // Strip up to two trailing physical tokens; the innermost is the slot.
    let mut removed: Vec<&str> = Vec::new();
    while removed.len() < 2 {
        let mut hit = false;
        for tok in PART_TOKENS {
            if stem.ends_with(tok) && stem.len() > tok.len() {
                removed.push(tok);
                stem.truncate(stem.len() - tok.len());
                hit = true;
                break;
            }
        }
        if !hit {
            break;
        }
    }
    if stem.is_empty() {
        return None;
    }

    // Crafted components without a physical token (Equinox's day/night forms,
    // …) are still real slots of the set — keep them under their own token.
    let slot = match removed.last() {
        Some(tok) => Some(tok.to_string()),
        None if is_part && !blueprint => Some(base_seg.to_string()),
        None => None,
    };

    Some(Classified {
        stem,
        prime,
        slot,
        blueprint,
    })
}

/// Split a camelCase base into display words, e.g. `TeleoBolation` -> `Teleo Bolation`.
fn pretty_name(stem: &str, prime: bool) -> String {
    let mut out = String::new();
    let mut prev_lower = false;
    for ch in stem.chars() {
        if ch.is_uppercase() && prev_lower {
            out.push(' ');
        }
        out.push(ch);
        prev_lower = ch.is_lowercase();
    }
    if prime {
        out.push_str(" Prime");
    }
    out
}

/// Classify a kind from the item type path.
/// Sentinel suit parts (Carapace/Cerebrum/Systems) live under
/// `/WeaponParts/` — they belong to the sentinel set, never to weapons.
fn is_sentinel_suit_part(item_type: &str) -> bool {
    if !item_type.contains("/WeaponParts/") {
        return false;
    }
    let seg = item_type.rsplit('/').next().unwrap_or("");
    seg.ends_with("Cerebrum") || seg.ends_with("Carapace") || seg.ends_with("Systems")
}

pub fn kind_of(item_type: &str) -> SetKind {
    if item_type.contains("/WarframeRecipes/") {
        SetKind::Warframe
    } else if item_type.to_lowercase().contains("sentinel") || is_sentinel_suit_part(item_type) {
        SetKind::Sentinel
    } else {
        let l = item_type.to_lowercase();
        if l.contains("/modularmelee01/") {
            SetKind::Zaw
        } else if l.contains("/infkitgun/") {
            SetKind::Kitgun
        } else if l.contains("/mechs/") || l.contains("necromech") {
            SetKind::Robot
        } else if l.contains("/landingcraftrecipes/") || l.contains("/operatorarmour/") {
            // Ship parts and operator armour: craftable, but not weapons.
            SetKind::Other
        } else if l.contains("/operatoramplifiers/") || l.contains("/operatoramps/") {
            // Operator amps: prism/scaffold/brace gear, not weapons.
            SetKind::Amp
        } else if l.contains("/archwingrecipes/") || l.contains("/powersuits/archwing/") {
            // Archwing *frames* (jetpacks) and their recipes.
            SetKind::Archwing
        } else if l.contains("/weapons/tenno/archwing/") {
            // Arch-guns and arch-melee are weapons.
            SetKind::Weapon
        } else if l.contains("archwing") && !l.contains("gun") {
            SetKind::Archwing
        } else {
            SetKind::Weapon
        }
    }
}

/// One resource requirement of a blueprint+resources craft (post-2020
/// weapon frames are built from raw materials, not weapon parts).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ResourceReq {
    pub item_type: String,
    /// English display name, filled by the enrich step.
    pub name: Option<String>,
    pub name_ru: Option<String>,
    pub pic: Option<String>,
    /// Amount required by the build.
    pub count: i64,
}

/// Accumulator while scanning parts and blueprints.
struct Group {
    display_stem: String,
    /// token -> (state, count, item_type); Owned beats Blueprint.
    slots: std::collections::BTreeMap<String, (PartState, i64, Option<String>)>,
    /// Physical tokens seen for this set (for gun/melee detection).
    tokens: Vec<String>,
}

impl Group {
    fn set_slot(&mut self, token: &str, state: PartState, count: i64, item_type: &str) {
        let entry = self.slots.entry(token.to_string()).or_insert((state, 0, None));
        // Prefer the concrete part's type over its blueprint's type.
        let better = match &entry.2 {
            None => true,
            Some(prev) => {
                let prev_is_bp = prev.ends_with("Blueprint");
                let cur_is_bp = item_type.ends_with("Blueprint");
                prev_is_bp && !cur_is_bp
            }
        };
        if better {
            entry.2 = Some(item_type.to_string());
        }
        // Upgrade Blueprint -> Owned, keep the max count.
        if state == PartState::Owned || entry.0 == PartState::Owned {
            entry.0 = PartState::Owned;
            entry.1 += if state == PartState::Owned { count } else { 0 };
        }
        if !self.tokens.contains(&token.to_string()) {
            self.tokens.push(token.to_string());
        }
    }
}

/// Canonical slot list for warframes: always the same five.
pub const WARFRAME_SLOTS: &[&str] = &["Blueprint", "Neuroptics", "Chassis", "Systems"];
pub const GUN_SLOTS: &[&str] = &["Blueprint", "Barrel", "Receiver", "Stock"];
pub const MELEE_SLOTS: &[&str] = &["Blueprint", "Blade", "Handle"];

/// Analyze the decrypted WorldState root.
/// Full landing craft roster: every ship with its three buildable parts.
/// Ship parts live outside the weapon DB, so the list is fixed here; slot
/// states come from the player's crafted parts and blueprints.
pub fn add_landing_craft_sets(
    asm: &mut AssemblyReport,
    root: &serde_json::Map<String, serde_json::Value>,
) {
    const SHIPS: &[(&str, &[&str])] = &[
        ("BlueSky", &["BlueSkyAvionicsComponent", "BlueSkyEnginesComponent", "BlueSkyFuselageComponent"]),
        ("Gyroscope", &["GyroscopeAvionicsComponent", "GyroscopeEnginesComponent", "GyroscopeFuselageComponent"]),
        ("Mantys", &["MantysStarChartComponent", "MantysPowerCoreComponent", "MantysExoskeletonComponent"]),
        ("Nora", &["NoraShipAvionicsComponent", "NoraShipEnginesComponent", "NoraShipFuselageComponent"]),
        ("Zariman", &["ZarimanShipAvionicsComponent", "ZarimanShipEnginesComponent", "ZarimanShipFuselageComponent"]),
    ];
    const TOKENS: &[&str] = &["Avionics", "Engines", "Fuselage"];
    let mut built: std::collections::HashSet<String> = std::collections::HashSet::new();
    let mut bps: std::collections::HashSet<String> = std::collections::HashSet::new();
    let tail = |ty: &str| ty.rsplit('/').next().unwrap_or(ty).to_string();
    if let Some(arr) = root.get("MiscItems").and_then(|v| v.as_array()) {
        for item in arr {
            if let Some(ty) = item.get("ItemType").and_then(|v| v.as_str()) {
                built.insert(tail(ty));
            }
        }
    }
    if let Some(arr) = root.get("Recipes").and_then(|v| v.as_array()) {
        for item in arr {
            if let Some(ty) = item.get("ItemType").and_then(|v| v.as_str()) {
                let t = tail(ty);
                bps.insert(t.strip_suffix("Blueprint").unwrap_or(&t).to_string());
            }
        }
    }
    for (ship, comps) in SHIPS {
        if asm.sets.iter().any(|s| s.stem == *ship) {
            continue;
        }
        let mut parts = Vec::new();
        for (tok, comp) in TOKENS.iter().zip(comps.iter()) {
            let unique = format!("/Lotus/Types/Recipes/LandingCraftRecipes/{ship}/{comp}");
            let state = if built.contains(*comp) {
                PartState::Owned
            } else if bps.contains(*comp) {
                PartState::Blueprint
            } else {
                PartState::Missing
            };
            parts.push(PartSlot {
                token: tok.to_string(),
                state,
                count: 0,
                need: 1,
                item_type: Some(unique),
            });
        }
        asm.sets.push(AssemblySet {
            kind: SetKind::Other,
            name: ship.to_string(),
            stem: ship.to_string(),
            prime: false,
            owned: false,
            owned_item_type: None,
            xp: None,
            name_ru: None,
            pic: None,
            can_build: false,
            craftable: true,
            resources: Vec::new(),
            mastered_xp: None,
            formas: None,
            weapon_class: None,
            parts,
        });
    }
}

pub fn analyze(root: &serde_json::Map<String, serde_json::Value>) -> AssemblyReport {
    let mut groups: std::collections::BTreeMap<(String, bool, SetKind), Group> =
        std::collections::BTreeMap::new();

    let mut record = |item_type: &str, count: i64| {
        let Some(c) = classify(item_type) else { return };
        if JUNK_STEMS.contains(&c.stem.to_lowercase().as_str()) {
            return;
        }
        let kind = kind_of(item_type);
        let key = (c.stem.to_lowercase(), c.prime, kind);
        // Entries that record nothing (e.g. a decorative component that is
        // neither a part nor a blueprint) must not create empty groups.
        if c.slot.is_none() && !c.blueprint {
            return;
        }
        let g = groups.entry(key).or_insert_with(|| Group {
            display_stem: c.stem.clone(),
            slots: std::collections::BTreeMap::new(),
            tokens: Vec::new(),
        });
        match (&c.slot, c.blueprint) {
            (Some(tok), false) => g.set_slot(tok, PartState::Owned, count, item_type),
            (Some(tok), true) => {
                // A part blueprint, e.g. AmbassadorBarrelBlueprint.
                g.set_slot(tok, PartState::Blueprint, 0, item_type);
            }
            // Main item blueprint: binary slot, owned = you have it.
            (None, true) => {
                g.set_slot("Blueprint", PartState::Owned, 1, item_type);
            }
            (None, false) => {}
        }
    };

    // Non-set crafted items the player owns — Spectre blueprints, Deimos /
    // Eidolon materials, Kubrow trait prints, ability overrides, unreleased
    // frame components… They live under `/Lotus/Types/Recipes/` but build no
    // Warframe/weapon/sentinel set.
    let mut others: std::collections::BTreeMap<String, OtherItem> =
        std::collections::BTreeMap::new();
    let mut other_rec = |item_type: &str, count: i64| {
        if !item_type.starts_with("/Lotus/Types/Recipes/") {
            return;
        }
        // Only things classify() rejects land here; unreleased/internal
        // stems are hidden everywhere. Gem/ore cutting intermediates are too
        // obscure to be worth a list either.
        let l = item_type.to_lowercase();
        if l.contains("prospecting")
            || l.contains("eidolonrecipes")
            // Modular pet gear now lives in the Companions section as sets.
            || l.contains("/petparts/")
        {
            return;
        }
        match classify(item_type) {
            None => {}
            Some(_) => return,
        }
        let Some(last) = item_type.rsplit('/').next() else { return };
        let Some(stem) = last
            .strip_suffix("Blueprint")
            .or_else(|| last.strip_suffix("Component"))
            .filter(|s| !s.is_empty())
        else {
            return;
        };
        let e = others.entry(stem.to_lowercase()).or_insert_with(|| OtherItem {
            name: pretty_name(stem, false),
            name_ru: None,
            pic: None,
            item_type: item_type.to_string(),
            count: 0,
            source: None,
        });
        e.count += count;
    };

    // Built parts / components.
    if let Some(arr) = root.get("MiscItems").and_then(|v| v.as_array()) {
        for item in arr {
            let Some(ty) = item.get("ItemType").and_then(|v| v.as_str()) else { continue };
            let count = item.get("ItemCount").and_then(|v| v.as_i64()).unwrap_or(1);
            record(ty, count);
            other_rec(ty, count);
        }
    }
    // Blueprints.
    if let Some(arr) = root.get("Recipes").and_then(|v| v.as_array()) {
        for item in arr {
            let Some(ty) = item.get("ItemType").and_then(|v| v.as_str()) else { continue };
            record(ty, 1);
            other_rec(ty, 1);
        }
    }

    // Last segments of finished items in the equipment arrays (entries that
    // carry an ItemId). Compared exactly, so "Frost" never matches "FrostPrime".
    let mut owned_names: std::collections::HashMap<String, (String, Option<u64>, Option<u64>)> =
        std::collections::HashMap::new();
    let mut owned_uniques: std::collections::HashSet<String> = std::collections::HashSet::new();
    for (_, v) in root.iter() {
        let Some(arr) = v.as_array() else { continue };
        for item in arr {
            let Some(ty) = item.get("ItemType").and_then(|v| v.as_str()) else { continue };
            if item.get("ItemId").is_none() {
                continue;
            }
            owned_uniques.insert(ty.to_string());
            if let Some(last) = ty.rsplit('/').next() {
                let xp = item.get("XP").and_then(|v| v.as_u64());
                let pol = item.get("Polarized").and_then(|v| v.as_u64());
                owned_names
                    .entry(last.to_lowercase())
                    .or_insert_with(|| (ty.to_string(), xp, pol));
            }
        }
    }

    let mut sets = Vec::new();
    for ((stem_lower, prime, kind), g) in &groups {
        // Canonical slots, then any observed extras.
        let mut canonical: Vec<String> = match kind {
            SetKind::Warframe => WARFRAME_SLOTS.iter().map(|s| s.to_string()).collect(),
            SetKind::Weapon => {
                let base = if g.tokens.iter().any(|t| MELEE_TOKENS.contains(&t.as_str())) {
                    MELEE_SLOTS
                } else {
                    GUN_SLOTS
                };
                base.iter().map(|s| s.to_string()).collect()
            }
            _ => Vec::new(),
        };
        for tok in g.slots.keys() {
            if !canonical.contains(tok) {
                canonical.push(tok.clone());
            }
        }

        let owned_key = if *prime {
            stem_lower.to_string() + "prime"
        } else {
            stem_lower.clone()
        };
        let owned_info = owned_names.get(&owned_key);
        let owned = owned_info.is_some();

        // Drop phantom sets: nothing observed, not owned — e.g. a decorative
        // MiscItem that only created an empty group before the fix above.
        if !owned && g.slots.is_empty() {
            continue;
        }

        let parts: Vec<PartSlot> = canonical
            .iter()
            .map(|tok| {
                let (state, count, item_type) = g
                    .slots
                    .get(tok)
                    .cloned()
                    .unwrap_or((PartState::Missing, 0, None));
                PartSlot {
                    token: tok.clone(),
                    state,
                    need: 1,
                    count,
                    item_type,
                }
            })
            .collect();

        let can_build =
            !owned && !parts.is_empty() && parts.iter().all(|p| p.state == PartState::Owned);

        sets.push(AssemblySet {
            kind: *kind,
            name: pretty_name(&g.display_stem, *prime),
            stem: g.display_stem.clone(),
            prime: *prime,
            owned,
            owned_item_type: owned_info.map(|(t, _, _)| t.clone()),
            xp: owned_info.and_then(|(_, x, _)| *x),
            formas: owned_info.and_then(|(_, _, p)| p.map(|v| v as u32)),
            name_ru: None,
            pic: None,
            can_build,
            craftable: true,
            resources: Vec::new(),
            mastered_xp: None,
            weapon_class: (matches!(kind, SetKind::Weapon)).then(|| {
                let paths = g
                    .slots
                    .values()
                    .filter_map(|(_, _, ty)| ty.as_deref())
                    .chain(owned_info.map(|(t, _, _)| t.as_str()).into_iter());
                weapon_class(paths, &g.tokens)
            })
            .flatten(),
            parts,
        });
    }

    let mut others: Vec<OtherItem> = others.into_values().collect();
    others.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));

    AssemblyReport { sets, others, owned_uniques }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn warframe_set_has_all_slots_and_states() {
        let root = json!({
            "MiscItems": [
                {"ItemType": "/Lotus/Types/Recipes/WarframeRecipes/AshSystemsComponent", "ItemCount": 1},
                {"ItemType": "/Lotus/Types/Recipes/WarframeRecipes/AshNeuroptics", "ItemCount": 1}
            ],
            "Recipes": [
                {"ItemType": "/Lotus/Types/Recipes/WarframeRecipes/AshBlueprint", "ItemCount": 1}
            ]
        })
        .as_object()
        .unwrap()
        .clone();

        let report = analyze(&root);
        let ash = report.sets.iter().find(|s| s.name == "Ash").unwrap();
        assert_eq!(ash.kind, SetKind::Warframe);
        assert!(!ash.owned);
        let tokens: Vec<&str> = ash.parts.iter().map(|p| p.token.as_str()).collect();
        assert_eq!(tokens, ["Blueprint", "Neuroptics", "Chassis", "Systems"]);
        let bp = ash.parts.iter().find(|p| p.token == "Blueprint").unwrap();
        assert_eq!(bp.state, PartState::Owned); // main blueprint counts as owned BP
        let sys = ash.parts.iter().find(|p| p.token == "Systems").unwrap();
        assert_eq!(sys.state, PartState::Owned);
        let chassis = ash.parts.iter().find(|p| p.token == "Chassis").unwrap();
        assert_eq!(chassis.state, PartState::Missing);
    }

    #[test]
    fn prime_grouping_and_owned_badge() {
        let root = json!({
            "MiscItems": [
                {"ItemType": "/Lotus/Types/Recipes/Weapons/WeaponParts/AkariusPrimeBarrel", "ItemCount": 1},
                {"ItemType": "/Lotus/Types/Recipes/Weapons/WeaponParts/AkariusPrimeReceiver", "ItemCount": 1},
                {"ItemType": "/Lotus/Types/Recipes/Weapons/WeaponParts/AkariusPrimeStock", "ItemCount": 1}
            ],
            "LongGuns": [{"ItemId": {"$oid": "aaa"}, "ItemType": "/Lotus/Weapons/TechRot/Misc/AkariusPrime", "XP": 0}]
        })
        .as_object()
        .unwrap()
        .clone();

        let report = analyze(&root);
        let akarius = report.sets.iter().find(|s| s.name == "Akarius Prime").unwrap();
        assert!(akarius.prime);
        assert!(akarius.owned);
        // Item is owned, so "can_build" must be false.
        assert!(!akarius.can_build);
        // "Frost" must not match "FrostPrime".
        assert!(!report.sets.iter().any(|s| s.name == "Frost" && s.owned));
    }

    #[test]
    fn part_blueprint_is_white_not_owned() {
        let root = json!({
            "Recipes": [
                {"ItemType": "/Lotus/Types/Recipes/Weapons/WeaponParts/AmbassadorBarrelBlueprint", "ItemCount": 1},
                {"ItemType": "/Lotus/Types/Recipes/CronusBlueprint", "ItemCount": 1}
            ]
        })
        .as_object()
        .unwrap()
        .clone();

        let report = analyze(&root);
        let amb = report.sets.iter().find(|s| s.name == "Ambassador").unwrap();
        let barrel = amb.parts.iter().find(|p| p.token == "Barrel").unwrap();
        assert_eq!(barrel.state, PartState::Blueprint);
        let cronus = report.sets.iter().find(|s| s.name == "Cronus").unwrap();
        assert!(!cronus.owned);
        assert!(!cronus.can_build);
    }
}
#[cfg(test)]
mod prime_part_tests {
    use super::classify;

    #[test]
    fn prime_sentinel_parts_are_slots() {
        for p in [
            "/Lotus/Types/Recipes/Weapons/WeaponParts/PrimeCarrierCarapace",
            "/Lotus/Types/Recipes/Weapons/WeaponParts/PrimeCarrierCerebrum",
            "/Lotus/Types/Recipes/Weapons/WeaponParts/PrimeCarrierSystems",
        ] {
            let c = classify(p).unwrap_or_else(|| panic!("{p} not classified"));
            assert!(c.slot.is_some(), "{p} has no slot");
        }
    }
}
