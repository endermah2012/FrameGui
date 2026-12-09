//! Live world state (events, cycles, fissures, …) via warframestat.us.
//!
//! Public, read-only HTTP GET; results are cached in memory for a short TTL
//! so rapid refreshes don't hammer the API.

use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::Value;

const URL: &str = "https://api.warframestat.us/pc";
/// Cache TTL in seconds.
const TTL_SECS: u64 = 120;

/// In-memory cache of the last worldstate.
static CACHE: std::sync::Mutex<Option<(u64, Value)>> = std::sync::Mutex::new(None);

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// Fetch the full `/pc` worldstate. Returns the cached copy when fresh.
pub fn get(force: bool) -> Result<Value, String> {
    let t = now();
    if !force {
        if let Ok(guard) = CACHE.lock() {
            if let Some((cached_at, cached)) = &*guard {
                if t.saturating_sub(*cached_at) < TTL_SECS {
                    return Ok(cached.clone());
                }
            }
        }
    }

    let mut resp = ureq::get(URL)
        .call()
        .map_err(|e| format!("warframestat.us request failed: {e}"))?;
    let body: Value = resp
        .body_mut()
        .read_json()
        .map_err(|e| format!("warframestat.us returned invalid JSON: {e}"))?;

    if let Ok(mut guard) = CACHE.lock() {
        *guard = Some((t, body.clone()));
    }
    Ok(body)
}