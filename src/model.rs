//! Typed view over the decrypted AlecaFrame cache (a raw WorldState dump).
//!
//! Design rules:
//!   * Only the fields we actually use are modelled; every unknown field is
//!     ignored so newer AlecaFrame / game versions cannot break parsing.
//!   * Item identity comes from two shapes seen in the wild:
//!       - equipment:  {"ItemId": {"$oid": "..."} | "str", "ItemType": "/Lotus/..."}
//!       - stacks:     {"ItemType": "/Lotus/...", "ItemCount": n}

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

/// ItemId is usually a Mongo-style `{"$oid": "..."}`, occasionally a bare
/// string (e.g. inside loadout config upgrades).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ObjectId {
    Oid { #[serde(rename = "$oid")] oid: String },
    Plain(String),
}

impl ObjectId {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Oid { oid } => oid,
            Self::Plain(s) => s,
        }
    }
}

/// An item the account owns exactly once with progression state:
/// warframes, weapons, sentinels, amps, ...
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OwnedItem {
    #[serde(rename = "itemId", alias = "ItemId", default)]
    pub item_id: Option<ObjectId>,
    /// Full asset path, e.g. `/Lotus/Powersuits/Frost/FrostPrime`.
    #[serde(rename = "itemType", alias = "ItemType", default)]
    pub item_type: Option<String>,
    #[serde(rename = "xp", alias = "XP", default)]
    pub xp: Option<u64>,
    /// Installed Forma slots (each installation resets rank and raises the
    /// max rank of weapons by two, up to 40).
    #[serde(rename = "polarized", alias = "Polarized", default)]
    pub polarized: Option<u64>,
    #[serde(rename = "upgradeVer", alias = "UpgradeVer", default)]
    pub upgrade_ver: Option<u64>,
    #[serde(rename = "infestation", alias = "InfestationDate", default)]
    pub infestation: Option<Value>,
}

/// A countable stack: mods (RawUpgrades), consumables, misc items, ...
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Stack {
    #[serde(rename = "itemType", alias = "ItemType")]
    pub item_type: String,
    #[serde(rename = "itemCount", alias = "ItemCount", default)]
    pub item_count: u64,
}

/// A quest key with completion state.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Quest {
    #[serde(rename = "itemType", alias = "ItemType")]
    pub item_type: String,
    #[serde(rename = "completed", alias = "Completed", default)]
    pub completed: bool,
    #[serde(default)]
    pub unlock: bool,
}

/// One owned equipment entry plus its inventory category.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Equipment {
    pub category: &'static str,
    #[serde(flatten)]
    pub item: OwnedItem,
}


/// The slice of WorldState this tool cares about.
#[derive(Debug, Default, Serialize)]
pub struct Inventory {
    #[serde(rename = "playerLevel")]
    pub player_level: Option<u32>,
    pub credits: Option<i64>,
    #[serde(rename = "platinum")]
    pub plat: Option<i64>,
    pub equipment: Vec<Equipment>,
    /// RawUpgrades: mods with copy counts.
    pub mods: Vec<Stack>,
    pub consumables: Vec<Stack>,
    /// One-time unlockables that live in the consumables array (K-Drive /
    /// archwing / necramech summons, auto-hack, air support…) — shown as a
    /// separate "abilities" list next to quests.
    pub abilities: Vec<Stack>,
    pub misc: Vec<Stack>,
    pub quests: Vec<Quest>,
    /// ItemType → mastery XP for every entry in the XPInfo array, including
    /// items the player no longer owns (historical mastery progress).
    #[serde(skip)]
    pub xp_history: std::collections::HashMap<String, u64>,
}

/// WorldState array keys mapped to display categories. Order defines output
/// order. Keys absent from the cache are simply skipped.
const EQUIPMENT_CATEGORIES: &[(&str, &str)] = &[
    ("Suits", "Warframes"),
    ("LongGuns", "Primary Weapons"),
    ("Pistols", "Secondary Weapons"),
    ("PrimaryWeapons", "Primary Weapons"),
    ("SecondaryWeapons", "Secondary Weapons"),
    ("Rifles", "Primary Weapons"),
    ("Shotguns", "Primary Weapons"),
    ("Melee", "Melee"),
    ("Sentinels", "Sentinels"),
    ("SpaceGuns", "Arch-Gun"),
    // Pets level and masterate together with sentinels — one category.
    // Sentinel weapons are deliberately NOT tracked: they level with their
    // companion and only add noise.
    ("Archwing", "Archwing"),
    ("ArchwingPrimary", "Archwing"),
    ("ArchwingMelee", "Archwing"),
    ("SpaceSuits", "Archwing"),
    ("SpaceWeapons", "Archwing"),
    ("OperatorAmps", "Operator Amps"),
    ("KubrowPets", "Sentinels"),
    ("CatbrowPets", "Sentinels"),
    ("Robots", "Robots"),
];
// Deliberately not shown: K-Drives/boards, Kaithe mounts and operator suits —
// the user considers them noise. Add mappings here if that ever changes.

impl Inventory {
    /// Build the typed view from the decrypted root object.
    pub fn from_root(root: &Value) -> Option<Inventory> {
        let obj = root.as_object()?;
        let mut inv = Inventory {
            player_level: obj.get("PlayerLevel").and_then(Value::as_u64).map(|v| v as u32),
            credits: obj.get("RegularCredits").and_then(Value::as_i64),
            plat: obj.get("PremiumCredits").and_then(Value::as_i64),
            ..Default::default()
        };

        // Pets (Kubrow/Catbrow) carry no XP on the entry itself — it lives in
        // the separate XPInfo array. Build a lookup first so we can fill it in.
        let xp_info: std::collections::HashMap<String, u64> = obj
            .get("XPInfo")
            .and_then(Value::as_array)
            .map(|arr| {
                arr.iter().filter_map(|v| {
                    let ty = v.get("ItemType")?.as_str()?;
                    let xp = v.get("XP")?.as_u64()?;
                    Some((ty.to_string(), xp))
                }).collect()
            })
            .unwrap_or_default();

        for (key, category) in EQUIPMENT_CATEGORIES {
            if let Some(items) = obj.get(*key).and_then(Value::as_array) {
                for item in items.iter() {
                    if let Ok(mut owned) = serde_json::from_value::<OwnedItem>(item.clone()) {
                        if owned.xp.is_none() {
                            if let Some(ty) = &owned.item_type {
                                owned.xp = xp_info.get(ty.as_str()).copied();
                            }
                        }
                        inv.equipment.push(Equipment {
                            category,
                            item: owned,
                        });
                    }
                }
            }
        }

        inv.xp_history = xp_info;
        inv.mods = stacks(obj, "RawUpgrades");
        // Split the consumables array: real consumables vs one-time unlocks.
        let is_ability = |ty: &str| {
            ty.contains("Summon") || ty.starts_with("/Lotus/Types/Restoratives/Liset")
        };
        let cons = stacks(obj, "Consumables");
        inv.consumables = cons.iter().filter(|s| !is_ability(&s.item_type)).cloned().collect();
        inv.abilities = cons.iter().filter(|s| is_ability(&s.item_type)).cloned().collect();
        inv.misc = stacks(obj, "MiscItems");
        inv.quests = obj
            .get("QuestKeys")
            .and_then(Value::as_array)
            .map(|arr| arr.iter().filter_map(|v| serde_json::from_value::<Quest>(v.clone()).ok()).collect())
            .unwrap_or_default();

        Some(inv)
    }

    /// `/Lotus/Powersuits/Frost/FrostPrime` -> `FrostPrime`.
    /// Good enough for a terminal; the UI layer can map full names later
    /// (warframe.market / static item databases).
    pub fn display_name(item_type: Option<&str>) -> String {
        match item_type {
            Some(t) => t.rsplit('/').next().unwrap_or(t).to_string(),
            None => "<unknown>".to_string(),
        }
    }

    /// Terminal summary (used by `wfkit inventory`).
    pub fn report(&self) -> String {
        use std::fmt::Write;
        let mut out = String::new();
        let _ = writeln!(
            out,
            "player: level {} | credits {} | platinum {}",
            self.player_level.map(|v| v.to_string()).unwrap_or_else(|| "?".into()),
            self.credits.map(|v| format_thousands(v)).unwrap_or_else(|| "?".into()),
            self.plat.map(|v| v.to_string()).unwrap_or_else(|| "?".into()),
        );
        let _ = writeln!(out, "equipment: {}", self.equipment.len());
        let mut current = "";
        for e in &self.equipment {
            if e.category != current {
                current = e.category;
                let _ = writeln!(out, "\n  {current}:");
            }
            let _ = writeln!(
                out,
                "    {} {} XP",
                Self::display_name(e.item.item_type.as_deref()),
                e.item.xp.map(|v| format_thousands(v as i64)).unwrap_or_else(|| "?".into()),
            );
        }
        let _ = writeln!(
            out,
            "\nmods: {} kinds ({} copies) | consumables: {} | misc: {} | quests: {}",
            self.mods.len(),
            self.mods.iter().map(|m| m.item_count).sum::<u64>(),
            self.consumables.len(),
            self.misc.len(),
            self.quests.len(),
        );
        out
    }
}

fn format_thousands(v: i64) -> String {
    let s = v.to_string();
    let bytes: Vec<u8> = s.as_bytes().iter().copied().rev().collect();
    let mut out = String::new();
    for (i, b) in bytes.iter().enumerate() {
        if i > 0 && i % 3 == 0 {
            out.push(' ');
        }
        out.push(*b as char);
    }
    out.chars().rev().collect()
}

fn stacks(obj: &Map<String, Value>, key: &str) -> Vec<Stack> {
    obj.get(key)
        .and_then(Value::as_array)
        .map(|arr| arr.iter().filter_map(|v| serde_json::from_value::<Stack>(v.clone()).ok()).collect())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn parses_equipment_with_oid() {
        let root = json!({
            "Suits": [{
                "ItemId": {"$oid": "5a10a4f9be87e42a771878d4"},
                "ItemType": "/Lotus/Powersuits/Frost/FrostPrime",
                "XP": 15711087,
                "UpgradeVer": 5,
                "Configs": [{"Skins": [""]}],
                "Features": 0
            }]
        });
        let inv = Inventory::from_root(&root).unwrap();
        assert_eq!(inv.equipment.len(), 1);
        let e = &inv.equipment[0];
        assert_eq!(e.category, "Warframes");
        assert_eq!(e.item.item_id.as_ref().unwrap().as_str(), "5a10a4f9be87e42a771878d4");
        assert_eq!(e.item.xp, Some(15711087));
        assert_eq!(Inventory::display_name(e.item.item_type.as_deref()), "FrostPrime");
    }

    #[test]
    fn ignores_unknown_and_missing_fields() {
        let root = json!({
            "SomeFutureKey": {"nested": true},
            "Melee": [{"ItemId": "bare-string-id", "Whatever": 1}]
        });
        let inv = Inventory::from_root(&root).unwrap();
        assert_eq!(inv.equipment.len(), 1);
        assert_eq!(inv.equipment[0].item.item_type, None);
        assert_eq!(inv.equipment[0].item.xp, None);
    }

    #[test]
    fn parses_mod_stacks() {
        let root = json!({
            "RawUpgrades": [
                {"ItemType": "/Lotus/Upgrades/Mods/Pistol/WeaponFireDamageMod", "ItemCount": 13},
                {"ItemCount": 2, "ItemType": "/Lotus/Upgrades/Mods/Common/SomeMod"}
            ]
        });
        let inv = Inventory::from_root(&root).unwrap();
        assert_eq!(inv.mods.len(), 2);
        assert_eq!(inv.mods[0].item_count, 13);
    }
}