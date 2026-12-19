//! SHA-256 digests for reproducible laboratory artifact identification.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use subtle::ConstantTimeEq;

/// A 32-byte SHA-256 digest.
#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Sha256Digest([u8; 32]);

impl Sha256Digest {
    /// Computes a SHA-256 digest over domain-separated bytes.
    #[must_use]
    pub fn of_parts(domain: &[u8], parts: &[&[u8]]) -> Self {
        let mut hasher = Sha256::new();
        hasher.update(b"AETHERYX/VECTOR-27/research-digest/v1\0");
        hasher.update((domain.len() as u64).to_be_bytes());
        hasher.update(domain);
        for part in parts {
            hasher.update((part.len() as u64).to_be_bytes());
            hasher.update(part);
        }
        Self(hasher.finalize().into())
    }

    /// Returns raw digest bytes.
    #[must_use]
    pub const fn as_bytes(&self) -> &[u8; 32] {
        &self.0
    }

    /// Returns lowercase hexadecimal representation.
    #[must_use]
    pub fn to_hex(self) -> String {
        hex::encode(self.0)
    }

    /// Parses a 32-byte hexadecimal digest.
    pub fn from_hex(text: &str) -> Result<Self, DigestError> {
        let bytes = hex::decode(text).map_err(DigestError::Hex)?;
        let bytes: [u8; 32] = bytes.try_into().map_err(|_| DigestError::Length)?;
        Ok(Self(bytes))
    }

    /// Compares two digests in constant time with respect to their contents.
    #[must_use]
    pub fn ct_eq(&self, other: &Self) -> bool {
        self.0.ct_eq(&other.0).into()
    }
}

impl core::fmt::Debug for Sha256Digest {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        formatter
            .debug_tuple("Sha256Digest")
            .field(&self.to_hex())
            .finish()
    }
}

/// Digest parsing error.
#[derive(Debug, thiserror::Error, PartialEq)]
pub enum DigestError {
    /// The hexadecimal encoding was malformed.
    #[error("invalid hexadecimal digest: {0}")]
    Hex(#[from] hex::FromHexError),
    /// The decoded digest did not contain 32 bytes.
    #[error("SHA-256 digest must contain exactly 32 bytes")]
    Length,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn digest_is_domain_separated() {
        let a = Sha256Digest::of_parts(b"A", &[b"same"]);
        let b = Sha256Digest::of_parts(b"B", &[b"same"]);
        assert_ne!(a, b);
    }

    #[test]
    fn digest_round_trips_hex() {
        let digest = Sha256Digest::of_parts(b"test", &[b"data"]);
        let parsed = Sha256Digest::from_hex(&digest.to_hex()).expect("valid digest");
        assert!(digest.ct_eq(&parsed));
    }
}
