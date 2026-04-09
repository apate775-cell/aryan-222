// Encrypted Storage Layer - initial research stub
// CS222 Team 26 - Secure Note-Taking App
// Libraries under consideration based on research:
//   - aes-gcm: AES-256-GCM authenticated encryption (RustCrypto)
//   - argon2: password-based key derivation
//   - chacha20poly1305: alternative AEAD cipher (faster on devices without AES hardware)
//   - zeroize: securely zero memory after use

use std::collections::HashMap;

/// Represents an encrypted note blob stored at rest.
/// The actual content is never stored in plaintext.
#[derive(Debug)]
pub struct EncryptedNote {
    pub id: String,
    pub ciphertext: Vec<u8>,
    pub nonce: Vec<u8>,       // random nonce per encryption
    pub tag: Vec<u8>,         // authentication tag (AEAD)
    pub metadata: NoteMetadata,
}

/// Metadata stored in plaintext for search/organization.
/// Note: body content remains encrypted.
#[derive(Debug)]
pub struct NoteMetadata {
    pub title: String,        // stored plaintext for title search
    pub tags: Vec<String>,    // stored plaintext for tag filtering
    pub created_at: u64,
    pub updated_at: u64,
}

/// Placeholder key material derived from user password via Argon2.
/// In real implementation, keys are derived once at login and held in memory only.
pub struct KeyMaterial {
    pub encryption_key: [u8; 32], // AES-256 or ChaCha20 key
}

impl Drop for KeyMaterial {
    fn drop(&mut self) {
        // zeroize key from memory on drop - security requirement
        self.encryption_key.fill(0);
    }
}

/// Storage interface - to be implemented with actual crypto in Week 3
pub trait NoteStorage {
    fn save_note(&self, content: &str, metadata: NoteMetadata, key: &KeyMaterial) -> EncryptedNote;
    fn load_note(&self, note: &EncryptedNote, key: &KeyMaterial) -> String;
    fn delete_note(&mut self, id: &str);
}

/// Research findings:
/// - AES-256-GCM is the recommended algorithm (hardware-accelerated on most devices)
/// - ChaCha20-Poly1305 is a strong fallback for devices without AES hardware support
/// - Argon2id is the recommended KDF (winner of Password Hashing Competition)
/// - Each note gets a fresh random nonce to prevent nonce reuse attacks
/// - The `zeroize` crate ensures keys are wiped from memory when dropped
fn main() {
    println!("Storage layer research stub - CS222 Team 26");
    println!("Key library decisions:");
    println!("  Encryption: aes-gcm (AES-256-GCM)");
    println!("  KDF: argon2 (Argon2id)");
    println!("  Memory safety: zeroize");
}
