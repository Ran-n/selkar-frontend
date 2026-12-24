/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:26.036852
+ Revised: 	2026/12/24 17:23:35.889626
*/

//! Release keys, minisign-format signatures and the hashes they cover.

pub mod hashes;
mod keys;
pub mod minisign;

use thiserror::Error;

pub use keys::{KeyId, PublicKey, RELEASE_KEYS, SecretKey, built_in_keys, trusted_keys};

/// Why a key couldn't be read or made.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum KeyError {
    /// The key text is not hexadecimal.
    #[error("the key isn't hex")]
    NotHex,
    /// The key text is not base64.
    #[error("the key isn't base64")]
    NotBase64,
    /// The key is not the length a key must be.
    #[error("the key has the wrong length")]
    WrongLength,
    /// The key is not an Ed25519 key.
    #[error("the key isn't an Ed25519 key")]
    WrongAlgorithm,
    /// The key's ID does not match the key bytes.
    #[error("the key's ID doesn't match the key")]
    IdMismatch,
    /// The bytes are not a valid public key.
    #[error("the bytes aren't a valid public key")]
    NotAKey,
    /// The system gave no random bytes to make a key.
    #[error("the system gave no randomness for a new key")]
    NoRandomness,
}

/// Why a signature was refused.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum SignatureError {
    /// The signature text could not be parsed; the message says why.
    #[error("the signature isn't readable: {0}")]
    Unreadable(String),
    /// No trusted release key made the signature.
    #[error("no trusted release key signed it")]
    NotSigned,
    /// The signed statement names another version, file or checksum.
    #[error("it is signed for another version, file or checksum")]
    WrongStatement,
    /// The signature does not match the bytes it was checked against.
    #[error("the signature isn't for these bytes")]
    NotForThisFile,
    /// The trusted comment spans more than one line.
    #[error("a trusted comment must be one line")]
    CommentHasLineBreak,
}

/// Lowercase hexadecimal of `bytes`, two digits per byte.
pub(crate) fn to_hex(bytes: &[u8]) -> String {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    bytes
        .iter()
        .flat_map(|byte| [DIGITS[usize::from(byte >> 4)], DIGITS[usize::from(byte & 0x0f)]])
        .map(char::from)
        .collect()
}

pub(crate) fn from_hex(text: &str) -> Option<Vec<u8>> {
    // from_str_radix alone would also take a leading `+`.
    if !text.len().is_multiple_of(2) || !text.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    (0..text.len())
        .step_by(2)
        .map(|at| u8::from_str_radix(&text[at..at + 2], 16).ok())
        .collect()
}
