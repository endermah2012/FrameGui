//! "Assemblable" analysis: Warframes/weapons/sentinels built from parts.
//!
//! Pure functions over the decrypted cache root — no I/O.
//!
//! Heuristics (documented in README):
//! * parts live in `MiscItems` under `/WeaponParts/` or `/WarframeRecipes/`,
//!   plus blueprints in `Recipes` (e.g. `CronusBlueprint`);
//! * a part is assigned to a set by its *base name* — the trailing part token
//!   (`Barrel`, `Blade`, `Chassis`, …) is stripped and `Prime` is extracted
//!   as a flag, so `AkariusPrimeBarrel` and `AkariusPrimeReceiver` land in
//!   the same "Akarius (Prime)" set;
//! * a set counts as assembled when an equipment entry whose `ItemType`
//!   contains the base name (and matching Prime-ness) exists.

use serde::Serialize;

/// Trailing part tokens, longest first so `UpperLimb` wins over `Limb`.
const PART_TOKENS: &[&str] = &[
    "UpperLimb", "LowerLimb", "WeaponGlove", "LeftGauntlet", "RightGauntlet", "Blueprint", "Component",
    "Receiver", "Barrel", "Stock", "Blade", "Handle", "Link", "Guard", "Hilt", "Stars", "Grip",
    "Limb", "String", "Disc", "Engine", "Cerebrum", "Systems", "Chassis", "Helmet", "Beacon",
    "Gauntlet", "Glove", "Rivet", "Carapace", "Head",
];

/// Which group a set belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum SetKind {
    Warframe,
    Weapon,
    Sentinel,
    Other,
}

/// One part slot of a set.
#[derive(Debug, Clone, Serialize)]
pub struct PartSlot {
    /// Full game item type, e.g. `/Lotus/Types/Items/MiscItems/AkariusPrimeBarrel`.
    pub item_type: String,
    /// Human-ish part name (base + token), e.g. `Akarius Prime Barrel`.
    pub label: String,
    pub count: i64,
    /// True when the part is the assembled item's installed… it is owned.
    pub owned: bool,
}

/// A Warframe / weapon / companion that can be assembled from parts.
#[derive(Debug, Serialize)]
pub struct AssemblySet {
    pub kind: SetKind,
    /// Base name without the part token, e.g. `Akarius`, `Frost Prime`.
    pub name: String,
    pub prime: bool,
    /// True when the blueprint is owned (or the item is assembled).
    pub blueprint: bool,
    /// True when the finished item exists in the equipment arrays.
    pub assembled: bool,
    /// Owned parts, longest list first.
    pub parts: Vec<PartSlot>,
    /// Part types this set normally requires but the user does not have.
    pub missing: Vec<String>,
}

/// Full analysis result.
#[derive(Debug, Serialize)]
pub struct AssemblyReport {
    pub sets: Vec<AssemblySet>,
}

struct RawSet {
    /// Base name with its original casing, e.g. `Akarius`.
    display_stem: String,
    blueprint: bool,
    parts: Vec<PartSlot>,
    tokens: Vec<String>,
}

/// Turn a game item type into a `Classified`, or None if the type is not a
/// recognizable part / blueprint.
fn classify(item_type: &str) -> Option<Classified> {
    // Only buildable misc parts and recipes.
    let is_part = item_type.contains("/WeaponParts/") || item_type.contains("/WarframeRecipes/");
    let is_blueprint =
        item_type.contains("/Recipes/") && item_type.ends_with("Blueprint");
    if !is_part && !is_blueprint {
        return None;
    }

    let base_seg = item_type.rsplit('/').next()?;

    // Detect Prime and strip trailing part tokens. A blueprint of a part
    // (`AmbassadorBarrelBlueprint`) must group into the `Ambassador` set, so
    // we strip `Blueprint` first and then the physical part token, if any.
    let prime = base_seg.contains("Prime");
    let mut stem = base_seg.replace("Prime", "");

    let mut tokens: Vec<String> = Vec::new();
    if stem.ends_with("Blueprint") && stem.len() > "Blueprint".len() {
        stem.truncate(stem.len() - "Blueprint".len());
    }
    // Strip up to two trailing tokens: `PaladinChassisComponent` -> Paladin.
    while tokens.len() < 2 {
        let mut hit = false;
        for tok in PART_TOKENS {
            if stem.ends_with(tok) && stem.len() > tok.len() {
                tokens.push(tok.to_string());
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
    Some(Classified {
        stem,
        prime,
        tokens,
        blueprint: is_blueprint,
    })
}

/// Intermediate classification result.
struct Classified {
    stem: String,
    prime: bool,
    tokens: Vec<String>,
    blueprint: bool,
}

/// Split a camelCase base into display words, e.g. `TeleoBolation` -> `Teleo Bolation`.
/// Keeps the original casing otherwise.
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
        out.push_str(" (Prime)");
    }
    out
}

/// Given the part tokens a set actually owns, return the tokens this kind of
/// set normally also consists of. Only meaningful for weapon-style sets:
/// guns are Barrel/Receiver/Stock, melee is Blade/Handle, sentinel parts and
/// link-only sets have no reliable expectation.
fn expected_tokens(tokens: &[String]) -> Vec<&'static str> {
    const GUN: &[&str] = &["Barrel", "Receiver", "Stock"];
    const MELEE: &[&str] = &["Blade", "Handle"];
    if tokens.iter().any(|t| GUN.contains(&t.as_str())) {
        GUN.to_vec()
    } else if tokens.iter().any(|t| MELEE.contains(&t.as_str())) {
        MELEE.to_vec()
    } else {
        Vec::new()
    }
}

/// Classify a kind from the item type path.
fn kind_of(item_type: &str) -> SetKind {
    let lower = item_type.to_lowercase();
    if item_type.contains("/WarframeRecipes/") {
        SetKind::Warframe
    } else if lower.contains("sentinel") || lower.contains("cerebrum") {
        SetKind::Sentinel
    } else if item_type.contains("/WeaponParts/") || item_type.contains("/Recipes/") {
        SetKind::Weapon
    } else {
        SetKind::Other
    }
}

/// Analyze the decrypted WorldState root.
pub fn analyze(root: &serde_json::Map<String, serde_json::Value>) -> AssemblyReport {
    let mut groups: std::collections::BTreeMap<(String, bool, SetKind), RawSet> =
        std::collections::BTreeMap::new();

    let mut visit = |item_type: &str, count: i64| {
        let Some(c) = classify(item_type) else { return };
        let kind = kind_of(item_type);
        let stem = c.stem.to_lowercase();
        let g = groups
            .entry((stem.clone(), c.prime, kind))
            .or_insert_with(|| RawSet {
                display_stem: c.stem.clone(),
                blueprint: false,
                parts: Vec::new(),
                tokens: Vec::new(),
            });
        if c.blueprint {
            g.blueprint = true;
        }
        // Label: stem + first physical part token, prettified.
        let label = pretty_name(&c.stem, false);
        let label = match c.tokens.first() {
            Some(tok) => format!("{} {}", label, pretty_name(tok, false)),
            None => label,
        };
        g.parts.push(PartSlot {
            item_type: item_type.to_string(),
            label,
            count,
            owned: true,
        });
        for t in &c.tokens {
            if !g.tokens.contains(t) {
                g.tokens.push(t.clone());
            }
        }
    };

    // Misc items: parts and warframe components.
    if let Some(arr) = root.get("MiscItems").and_then(|v| v.as_array()) {
        for item in arr {
            let Some(ty) = item.get("ItemType").and_then(|v| v.as_str()) else { continue };
            let count = item.get("ItemCount").and_then(|v| v.as_i64()).unwrap_or(1);
            visit(ty, count);
        }
    }
    // Recipes: blueprints (and a few misc parts).
    if let Some(arr) = root.get("Recipes").and_then(|v| v.as_array()) {
        for item in arr {
            let Some(ty) = item.get("ItemType").and_then(|v| v.as_str()) else { continue };
            let count = item.get("ItemCount").and_then(|v| v.as_i64()).unwrap_or(1);
            visit(ty, count);
        }
    }

    // Equipment item types, for the assembled check. Equipment entries are
    // the only objects carrying an `ItemId`, which keeps Recipes/MiscItems
    // (which also contain the item names) out of this list.
    let mut equip_types: Vec<String> = Vec::new();
    for (_, v) in root.iter() {
        if let Some(arr) = v.as_array() {
            for item in arr {
                let Some(ty) = item.get("ItemType").and_then(|v| v.as_str()) else {
                    continue;
                };
                if item.get("ItemId").is_some() {
                    equip_types.push(ty.to_lowercase());
                }
            }
        }
    }

    let mut sets = Vec::new();
    for ((stem_lower, prime, kind), g) in &groups {
        // Display name from the original-cased stem.
        let name = pretty_name(&g.display_stem, *prime);
        let assembled = equip_types.iter().any(|t| {
            t.contains(stem_lower) && t.contains("prime") == *prime
        });
        let have: std::collections::HashSet<&str> =
            g.tokens.iter().map(|s| s.as_str()).collect();
        // "Missing" only makes sense for sets with owned physical parts that
        // are not assembled yet; blueprint-only sets would list noise.
        let missing: Vec<String> = if g.parts.is_empty() || assembled {
            Vec::new()
        } else {
            expected_tokens(&g.tokens)
                .iter()
                .filter(|t| !have.contains(**t))
                .map(|t| pretty_name(t, false))
                .collect()
        };

        sets.push(AssemblySet {
            kind: *kind,
            name,
            prime: *prime,
            blueprint: g.blueprint || assembled,
            assembled,
            parts: g.parts.clone(),
            missing,
        });
    }

    AssemblyReport { sets }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn groups_parts_and_detects_missing() {
        let root = json!({
            "MiscItems": [
                {"ItemType": "/Lotus/Types/Recipes/Weapons/WeaponParts/AkariusPrimeBarrel", "ItemCount": 1},
                {"ItemType": "/Lotus/Types/Recipes/Weapons/WeaponParts/AkariusPrimeReceiver", "ItemCount": 1},
                {"ItemType": "/Lotus/Types/Recipes/Weapons/WeaponParts/VorsPistolBarrel", "ItemCount": 1},
                {"ItemType": "/Lotus/Types/Recipes/Weapons/WeaponParts/VorsPistolReceiver", "ItemCount": 1}
            ],
            "Recipes": [
                {"ItemType": "/Lotus/Types/Recipes/CronusBlueprint", "ItemCount": 1}
            ],
            "Suits": [{"ItemType": "/Lotus/Powersuits/Frost/FrostPrime", "XP": 0}],
            "LongGuns": [{"ItemId": {"$oid": "aaa"}, "ItemType": "/Lotus/Weapons/TechRot/Misc/AkariusPrime", "XP": 0}]
        })
        .as_object()
        .unwrap()
        .clone();

        let report = analyze(&root);
        let akarius = report.sets.iter().find(|s| s.name.contains("Akarius")).unwrap();
        assert!(akarius.prime);
        assert_eq!(akarius.parts.len(), 2);
        assert!(akarius.assembled);
        // Assembled sets don't list missing parts.
        assert!(akarius.missing.is_empty());

        // VorsPistol is not assembled: Barrel + Receiver owned, Stock missing.
        let vors = report.sets.iter().find(|s| s.name.contains("Vors")).unwrap();
        assert!(!vors.assembled);
        assert!(vors.missing.iter().any(|m| m == "Stock"));
        assert!(!vors.missing.iter().any(|m| m == "Barrel"));

        let cronus = report.sets.iter().find(|s| s.name.contains("Cronus")).unwrap();
        assert!(cronus.blueprint);
        assert!(!cronus.assembled);
    }
}