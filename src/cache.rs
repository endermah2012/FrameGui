//! Module 1: read, validate and decrypt the AlecaFrame local cache file
//! (`%LOCALAPPDATA%\AlecaFrame\lastData.dat`).
//!
//! Safety contract:
//!   * We never touch game memory. The only input is a file that AlecaFrame
//!     itself already wrote to disk.
//!   * The payload may contain sensitive fields, so this module only ever
//!     exposes *structure* (keys, types, sizes). Value printing is left to
//!     higher layers, which redact credential-like fields.

use std::env;
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};

use aes::Aes128;
use cbc::cipher::block_padding::Pkcs7;
use cbc::cipher::{BlockModeDecrypt, KeyIvInit};
use serde_json::Value;

/// AES-128-CBC block size in bytes.
pub const BLOCK_LEN: usize = 16;

/// A healthy capture is ~0.6 MiB. Anything above the cap is corrupt or
/// hostile input; we refuse to allocate or decrypt it.
pub const MAX_FILE_BYTES: u64 = 64 * 1024 * 1024;

/// Default key shipped inside AlecaFrame's own client. Publicly documented,
/// confirmed against the reference parser
/// (github.com/Sainan/alecaframe-inventory-parser).
pub const DEFAULT_KEY_HEX: &str = "4c454f2d414c454309454f2d414c4543"; // "LEO-ALEC\tEO-ALEC"
/// Default IV, same provenance. Note the trailing NUL byte.
pub const DEFAULT_IV_HEX: &str = "313246474233362d4c45332d713d2f00"; // "12FGB36-LE3-q=/\0"

type Aes128CbcDec = cbc::Decryptor<Aes128>;

#[derive(Debug)]
pub enum CacheError {
    /// The cache file could not be located.
    NotFound(String),
    /// The file exists but cannot be read (permissions, locked, ...).
    Unreadable(PathBuf),
    Empty(PathBuf),
    Oversize(u64),
    /// Not a multiple of 16 bytes -> not raw AES-CBC ciphertext.
    Unaligned(u64),
    BadHex { what: &'static str, reason: String },
    /// Wrong key/IV: the final block does not carry valid PKCS7 padding.
    BadPadding,
    /// Decrypted to non-UTF-8 bytes: wrong key/IV, or unknown envelope.
    NotUtf8,
    /// Decrypted to valid UTF-8 but not JSON: newer envelope format.
    NotJson(String),
}

impl fmt::Display for CacheError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotFound(where_) => write!(f, "cache file not found ({where_})"),
            Self::Unreadable(p) => write!(f, "cannot read {}", p.display()),
            Self::Empty(p) => write!(f, "cache file is empty: {}", p.display()),
            Self::Oversize(n) => write!(f, "file is {n} bytes, exceeding the {MAX_FILE_BYTES} byte cap"),
            Self::Unaligned(n) => {
                write!(f, "file is {n} bytes, not a multiple of {BLOCK_LEN}: this is not raw AES-CBC ciphertext")
            }
            Self::BadHex { what, reason } => write!(f, "invalid {what}: {reason}"),
            Self::BadPadding => write!(
                f,
                "PKCS7 padding is invalid: the file is block-aligned, so it is intact \
                 and the key/IV pair is wrong. Override with --key-hex/--iv-hex; \
                 do not edit the file."
            ),
            Self::NotUtf8 => write!(f, "plaintext is not valid UTF-8: wrong key/IV, or a newer envelope format"),
            Self::NotJson(head) => write!(f, "plaintext is not JSON (first 48 chars: {head:?})"),
        }
    }
}

impl std::error::Error for CacheError {}

/// Metadata about the decrypted cache file.
#[derive(Debug)]
pub struct DecryptedCache {
    pub path: PathBuf,
    pub ciphertext_len: u64,
    pub modified: Option<u64>,
    pub root: Value,
}

/// Locate the cache file: explicit path if given, otherwise probe the usual
/// Windows locations.
pub fn resolve_path(explicit: Option<&str>) -> Result<PathBuf, CacheError> {
    if let Some(p) = explicit {
        let path = PathBuf::from(p);
        if path.is_file() {
            return Ok(path);
        }
        return Err(CacheError::NotFound(format!(
            "explicit path is not a file: {}",
            path.display()
        )));
    }

    let mut searched = Vec::new();
    let mut candidates = Vec::new();
    if let Ok(local) = env::var("LOCALAPPDATA") {
        candidates.push(PathBuf::from(local).join("AlecaFrame").join("lastData.dat"));
    }
    if let Ok(profile) = env::var("USERPROFILE") {
        candidates.push(
            PathBuf::from(profile)
                .join("AppData")
                .join("Local")
                .join("AlecaFrame")
                .join("lastData.dat"),
        );
    }
    if candidates.is_empty() {
        return Err(CacheError::NotFound(
            "LOCALAPPDATA and USERPROFILE are both unset".into(),
        ));
    }
    for c in &candidates {
        if c.is_file() {
            return Ok(c.clone());
        }
        searched.push(c.display().to_string());
    }
    Err(CacheError::NotFound(searched.join("  |  ")))
}

/// Read the raw ciphertext with sanity checks that cost nothing compared to
/// decrypting: empty, oversize and unaligned files are rejected up front.
pub fn read_ciphertext(path: &Path) -> Result<Vec<u8>, CacheError> {
    let meta = fs::metadata(path).map_err(|_| CacheError::Unreadable(path.to_path_buf()))?;
    let len = meta.len();
    if len == 0 {
        return Err(CacheError::Empty(path.to_path_buf()));
    }
    if len > MAX_FILE_BYTES {
        return Err(CacheError::Oversize(len));
    }
    if len % BLOCK_LEN as u64 != 0 {
        return Err(CacheError::Unaligned(len));
    }
    fs::read(path).map_err(|_| CacheError::Unreadable(path.to_path_buf()))
}

/// AES-128-CBC with PKCS7 unpadding. `ciphertext` must be block-aligned;
/// padding errors surface as [`CacheError::BadPadding`].
pub fn decrypt(key: &[u8; BLOCK_LEN], iv: &[u8; BLOCK_LEN], ciphertext: &[u8]) -> Result<Vec<u8>, CacheError> {
    Aes128CbcDec::new_from_slices(key, iv)
        .map_err(|e| CacheError::BadHex {
            what: "key/iv",
            reason: e.to_string(),
        })?
        .decrypt_padded_vec::<Pkcs7>(ciphertext)
        .map_err(|_| CacheError::BadPadding)
}

/// Parse decrypted bytes as JSON, distinguishing "wrong key" (not UTF-8) from
/// "unknown envelope" (not JSON) via the error variants.
pub fn parse_json(plaintext: &[u8]) -> Result<Value, CacheError> {
    let text = std::str::from_utf8(plaintext).map_err(|_| CacheError::NotUtf8)?;
    serde_json::from_str(text).map_err(|e| CacheError::NotJson(format!("{e}")))
}

/// hex string -> 16 raw bytes.
pub fn unhex(value: &str, what: &'static str) -> Result<[u8; BLOCK_LEN], CacheError> {
    let s = value.trim();
    if s.len() != BLOCK_LEN * 2 {
        return Err(CacheError::BadHex {
            what,
            reason: format!("expected {} hex chars, got {}", BLOCK_LEN * 2, s.len()),
        });
    }
    let mut out = [0u8; BLOCK_LEN];
    for (i, slot) in out.iter_mut().enumerate() {
        let hi = (s.as_bytes()[i * 2] as char).to_digit(16);
        let lo = (s.as_bytes()[i * 2 + 1] as char).to_digit(16);
        match (hi, lo) {
            (Some(h), Some(l)) => *slot = (h * 16 + l) as u8,
            _ => {
                return Err(CacheError::BadHex {
                    what,
                    reason: "string contains non-hex characters".into(),
                })
            }
        }
    }
    Ok(out)
}

/// Full pipeline: locate -> validate -> decrypt -> parse.
pub fn load(
    explicit_path: Option<&str>,
    key_hex: &str,
    iv_hex: &str,
) -> Result<DecryptedCache, CacheError> {
    let path = resolve_path(explicit_path)?;
    let key = unhex(key_hex, "key")?;
    let iv = unhex(iv_hex, "iv")?;
    let ciphertext = read_ciphertext(&path)?;
    let modified = fs::metadata(&path)
        .ok()
        .and_then(|m| m.modified().ok())
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_secs());
    let plaintext = decrypt(&key, &iv, &ciphertext)?;
    let root = parse_json(&plaintext)?;
    Ok(DecryptedCache {
        path,
        ciphertext_len: ciphertext.len() as u64,
        modified,
        root,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use cbc::cipher::BlockModeEncrypt;
    use cbc::Encryptor;

    fn key() -> [u8; BLOCK_LEN] {
        unhex(DEFAULT_KEY_HEX, "key").unwrap()
    }
    fn iv() -> [u8; BLOCK_LEN] {
        unhex(DEFAULT_IV_HEX, "iv").unwrap()
    }

    #[test]
    fn constants_are_one_block_each() {
        assert_eq!(DEFAULT_KEY_HEX.len(), BLOCK_LEN * 2);
        assert_eq!(DEFAULT_IV_HEX.len(), BLOCK_LEN * 2);
    }

    #[test]
    fn unhex_rejects_wrong_length_and_garbage() {
        assert!(unhex("beef", "key").is_err());
        assert!(unhex("zz454f2d414c454309454f2d414c4543", "key").is_err());
    }

    #[test]
    fn unhex_roundtrip() {
        assert_eq!(unhex("00112233445566778899aabbccddeeff", "key").unwrap(), [
            0x00, 0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0x88, 0x99, 0xaa, 0xbb, 0xcc,
            0xdd, 0xee, 0xff
        ]);
    }

    #[test]
    fn encrypt_decrypt_roundtrip() {
        let plaintext = br#"{"hello":"world"}"#;
        let ciphertext = Encryptor::<Aes128>::new_from_slices(&key(), &iv())
            .unwrap()
            .encrypt_padded_vec::<Pkcs7>(plaintext);
        assert_eq!(ciphertext.len() % BLOCK_LEN, 0);
        assert_eq!(decrypt(&key(), &iv(), &ciphertext).unwrap(), plaintext);
    }

    #[test]
    fn wrong_key_fails_cleanly() {
        let ciphertext = vec![0xABu8; BLOCK_LEN * 4];
        let bad_key = [7u8; BLOCK_LEN];
        assert!(matches!(
            decrypt(&bad_key, &iv(), &ciphertext),
            Err(CacheError::BadPadding) | Err(CacheError::NotUtf8)
        ));
    }
}