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
pub fn enrich_sets(asm: &mut assembly::AssemblyReport, xp_history: &std::collections::HashMap<String, u64>) {
    for s in &mut asm.sets {
        // Historical mastery: items the player built and levelled in the past
        // but no longer owns still show up via XPInfo.
        if s.mastered_xp.is_none() {
            let u = s
                .owned_item_type
                .clone()
                .or_else(|| itemdb::unique_for_stem_pub(&s.stem, s.prime).map(String::from));
            if let Some(u) = u {
                if let Some(xp) = xp_history.get(&u) {
                    s.mastered_xp = Some(*xp);
                }
            }
        }
        for r in &mut s.resources {
            if let Some(m) = itemdb::meta_by_unique(&r.item_type) {
                if r.name.is_none() {
                    r.name = m.name;
                }
                if r.name_ru.is_none() {
                    r.name_ru = m.ru;
                }
                if r.pic.is_none() {
                    r.pic = m.pic;
                }
            }
        }
        if let Some(m) = itemdb::set_meta_for(&s.stem, s.prime) {
            if s.name_ru.is_none() {
                s.name_ru = m.ru;
            }
            if s.pic.is_none() {
                s.pic = m.pic;
            }
        }
        // Weapon parts of *missing* slots carry no ItemType — synthesize the
        // conventional part path so the UI can show its icon.
        if s.kind == assembly::SetKind::Weapon {
            for p in &mut s.parts {
                if p.item_type.is_some() || p.token == "Blueprint" {
                    continue;
                }
                let cand = format!(
                    "/Lotus/Types/Recipes/Weapons/WeaponParts/{}{}{}",
                    s.stem,
                    if s.prime { "Prime" } else { "" },
                    p.token
                );
                if itemdb::meta_by_unique(&cand).and_then(|m| m.pic).is_some() {
                    p.item_type = Some(cand);
                }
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
                        itemdb::CatalogClass::ArchGun => "archgun",
                        itemdb::CatalogClass::ArchMelee => "archmelee",
                        itemdb::CatalogClass::Warframe | itemdb::CatalogClass::Archwing => "melee",
                        // Unreachable for weapon-kind sets; keeps the match total.
                        itemdb::CatalogClass::Sentinel | itemdb::CatalogClass::Pet => "melee",
                        itemdb::CatalogClass::KitgunPart => "melee",
                        itemdb::CatalogClass::AmpPart => "melee",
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
        // Ability overrides: attach the source warframe (localized).
        if o.item_type.contains("/AbilityOverrides/") {
            let seg = o.item_type.rsplit('/').next().unwrap_or("").to_lowercase();
            let seg = seg.strip_suffix("blueprint").unwrap_or(&seg).to_lowercase();
            if seg.starts_with("helminth") {
                o.source = Some("Гельминт".to_string());
            }
            for e in itemdb::catalog() {
                if e.class != itemdb::CatalogClass::Warframe
                    || EXCLUDED_FRAMES.contains(&e.name.as_str())
                {
                    continue;
                }
                let last = e.unique_name.rsplit('/').next().unwrap_or("").to_lowercase();
                let name_key = e.name.to_lowercase().replace(' ', "");
                if (last.len() >= 4 && seg.starts_with(&last)) || seg.starts_with(&name_key) {
                    o.source = itemdb::meta_by_unique(&e.unique_name)
                        .and_then(|m| m.ru)
                        .or_else(|| Some(e.name.clone()));
                    break;
                }
            }
        }
    }
}

/// Add every Warframe and weapon from the local item catalog that the player
/// does **not** own yet, as fully-missing sets — the assembly tab doubles as
/// a "collect everything" wishlist. Existing sets (grouped from owned
/// blueprints/parts) and owned finished items are skipped.
/// Warframes that exist in the game data but are not real collectible frames:
/// the Helminth "mechanic" pseudo-frame, unreleased internal codenames and a
/// duplicate entry. (Excalibur Prime / Umbra / Kuva / Tenet / Coda / Mk1 stay
/// in the list — the wishlist tracks everything, craftable or not.)
const EXCLUDED_FRAMES: &[&str] = &[
    "Excalibur Prime",
    "Helminth",
    "Follie",
    "Narin",
    "Temple",
    "Uriel",
    "Sirius & Orion",
];

/// Internal codename sets (raw cache paths) whose real-name twin also exists
/// in the catalog — the internal card is dropped when the real one is there.
const INTERNAL_TO_REAL: &[(&str, &str)] = &[
    ("ranger", "Ivara"),
    // The unreleased duo frame ships two placeholder suits; only one card.
    ("orionsirius", "Sirius Orion"),
    ("necro", "Nekros"),
    ("duelistpistols", "Aksondol"),
    ("supportarchwing", "Amesha"),
    ("tnquadsnipperrifle", "Perigale"),
    ("mortiforshieldandsword", "Tak & Lug"),
    ("lassilencedpistol", "Vesper 77"),
    ("crpgunblade", "Stropha"),
    ("inftransformclaws", "Keratinos"),
    ("inftransformclawsweapon", "Keratinos"),
    ("daxduviriasymmetricallongbow", "Cinta"),
];

/// Drop duplicate cards: internal codenames with a real twin, and exact
/// name+prime duplicates (owned copy wins).
/// Human-readable names for internal platform / part-assembly sets whose
/// inventory itemTypes are raw codenames (kitgun platforms, necramech part
/// blueprints). Fixes cryptic cards like «LotusModularSecondaryShotgun».
fn rename_internal_sets(asm: &mut assembly::AssemblyReport) {
    use assembly::SetKind;
    for s in asm.sets.iter_mut() {
        if let Some(oit) = s.owned_item_type.as_deref() {
            // The training amp is handed out whole by The Quills («Пылинка»).
            if oit.ends_with("/OperatorTrainingAmpWeapon") {
                s.name = "Mote Amp".to_string();
                s.name_ru = Some("Пылинка".to_string());
                continue;
            }
            // The game stores an assembled kitgun under the category
            // platform item; mastery XP lives there too.
            if oit.ends_with("/LotusModularSecondaryShotgun") {
                s.kind = SetKind::Kitgun;
                s.weapon_class = None;
                s.name = "Kitgun (secondary)".to_string();
                s.name_ru = Some("Китган (вторичный)".to_string());
                s.stem = "KitgunSecondary".to_string();
                continue;
            }
            if oit.ends_with("/LotusModularPrimaryShotgun") {
                s.kind = SetKind::Kitgun;
                s.weapon_class = None;
                s.name = "Kitgun (primary)".to_string();
                s.name_ru = Some("Китган (первичный)".to_string());
                s.stem = "KitgunPrimary".to_string();
                continue;
            }
        }
    }
}

/// Pet names carry the species as a suffix («Чеса кубрау») or prefix
/// («Кават: Адарза»); the sub-tabs already say the species, so strip it from
/// the display names to keep the roster uniform.
fn normalize_pet_names(asm: &mut assembly::AssemblyReport) {
    for s in asm.sets.iter_mut() {
        if s.kind != assembly::SetKind::Pet {
            continue;
        }
        for suffix in [" Kubrow", " Kavat"] {
            if let Some((head, _)) = s.name.rsplit_once(suffix) {
                if !head.is_empty() {
                    s.name = head.to_string();
                }
            }
        }
        if let Some(ru) = s.name_ru.clone() {
            let mut r = ru.clone();
            let lower = r.to_lowercase();
            for suf in [" кубрау", " кават"] {
                if lower.ends_with(suf) {
                    r = r[..r.len() - suf.len()].to_string();
                    break;
                }
            }
            for pre in ["Кубрау: ", "Кават: "] {
                if let Some(rest) = r.strip_prefix(pre) {
                    r = rest.to_string();
                    break;
                }
            }
            s.name_ru = Some(r);
        }
    }
}

/// DE's internal files name the warframe neuroptics part "*HelmetComponent"
/// (2016 hotfix: helmet blueprints were relabelled Neuroptics in-game). Fold
/// the Helmet slot into Neuroptics so every frame shows its four real parts;
/// if a real Neuroptics slot exists too, merge the owned state into it.
fn normalize_warframe_slots(asm: &mut assembly::AssemblyReport) {
    fn rank(p: &assembly::PartSlot) -> u8 {
        match p.state {
            assembly::PartState::Owned => 2,
            assembly::PartState::Blueprint => 1,
            assembly::PartState::Missing => 0,
        }
    }
    for s in asm.sets.iter_mut() {
        if s.kind != assembly::SetKind::Warframe {
            continue;
        }
        let mut kept: Vec<assembly::PartSlot> = Vec::with_capacity(s.parts.len());
        let mut neuro_slot: Option<usize> = None;
        for p in s.parts.drain(..) {
            if p.token == "Neuroptics" {
                neuro_slot = Some(kept.len());
                kept.push(p);
                continue;
            }
            if p.token == "Helmet" {
                match neuro_slot {
                    Some(i) => {
                        if rank(&p) > rank(&kept[i]) {
                            kept[i].state = p.state;
                        }
                    }
                    None => {
                        let mut p = p;
                        p.token = "Neuroptics".to_string();
                        neuro_slot = Some(kept.len());
                        kept.push(p);
                    }
                }
                continue;
            }
            kept.push(p);
        }
        s.parts = kept;
    }
}

pub fn dedupe_sets(asm: &mut assembly::AssemblyReport) {
    let names: std::collections::HashSet<String> =
        asm.sets.iter().map(|s| norm_key(&s.name)).collect();
    asm.sets.retain(|s| {
        match INTERNAL_TO_REAL.iter().find(|(i, _)| *i == norm_key(&s.name).as_str()) {
            Some((_, real)) => !names.contains(&norm_key(real)),
            None => true,
        }
    });
    // Internal codename sets whose stem is the finished item's path tail
    // («CrpBETetra») drop when the catalog card with the real name («Tenet
    // Tetra») is present.
    let real_of: std::collections::HashMap<String, (String, bool)> = itemdb::catalog()
        .iter()
        .map(|e| {
            (
                norm_key(e.unique_name.rsplit('/').next().unwrap_or("")),
                (e.name.clone(), e.name.to_lowercase().contains("prime")),
            )
        })
        .collect();
    let present: std::collections::HashSet<String> =
        asm.sets.iter().map(|s| norm_key(&s.name)).collect();
    asm.sets.retain(|s| match real_of.get(&norm_key(&s.stem)) {
        // Only drop an internal codename card: same prime flag, different
        // name, and the real-name card is present.
        Some((real, rprime)) => {
            *rprime != s.prime
                || norm_key(&s.name) == norm_key(real)
                || !present.contains(&norm_key(real))
        }
        None => true,
    });

    // Duplicates that resolve to the same finished item (internal codename
    // vs catalog name): the owned copy wins, then the catalog-spelled name.
    let cat_names: std::collections::HashSet<String> =
        itemdb::catalog().iter().map(|e| norm_key(&e.name)).collect();
    let key_of = |s: &assembly::AssemblySet| -> String {
        if let Some(oit) = &s.owned_item_type {
            return oit.clone();
        }
        if let Some(u) = itemdb::unique_for_stem_pub(&s.stem, s.prime) {
            return u.to_string();
        }
        format!("{}|{}", norm_key(&s.name), s.prime)
    };
    let keys: Vec<String> = asm.sets.iter().map(key_of).collect();
    let mut best: std::collections::HashMap<String, (usize, u8)> =
        std::collections::HashMap::new();
    for (i, s) in asm.sets.iter().enumerate() {
        let k = &keys[i];
        let prio = u8::from(s.owned) * 2 + u8::from(cat_names.contains(&norm_key(&s.name)));
        match best.get(k) {
            None => {
                best.insert(k.clone(), (i, prio));
            }
            Some((_, bp)) if prio > *bp => {
                best.insert(k.clone(), (i, prio));
            }
            Some(_) => {}
        }
    }
    let retained: std::collections::HashMap<String, usize> =
        best.into_iter().map(|(k, (i, _))| (k, i)).collect();
    let keep: std::collections::HashSet<usize> = retained.values().copied().collect();
    let mut slots: Vec<Option<assembly::AssemblySet>> =
        (0..asm.sets.len()).map(|_| None).collect();
    let mut dropped: Vec<(String, assembly::AssemblySet)> = Vec::new();
    for (i, s) in std::mem::take(&mut asm.sets).into_iter().enumerate() {
        if keep.contains(&i) {
            slots[i] = Some(s);
        } else {
            dropped.push((keys[i].clone(), s));
        }
    }
    // Dropped duplicates: merge their slots and resources into the
    // retained twin instead of losing them. Inventory-driven sets
    // carry no resources and only observed slots, so without this
    // merge the catalog card's recipe would vanish.
    for (k, s) in dropped {
        let Some(&ki) = retained.get(&k) else { continue };
        let Some(ex) = slots[ki].as_mut() else { continue };
        for p in s.parts {
            match ex.parts.iter_mut().find(|x| x.token == p.token) {
                None => ex.parts.push(p),
                Some(x) => {
                    if x.state == assembly::PartState::Missing
                        && p.state != assembly::PartState::Missing
                    {
                        x.state = p.state;
                        x.count = p.count;
                        if x.item_type.is_none() {
                            x.item_type = p.item_type;
                        }
                    }
                }
            }
        }
        for r in s.resources {
            if !ex.resources.iter().any(|x| x.item_type == r.item_type) {
                ex.resources.push(r);
            }
        }
        ex.craftable = ex.craftable || s.craftable;
    }
    asm.sets = slots.into_iter().flatten().collect();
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

    let mut added_names: std::collections::HashSet<String> = std::collections::HashSet::new();
    for e in itemdb::catalog() {
        let prime = e.name.to_lowercase().contains("prime");
        let key = norm_key(&e.name);
        if key.is_empty() || !added_names.insert(key.clone()) {
            continue;
        }
        if e.class == CatalogClass::Warframe && EXCLUDED_FRAMES.contains(&e.name.as_str()) {
            continue;
        }
        // Path-based classification (Zaw / necromech…) wins over the DB
        // category for weapons; frames and archwing jetpacks are frame-like.
        let mut kind = match e.class {
            CatalogClass::Warframe => SetKind::Warframe,
            CatalogClass::Archwing => SetKind::Archwing,
            CatalogClass::ArchMelee => SetKind::Weapon,
            CatalogClass::Sentinel => SetKind::Sentinel,
            CatalogClass::Pet => SetKind::Pet,
            CatalogClass::KitgunPart => SetKind::Kitgun,
            CatalogClass::AmpPart => SetKind::Amp,
            _ => assembly::kind_of(&e.unique_name),
        };
        let mut weapon_class = match e.class {
            CatalogClass::Warframe | CatalogClass::Archwing => None,
            CatalogClass::Sentinel | CatalogClass::Pet | CatalogClass::KitgunPart => None,
            CatalogClass::AmpPart => None,
            CatalogClass::Primary => Some("primary".to_string()),
            CatalogClass::Secondary => Some("secondary".to_string()),
            CatalogClass::Melee => Some("melee".to_string()),
            CatalogClass::ArchGun => Some("archgun".to_string()),
            CatalogClass::ArchMelee => Some("archmelee".to_string()),
        };
        // Operator gear (amps) is mislisted in some weapon DBs — the game
        // path is authoritative: Sirocco & Rumblejack are the Drifter's amps.
        if e.unique_name.to_lowercase().contains("/operator/") {
            kind = SetKind::Amp;
            weapon_class = None;
        }
        // Necramechs ship in the Warframes DB but are robotic equipment.
        if e.unique_name.contains("/EntratiMech/") {
            kind = SetKind::Robot;
            weapon_class = None;
        }

        // Slots come from the item's own component list. An entry whose
        // components contain no real physical part (legacy/preorder frames,
        // Equinox's metamorph bits, mechanic pseudo-frames…) is not a
        // buildable set and is skipped entirely.
        let n = e.name.to_lowercase();
        // Word-boundary check: family words sit at the start of the name
        // («Tenet Envoy», «Kuva Bramma»), so spaced `contains` misses them.
        let drop = n.starts_with("mk1")
            || n.split_whitespace().any(|w| {
                w == "kuva" || w == "tenet" || w == "coda" || w == "umbra"
            });
        let mut parts: Vec<PartSlot> = Vec::new();
        let mut resources: Vec<assembly::ResourceReq> = Vec::new();
        let mut seen: std::collections::HashSet<String> = std::collections::HashSet::new();
        let mut seen_res: std::collections::HashSet<String> = std::collections::HashSet::new();
        let mut has_physical = false;
        for (comp, count) in &e.components {
            match assembly::classify(comp) {
                Some(c) => {
                    let token = match &c.slot {
                        Some(tok) => { has_physical = true; tok.clone() }
                        None if c.blueprint => "Blueprint".to_string(),
                        None => continue,
                    };
                    if seen.insert(token.clone()) {
                        parts.push(PartSlot {
                            token,
                            state: PartState::Missing,
                            count: 0,
                            need: *count,
                            item_type: Some(comp.clone()),
                        });
                    } else if let Some(slot) =
                        parts.iter_mut().find(|x| x.token == token)
                    {
                        // Dual wield sets ask for two copies of one part.
                        slot.need += *count;
                    }
                }
                // Blueprint + resources crafting: raw materials with amounts.
                None => {
                    let l = comp.to_lowercase();
                    // Any blueprint component is a crafting slot, wherever it
                    // lives (weapon dirs, ClanTech, pet parts…) — it must
                    // never hide among the raw resources.
                    if comp.ends_with("Blueprint") {
                        if seen.insert("Blueprint".to_string()) {
                            parts.push(PartSlot {
                                token: "Blueprint".to_string(),
                                state: PartState::Missing,
                                count: 0,
                                need: *count,
                                item_type: Some(comp.clone()),
                            });
                        }
                        continue;
                    }
                    if l.contains("/recipes/") || !seen_res.insert(comp.clone()) {
                        continue;
                    }
                    resources.push(assembly::ResourceReq {
                        item_type: comp.clone(),
                        name: None,
                        name_ru: None,
                        pic: None,
                        count: *count,
                    });
                }
            }
        }
        // True drops / shop / quest rewards have no obtainable blueprint at
        // all — their cards stay empty.
        if drop {
            parts.clear();
            resources.clear();
        }
        // Craftability: an entry with any component (blueprint, resource or
        // physical part) is craftable — since 2020 most weapons are built
        // from blueprints + resources, not weapon parts. Only true drops /
        // shop / quest rewards stay uncraftable.
        let mut craftable = !drop && !e.components.is_empty();
        if !has_physical && kind == SetKind::Warframe {
            parts = assembly::WARFRAME_SLOTS
                .iter()
                .map(|t| PartSlot {
                    token: (*t).to_string(),
                    state: PartState::Missing,
                    count: 0,
                    need: 1,
                    item_type: None,
                })
                .collect();
            craftable = !drop;
        }

        let stem = e.name.trim_end_matches(" Prime").to_string();
        // An inventory-driven set for the same finished item may already
        // exist (owned parts observed). Merge the catalog slots into it
        // instead of skipping the entry and losing the blueprint row.
        if covered.contains(&key) {
            let base = stem.replace("Prime", "");
            if let Some(ex) = asm.sets.iter_mut().find(|s| {
                s.prime == prime && s.kind == kind && s.stem.replace("Prime", "") == base
            }) {
                for p in parts {
                    if !ex.parts.iter().any(|x| x.token == p.token) {
                        ex.parts.push(p);
                    }
                }
                for r in resources {
                    if !ex.resources.iter().any(|x| x.item_type == r.item_type) {
                        ex.resources.push(r);
                    }
                }
                ex.craftable = ex.craftable || craftable;
                continue;
            }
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
            craftable,
            resources,
            mastered_xp: None,
            formas: None,
            parts,
        });
    }

    // Kitgun modular components: not in the weapon DBs, but they are real
    // craftable gear with localized names in the game data.
    for &(unique, en) in KITGUN_PARTS {
        let m = itemdb::meta_by_unique(unique);
        let name = m.as_ref().and_then(|m| m.name.clone()).unwrap_or_else(|| en.to_string());
        if asm.sets.iter().any(|s| s.kind == SetKind::Kitgun && s.name == name) {
            continue;
        }
        let owned = asm.owned_uniques.iter().any(|u| u == unique);
        asm.sets.push(assembly::AssemblySet {
            kind: SetKind::Kitgun,
            name,
            stem: unique.rsplit('/').next().unwrap_or(unique).to_string(),
            prime: false,
            owned,
            owned_item_type: owned.then(|| unique.to_string()),
            xp: None,
            name_ru: m.as_ref().and_then(|m| m.ru.clone()),
            pic: m.as_ref().and_then(|m| m.pic.clone()),
            can_build: false,
            weapon_class: None,
            craftable: true,
            resources: Vec::new(),
            mastered_xp: None,
            formas: None,
            parts: Vec::<PartSlot>::new(),
        });
    }
}

/// The six craftable kitgun components (handles / barrels / clips).
const KITGUN_PARTS: &[(&str, &str)] = &[
    (
        "/Lotus/Weapons/Infested/Pistols/InfKitGun/Handles/InfPrimaryHandle/InfModularPrimaryHandlePart",
        "Palmaris",
    ),
    (
        "/Lotus/Weapons/Infested/Pistols/InfKitGun/Handles/InfSecondaryHandle/InfModularSecondaryHandlePart",
        "Ulnaris",
    ),
    (
        "/Lotus/Weapons/Infested/Pistols/InfKitGun/Barrels/InfBarrelBeam/InfModularBarrelBeamPart",
        "Vermisplicer",
    ),
    (
        "/Lotus/Weapons/Infested/Pistols/InfKitGun/Barrels/InfBarrelEgg/InfModularBarrelEggPart",
        "Sporelacer",
    ),
    (
        "/Lotus/Weapons/Infested/Pistols/InfKitGun/Clips/InfSmallClip/InfModularClipSmallPart",
        "Thymoid",
    ),
    (
        "/Lotus/Weapons/Infested/Pistols/InfKitGun/Clips/InfSmallClip/InfModularClipSmallCritStatPart",
        "Arcroid",
    ),
];

/// Owned finished items that have no set of their own (quest rewards like
/// Excalibur Umbra, shop purchases…) still belong on the wishlist so the tab
/// tracks the whole collection.
pub fn add_owned_only_sets(asm: &mut assembly::AssemblyReport, inv: &model::Inventory) {
    use assembly::{PartSlot, SetKind};

    // Items already represented by some set (owned badge or resolved path).
    let mut covered: std::collections::HashSet<String> = std::collections::HashSet::new();
    for s in &asm.sets {
        if let Some(t) = &s.owned_item_type {
            covered.insert(t.to_lowercase());
        }
        if let Some(u) = itemdb::unique_for_stem_pub(&s.stem, s.prime) {
            covered.insert(u.to_lowercase());
        }
    }

    for e in &inv.equipment {
        let (kind, class) = match e.category {
            "Warframes" => (SetKind::Warframe, None),
            "Primary Weapons" => (SetKind::Weapon, Some("primary")),
            "Secondary Weapons" => (SetKind::Weapon, Some("secondary")),
            "Melee" => (SetKind::Weapon, Some("melee")),
            "Sentinels" => (SetKind::Sentinel, None),
            "Operator Amps" => (SetKind::Amp, None),
            _ => continue,
        };
        let Some(ty) = e.item.item_type.as_deref() else { continue };
        if covered.contains(&ty.to_lowercase()) {
            continue;
        }
        let last = ty.rsplit('/').next().unwrap_or(ty).to_string();
        let meta = itemdb::meta_by_unique(ty);
        // Internal amp platform bases (training amp, generic amp weapon) are
        // not collectible items — never card them with raw codename strings.
        if kind == SetKind::Amp && meta.is_none()
            && (last.contains("Training") || last.ends_with("AmpWeapon"))
            && last != "OperatorTrainingAmpWeapon"
        {
            continue;
        }
        let name = meta.as_ref().and_then(|m| m.name.clone()).unwrap_or_else(|| last.clone());
        let prime = name.to_lowercase().contains("prime");
        asm.sets.push(assembly::AssemblySet {
            kind,
            name,
            stem: last,
            prime,
            owned: true,
            owned_item_type: Some(ty.to_string()),
            xp: e.item.xp,
            name_ru: meta.as_ref().and_then(|m| m.ru.clone()),
            pic: meta.as_ref().and_then(|m| m.pic.clone()),
            can_build: false,
            weapon_class: class.map(str::to_string),
            craftable: false,
            resources: Vec::new(),
            mastered_xp: None,
            formas: e.item.polarized.map(|v| v as u32),
            parts: Vec::<PartSlot>::new(),
        });
        covered.insert(ty.to_lowercase());
    }
}

/// Primary/Secondary/Melee/Archwing from a finished item's game path.
/// Game paths use both singular and plural ("/Rifle/" vs "/LongGuns/").
fn class_from_path(unique: &str) -> Option<String> {
    let l = unique.to_lowercase();
    if l.contains("/melee") || l.contains("/fedgloves") {
        Some("melee".to_string())
    } else if l.contains("/archgun") && !l.contains("/mechs/") {
        Some("archgun".to_string())
    } else if l.contains("/archwing") && !l.contains("/mechs/") {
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
    let pol_by_type: std::collections::HashMap<&str, Option<u64>> = inv
        .equipment
        .iter()
        .filter_map(|e| e.item.item_type.as_deref().map(|t| (t, e.item.polarized)))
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
        s.formas = pol_by_type.get(u.as_str()).copied().flatten().map(|v| v as u32);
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
    enrich_sets(&mut asm, &inventory.xp_history);
    mark_alias_owned(&mut asm, &inventory);
    add_owned_only_sets(&mut asm, &inventory);
    normalize_warframe_slots(&mut asm);
    // Legacy quest stubs (Chroma beacons), catalysts and necramech
    // intermediate part groups are not collectible sets worth a card.
    asm.sets.retain(|s| {
        !s.stem.starts_with("ChromaBeacon")
            && !s.stem.contains("Catalyst")
            && !s.stem.to_lowercase().contains("skin")
            && s.stem != "ThanotechPart"
            && s.stem != "NecromechPart"
            // Per-component landing craft fragments are superseded by the
            // whole-ship cards added above.
            && ![
                "ZarimanShipAvionics",
                "ZarimanShipEngines",
                "ZarimanShipFuselage",
                "MantysExoskeleton",
                "MantysPower",
            ]
            .contains(&s.stem.as_str())
    });
    // Whole landing craft cards after fragment cleanup, so owned fragments
    // don't suppress the ship they belong to.
    assembly::add_landing_craft_sets(&mut asm, root_obj);
    rename_internal_sets(&mut asm);
    normalize_pet_names(&mut asm);
    dedupe_sets(&mut asm);
    normalize_warframe_slots(&mut asm);
    Ok(GameState {
        inventory,
        assembly: asm,
    })
}