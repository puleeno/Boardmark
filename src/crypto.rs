//! Encryption for sensitive account fields (passwords, security answers,
//! backup/login codes).
//!
//! AES-256-GCM with a key derived from `BOARDMARK_SECRET_SALT`, which is
//! baked into the binary at build time from `.env` (see build.rs). Data can
//! only be decrypted by a build made with the same salt.

use aes_gcm::aead::{Aead, KeyInit};
use aes_gcm::{Aes256Gcm, Nonce};
use base64::{engine::general_purpose::STANDARD as B64, Engine};
use sha2::{Digest, Sha256};

const DEV_FALLBACK_SALT: &str = "boardmark-dev-salt-change-me";

fn secret_salt() -> &'static str {
    match option_env!("BOARDMARK_SECRET_SALT") {
        Some(s) if !s.trim().is_empty() => s,
        _ => DEV_FALLBACK_SALT,
    }
}

fn cipher() -> Aes256Gcm {
    let key_bytes = Sha256::digest(secret_salt().as_bytes());
    let key_arr: [u8; 32] = key_bytes.into();
    Aes256Gcm::new_from_slice(&key_arr).expect("SHA-256 yields a 32-byte AES-256 key")
}

/// Encrypt plaintext -> "v1.<nonce_b64>.<ciphertext_b64>".
/// Empty input stays empty so optional fields remain optional.
pub fn encrypt(plain: &str) -> String {
    if plain.is_empty() {
        return String::new();
    }
    let nonce_bytes = uuid::Uuid::new_v4().into_bytes();
    let mut nonce_arr = [0u8; 12];
    nonce_arr.copy_from_slice(&nonce_bytes[..12]);
    let nonce = Nonce::from(nonce_arr);
    match cipher().encrypt(&nonce, plain.as_bytes()) {
        Ok(ct) => format!("v1.{}.{}", B64.encode(&nonce_bytes[..12]), B64.encode(ct)),
        Err(_) => String::new(),
    }
}

/// Decrypt a blob produced by [`encrypt`]. Returns None on wrong salt,
/// tampering, or malformed data.
pub fn decrypt(blob: &str) -> Option<String> {
    let blob = blob.trim();
    if blob.is_empty() {
        return Some(String::new());
    }
    let mut parts = blob.splitn(3, '.');
    if parts.next() != Some("v1") {
        return None;
    }
    let nonce_b64 = parts.next()?;
    let ct_b64 = parts.next()?;
    let nonce_bytes = B64.decode(nonce_b64).ok()?;
    let ct = B64.decode(ct_b64).ok()?;
    if nonce_bytes.len() != 12 {
        return None;
    }
    let mut nonce_arr = [0u8; 12];
    nonce_arr.copy_from_slice(&nonce_bytes);
    let nonce = Nonce::from(nonce_arr);
    let plain = cipher()
        .decrypt(&nonce, ct.as_ref())
        .ok()?;
    String::from_utf8(plain).ok()
}
