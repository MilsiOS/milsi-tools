//! Hashing and constant-time comparison helpers.
//!
//! Every crate in this project exports the same functions, so you can use them
//! from whichever crate you already depend on. The input returns lowercase
//! hexadecimal text, which is easy to store, print or compare.
//!
//! SHA-1 is provided for compatibility with older systems. New code should use
//! SHA-256.
//!
//! ```rust
//! use input_helper::{sha1_hex, sha256_hex};
//!
//! assert_eq!(sha256_hex(b"abc").len(), 64);
//! assert_eq!(sha1_hex(b"abc").len(), 40);
//! ```

use sha1::{Digest, Sha1};
use sha2::Sha256;

fn hex(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 0x0f) as usize] as char);
    }
    out
}

fn constant_time_eq(a: &str, b: &str) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (x, y) in a.as_bytes().iter().zip(b.as_bytes()) {
        diff |= x ^ y;
    }
    diff == 0
}

/// Hash bytes with SHA-1 and return 40 lowercase hex characters.
///
/// ```rust
/// use input_helper::sha1_hex;
///
/// assert_eq!(sha1_hex(b"abc"), "a9993e364706816aba3e25717850c26c9cd0d89d");
/// ```
pub fn sha1_hex(data: &[u8]) -> String {
    let mut hasher = Sha1::new();
    hasher.update(data);
    hex(&hasher.finalize())
}

/// Hash bytes with SHA-256 and return 64 lowercase hex characters.
///
/// ```rust
/// use input_helper::sha256_hex;
///
/// assert_eq!(
///     sha256_hex(b"abc"),
///     "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
/// );
/// ```
pub fn sha256_hex(data: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(data);
    hex(&hasher.finalize())
}

/// Check that data matches a SHA-1 hex string.
///
/// The comparison takes the same amount of time for every wrong answer of the
/// same length. Use [`sha1_verify`] only for legacy data.
///
/// ```rust
/// use input_helper::sha1_verify;
///
/// let hash = "a9993e364706816aba3e25717850c26c9cd0d89d";
/// assert!(sha1_verify(b"abc", hash));
/// assert!(!sha1_verify(b"abcd", hash));
/// ```
pub fn sha1_verify(data: &[u8], expected: &str) -> bool {
    constant_time_eq(&sha1_hex(data), expected)
}

/// Check that data matches a SHA-256 hex string.
///
/// The comparison takes the same amount of time for every wrong answer of the
/// same length, which avoids leaking the hash one character at a time.
///
/// ```rust
/// use input_helper::sha256_verify;
///
/// let hash = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
/// assert!(sha256_verify(b"abc", hash));
/// assert!(!sha256_verify(b"abcd", hash));
/// ```
pub fn sha256_verify(data: &[u8], expected: &str) -> bool {
    constant_time_eq(&sha256_hex(data), expected)
}

/// Compare two strings in constant time.
///
/// Use this for tokens, API keys or password checks. It returns `false` when
/// the lengths differ, and otherwise compares every byte without stopping at
/// the first difference.
///
/// ```rust
/// use input_helper::secure_eq;
///
/// assert!(secure_eq("token", "token"));
/// assert!(!secure_eq("token", "taken"));
/// ```
pub fn secure_eq(a: &str, b: &str) -> bool {
    constant_time_eq(a, b)
}
